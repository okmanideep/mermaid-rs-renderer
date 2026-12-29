use super::*;
use crate::theme::tint_of;

#[derive(Debug, Clone)]
struct Callout {
    number: usize,
    label: String,
    value: Option<String>,
    context: Option<String>,
    fill: Option<String>,
    stroke: Option<String>,
}

struct TreemapBuild<'a> {
    graph: &'a Graph,
    children: &'a HashMap<String, Vec<String>>,
    parents: &'a HashMap<String, String>,
    weight_cache: HashMap<String, f32>,
    /// `cScale` slot of each item, in first-lookup order: a section takes the next
    /// free slot, a leaf its parent section's (mermaid-js treemap slot assignment).
    slots: HashMap<String, usize>,
    next_slot: usize,
    theme: &'a Theme,
    config: &'a LayoutConfig,
    boxes: Vec<TreemapBoxLayout>,
    texts: Vec<TreemapTextLayout>,
    nodes: BTreeMap<String, NodeLayout>,
    callouts: Vec<Callout>,
}

pub(super) fn compute_treemap_layout(
    graph: &Graph,
    theme: &Theme,
    config: &LayoutConfig,
) -> Layout {
    let width = config.treemap.width.max(1.0);
    let height = config.treemap.height.max(1.0);
    let root_rect = TreemapRect::new(0.0, 0.0, width, height);

    let mut children: HashMap<String, Vec<String>> = HashMap::new();
    let mut parents: HashMap<String, String> = HashMap::new();
    for edge in &graph.edges {
        children
            .entry(edge.from.clone())
            .or_default()
            .push(edge.to.clone());
        parents.insert(edge.to.clone(), edge.from.clone());
    }
    for list in children.values_mut() {
        list.sort_by_key(|id| graph.node_order.get(id).copied().unwrap_or(usize::MAX));
    }

    let mut roots: Vec<String> = graph
        .nodes
        .keys()
        .filter(|id| !parents.contains_key(*id))
        .cloned()
        .collect();
    roots.sort_by_key(|id| graph.node_order.get(id).copied().unwrap_or(usize::MAX));

    let mut build = TreemapBuild {
        graph,
        children: &children,
        parents: &parents,
        weight_cache: HashMap::new(),
        slots: HashMap::new(),
        next_slot: 0,
        theme,
        config,
        boxes: Vec::new(),
        texts: Vec::new(),
        nodes: BTreeMap::new(),
        callouts: Vec::new(),
    };

    if !roots.is_empty() {
        let weights: Vec<f32> = roots
            .iter()
            .map(|id| build.weight(id))
            .collect();
        build.layout_level(&roots, &weights, root_rect, 0, &HashMap::new());
    }

    let mut layout_width = width;
    let mut layout_height = height;
    if !build.callouts.is_empty() {
        let legend_x = width + 18.0;
        let mut y = 14.0;
        let mut max_w = 0.0_f32;
        let entries = build.callouts.clone();
        let legend_cfg = config.clone();
        for entry in &entries {
            let mut full = entry.label.clone();
            if let Some(value) = &entry.value {
                full.push('\n');
                full.push_str(value);
            }
            if let Some(context) = &entry.context {
                full.push('\n');
                full.push('(');
                full.push_str(context);
                full.push(')');
            }
            let block = measure_label_with_max_width(
                &full,
                12.0,
                320.0,
                &legend_cfg,
                true,
                &theme.font_family,
            );
            max_w = max_w.max(block.width);
            let block_height = block.height;
            let block_width = block.width;
            let swatch = 12.0;
            let badge = 16.0;
            let row_center = y + block.height / 2.0;
            let first_line_center = y + 12.0 * config.label_line_height / 2.0;
            // Colour swatch mirrors the box fill/stroke so the entry maps to its tile.
            build.boxes.push(TreemapBoxLayout {
                id: format!("__treemap_legend_swatch_{}", entry.number),
                x: legend_x,
                y: first_line_center - swatch / 2.0,
                width: swatch,
                height: swatch,
                rx: 3.0,
                style: crate::ir::NodeStyle {
                    fill: entry.fill.clone().or_else(|| Some("#FFFFFF".to_string())),
                    stroke: entry.stroke.clone().or_else(|| Some(theme.primary_border_color.clone())),
                    stroke_width: Some(1.0),
                    text_color: None,
                    ..Default::default()
                },
                link: None,
            });
            // Numbered badge matching the badge drawn inside the tile.
            let badge_x = legend_x + swatch + 6.0;
            build.boxes.push(TreemapBoxLayout {
                id: format!("__treemap_legend_badge_{}", entry.number),
                x: badge_x,
                y: first_line_center - badge / 2.0,
                width: badge,
                height: badge,
                rx: badge / 2.0,
                style: crate::ir::NodeStyle {
                    fill: Some("#FFFFFF".to_string()),
                    stroke: Some(theme.primary_border_color.clone()),
                    stroke_width: Some(1.0),
                    text_color: None,
                    ..Default::default()
                },
                link: None,
            });
            let number_block = measure_label_with_max_width(
                &entry.number.to_string(),
                9.0,
                40.0,
                &legend_cfg,
                false,
                &theme.font_family,
            );
            build.texts.push(TreemapTextLayout {
                x: badge_x + badge / 2.0,
                y: first_line_center,
                label: number_block,
                font_size: 9.0,
                anchor: "middle".to_string(),
                color: Some(theme.primary_text_color.clone()),
                font_weight: Some("600".to_string()),
            });
            let text_x = badge_x + badge + 6.0;
            build.texts.push(TreemapTextLayout {
                x: text_x,
                y: row_center,
                label: block,
                font_size: 12.0,
                anchor: "start".to_string(),
                color: Some(theme.primary_text_color.clone()),
                font_weight: None,
            });
            max_w = max_w.max(text_x - legend_x + block_width);
            y += block_height + 8.0;
        }
        layout_width = legend_x + max_w + 14.0;
        layout_height = layout_height.max(y + 10.0);
    }

    Layout {
        kind: graph.kind,
        nodes: build.nodes,
        edges: Vec::new(),
        subgraphs: Vec::new(),
        width: layout_width,
        height: layout_height,
        diagram: DiagramData::Treemap(TreemapData {
            boxes: build.boxes,
            texts: build.texts,
        }),
    }
}

#[derive(Debug, Clone, Copy)]
struct TreemapRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl TreemapRect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
}

fn split_treemap_label(raw: &str) -> (String, Option<String>) {
    if let Some((label, value)) = raw.split_once('\n') {
        let label = label.trim();
        let value = value.trim();
        if !value.is_empty() {
            return (label.to_string(), Some(value.to_string()));
        }
    }
    (raw.trim().to_string(), None)
}

pub(super) fn measure_treemap_text(
    text: &str,
    font_size: f32,
    max_width: f32,
    wrap: bool,
    theme: &Theme,
    config: &LayoutConfig,
) -> TextBlock {
    measure_label_with_max_width(
        text,
        font_size,
        max_width.max(1.0),
        config,
        wrap,
        theme.font_family.as_str(),
    )
}

fn words_fit(
    text: &str,
    font_size: f32,
    max_width: f32,
    theme: &Theme,
    config: &LayoutConfig,
) -> bool {
    text.split_whitespace().all(|word| {
        wrap_line(
            word,
            max_width,
            font_size,
            theme.font_family.as_str(),
            config.fast_text_metrics,
        )
        .len()
            == 1
    })
}

/// Fit a leaf label (and its value underneath) inside the tile. Returns the
/// measured blocks and their fonts, or `None` when the tile is too small even
/// at the minimum readable size (the label is then linked through a numbered
/// callout instead of a detached side legend).
fn fit_leaf_text(
    label: &str,
    value: Option<&str>,
    avail_w: f32,
    avail_h: f32,
    theme: &Theme,
    config: &LayoutConfig,
) -> Option<(TextBlock, f32, Option<TextBlock>, f32, f32)> {
    if label.trim().is_empty() || avail_w < 6.0 || avail_h < 5.0 {
        return None;
    }
    let start = theme.font_size.clamp(9.0, 14.0);
    let max_size = start.floor() as i32;
    for size_i in (5..=max_size).rev() {
        let size = size_i as f32;
        if !words_fit(label, size, avail_w, theme, config) {
            continue;
        }
        let label_block = measure_treemap_text(label, size, avail_w, true, theme, config);
        if label_block.width > avail_w + 0.6 || label_block.height > avail_h + 0.2 {
            continue;
        }
        if let Some(value) = value {
            let v_size = (size * 0.72).clamp(5.5, 10.0);
            let value_block =
                measure_treemap_text(value, v_size, avail_w, false, theme, config);
            let gap = 2.0;
            if value_block.width <= avail_w + 0.6
                && label_block.height + gap + value_block.height <= avail_h + 0.2
            {
                return Some((label_block, size, Some(value_block), v_size, gap));
            }
        } else {
            return Some((label_block, size, None, 0.0, 0.0));
        }
    }
    None
}

impl<'a> TreemapBuild<'a> {
    /// The palette slot of `id`: a section (a node with children) takes the next free
    /// slot, a leaf takes its parent section's.
    fn slot_of(&mut self, id: &str) -> usize {
        if let Some(slot) = self.slots.get(id) {
            return *slot;
        }
        let is_section = self
            .children
            .get(id)
            .map(|children| !children.is_empty())
            .unwrap_or(false);
        let slot = if is_section {
            let slot = self.next_slot;
            self.next_slot += 1;
            slot
        } else {
            match self.parents.get(id).cloned() {
                Some(parent) => self.slot_of(&parent),
                None => 0,
            }
        };
        self.slots.insert(id.to_string(), slot);
        slot
    }

    fn weight(&mut self, id: &str) -> f32 {
        if let Some(value) = self.weight_cache.get(id) {
            return *value;
        }
        let mut weight = self
            .graph
            .nodes
            .get(id)
            .and_then(|node| node.value)
            .filter(|value| value.is_finite())
            .unwrap_or(0.0);
        if weight <= 0.0
            && let Some(child_ids) = self.children.get(id)
        {
            let mut sum = 0.0;
            for child in child_ids {
                sum += self.weight(child);
            }
            weight = sum;
        }
        if weight <= 0.0 {
            weight = 1.0;
        }
        self.weight_cache.insert(id.to_string(), weight);
        weight
    }

    fn layout_level(
        &mut self,
        ids: &[String],
        weights: &[f32],
        rect: TreemapRect,
        depth: usize,
        parent_path: &HashMap<String, String>,
    ) {
        if ids.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        let gap = self.config.treemap.gap.max(0.0);
        let tiles = squarify_tiles(ids, weights, rect, gap);
        let tile_count = tiles.len();
        for (id_owned, _weight, mut node_rect) in tiles {
            let id = &id_owned;
            if tile_count > 1 && gap > 0.0 {
                let inset = gap * 0.5;
                node_rect = TreemapRect::new(
                    node_rect.x + inset,
                    node_rect.y + inset,
                    (node_rect.w - inset * 2.0).max(0.0),
                    (node_rect.h - inset * 2.0).max(0.0),
                );
            }
            let mut child_path = parent_path.clone();
            if let Some(parent) = parent_path.get(id) {
                let _ = parent;
            }
            if let Some(node) = self.graph.nodes.get(id) {
                let (label, value) = split_treemap_label(&node.label);
                let has_children = self
                    .children
                    .get(id)
                    .map(|c| !c.is_empty())
                    .unwrap_or(false);
                let slot = self.slot_of(id);
                let paint = treemap_paint(slot, has_children, self.theme);
                let mut style = resolve_node_style(id, self.graph);
                if style.fill.is_none() {
                    style.fill = Some(paint.fill);
                }
                if style.stroke.is_none() {
                    style.stroke = Some(paint.stroke);
                }
                if style.stroke_width.is_none() {
                    style.stroke_width = Some(1.0);
                }
                if style.text_color.is_none() {
                    style.text_color = Some(paint.ink);
                }

                // Real box record + node record for layout invariants.
                self.boxes.push(TreemapBoxLayout {
                    id: id.clone(),
                    x: node_rect.x,
                    y: node_rect.y,
                    width: node_rect.w,
                    height: node_rect.h,
                    rx: 8.0,
                    style: style.clone(),
                    link: self.graph.node_links.get(id).cloned(),
                });
                self.nodes.insert(
                    id.clone(),
                    NodeLayout {
                        id: node.id.clone(),
                        x: node_rect.x,
                        y: node_rect.y,
                        width: node_rect.w,
                        height: node_rect.h,
                        label: TextBlock {
                            lines: vec![String::new()],
                            width: 0.0,
                            height: 0.0,
                        },
                        shape: crate::ir::NodeShape::Rectangle,
                        style: style.clone(),
                        link: self.graph.node_links.get(id).cloned(),
                        anchor_subgraph: None,
                        hidden: false,
                        icon: None,
                    },
                );

                let mut child_rect = node_rect;
                if has_children {
                    let pad = if depth == 0 {
                        self.config.treemap.padding
                    } else {
                        (self.config.treemap.padding * 0.45).min(4.0)
                    };
                    let pad = pad.min(node_rect.w * 0.12).min(node_rect.h * 0.12);
                    let header_h = self.layout_section_header(
                        &label,
                        value.as_deref(),
                        node_rect,
                        &style,
                    );
                    child_rect = TreemapRect::new(
                        node_rect.x + pad,
                        node_rect.y + header_h,
                        (node_rect.w - pad * 2.0).max(0.0),
                        (node_rect.h - header_h - pad).max(0.0),
                    );
                } else {
                    self.layout_leaf_text(
                        id,
                        node_rect,
                        &label,
                        value.as_deref(),
                        &style,
                    );
                }

                if let Some(child_ids) = self.children.get(id).cloned()
                    && !child_ids.is_empty()
                {
                    child_path.insert(id_owned.clone(), label.clone());
                    if child_rect.w > 0.5 && child_rect.h > 0.5 {
                        let child_weights: Vec<f32> =
                            child_ids.iter().map(|c| self.weight(c)).collect();
                        self.layout_level(
                            &child_ids,
                            &child_weights,
                            child_rect,
                            depth + 1,
                            &child_path,
                        );
                    } else {
                        self.emit_hidden_subtree(&child_ids, depth + 1, &child_path);
                    }
                }
            }
        }
    }

    /// A subtree too small to draw any tile: list every descendant as a
    /// callout with its parent path so no label is silently lost.
    fn emit_hidden_subtree(
        &mut self,
        ids: &[String],
        depth: usize,
        path_map: &HashMap<String, String>,
    ) {
        for id in ids {
            let Some(node) = self.graph.nodes.get(id) else {
                continue;
            };
            let (label, value) = split_treemap_label(&node.label);
            if label.trim().is_empty() {
                continue;
            }
            let mut context_parts: Vec<String> = Vec::new();
            let mut cursor = id.clone();
            while let Some(parent) = self.parents_lookup(&cursor) {
                if let Some(parent_label) = self
                    .graph
                    .nodes
                    .get(&parent)
                    .map(|n| split_treemap_label(&n.label).0)
                {
                    context_parts.push(parent_label);
                }
                cursor = parent;
            }
            context_parts.reverse();
            let _ = path_map;
            let context = if context_parts.is_empty() {
                None
            } else {
                Some(context_parts.join(" > "))
            };
            let style = resolve_node_style(id, self.graph);
            let number = self.callouts.len() + 1;
            let slot = self.slot_of(id);
            let paint = treemap_paint(slot, false, self.theme);
            let _ = depth;
            self.callouts.push(Callout {
                number,
                label,
                value,
                context,
                fill: style.fill.or(Some(paint.fill)),
                stroke: style.stroke.or(Some(paint.stroke)),
            });
            if let Some(child_ids) = self.children.get(id).cloned() {
                self.emit_hidden_subtree(&child_ids, depth + 1, path_map);
            }
        }
    }

    fn parents_lookup(&self, id: &str) -> Option<String> {
        for (parent, children) in self.children {
            if children.iter().any(|c| c == id) {
                return Some(parent.clone());
            }
        }
        None
    }

    fn layout_section_header(
        &mut self,
        label: &str,
        value: Option<&str>,
        rect: TreemapRect,
        style: &crate::ir::NodeStyle,
    ) -> f32 {
        let left_pad = 6.0_f32.min(rect.w * 0.15);
        let right_pad = 6.0_f32.min(rect.w * 0.15);
        let inner_w = (rect.w - left_pad - right_pad).max(1.0);
        let color = style.text_color.clone();
        // Pick the largest font size where the header can be laid out without
        // truncating the section name; wrap to two lines when needed.
        let mut chosen: Option<(TextBlock, f32, Option<TextBlock>, f32, f32)> = None;
        for size_i in (5..=12).rev() {
            let size = size_i as f32;
            let v_size = (size - 2.0).max(5.0);
            let val_block = value.map(|v| {
                measure_treemap_text(v, v_size, inner_w, false, self.theme, self.config)
            });
            let val_w = val_block.as_ref().map(|b| b.width + 8.0).unwrap_or(0.0);
            let val_fits = val_block
                .as_ref()
                .map(|b| b.width <= inner_w - 8.0)
                .unwrap_or(true);
            if value.is_some() && !val_fits {
                continue;
            }
            let lbl_avail = (inner_w - val_w).max(1.0);
            let one_line =
                measure_treemap_text(label, size, inner_w, false, self.theme, self.config);
            if one_line.width <= lbl_avail + 0.5 {
                chosen = Some((one_line, size, val_block, v_size, 0.0));
                break;
            }
            if !words_fit(label, size, lbl_avail, self.theme, self.config) {
                continue;
            }
            let wrapped =
                measure_treemap_text(label, size, lbl_avail, true, self.theme, self.config);
            if wrapped.width <= lbl_avail + 0.5 && wrapped.lines.len() <= 3 {
                chosen = Some((wrapped, size, val_block, v_size, 0.0));
                break;
            }
        }
        let Some((label_block, size, val_block, v_size, _)) = chosen else {
            // The section header cannot fit any whole word at a readable size:
            // use the same numbered callout link as tiny leaves so the full
            // section name stays attached to its exact box.
            let number = self.callouts.len() + 1;
            self.callouts.push(Callout {
                number,
                label: label.to_string(),
                value: value.map(str::to_string),
                context: None,
                fill: style.fill.clone(),
                stroke: style.stroke.clone(),
            });
            let badge_size = (rect.w.min(rect.h) * 0.5).clamp(7.0, 14.0);
            let bx = rect.x + left_pad;
            let by = rect.y + 3.0;
            self.boxes.push(TreemapBoxLayout {
                id: format!("__treemap_section_badge_{}_{}", label, number),
                x: bx,
                y: by,
                width: badge_size,
                height: badge_size,
                rx: badge_size / 2.0,
                style: crate::ir::NodeStyle {
                    fill: Some("#FFFFFF".to_string()),
                    stroke: Some(self.theme.primary_border_color.clone()),
                    stroke_width: Some(1.0),
                    text_color: Some(self.theme.primary_text_color.clone()),
                    ..Default::default()
                },
                link: None,
            });
            let text_size = (badge_size * 0.62).clamp(5.0, 9.0);
            let number_block = measure_treemap_text(
                &number.to_string(),
                text_size,
                badge_size,
                false,
                self.theme,
                self.config,
            );
            self.texts.push(TreemapTextLayout {
                x: bx + badge_size / 2.0,
                y: by + badge_size / 2.0,
                label: number_block,
                font_size: text_size,
                anchor: "middle".to_string(),
                color: Some(self.theme.primary_text_color.clone()),
                font_weight: Some("600".to_string()),
            });
            return badge_size + 6.0;
        };
        let content_h = label_block
            .height
            .max(val_block.as_ref().map(|b| b.height).unwrap_or(0.0));
        let header_h = (content_h + 6.0).min(rect.h * 0.6).max(content_h + 2.0);
        let center_y = rect.y + header_h / 2.0;
        self.texts.push(TreemapTextLayout {
            x: rect.x + left_pad,
            y: center_y,
            label: label_block,
            font_size: size,
            anchor: "start".to_string(),
            color: color.clone(),
            font_weight: Some("600".to_string()),
        });
        if let Some(val_block) = val_block {
            self.texts.push(TreemapTextLayout {
                x: rect.x + rect.w - right_pad,
                y: center_y,
                label: val_block,
                font_size: v_size,
                anchor: "end".to_string(),
                color,
                font_weight: None,
            });
        }
        header_h
    }

    fn layout_leaf_text(
        &mut self,
        id: &str,
        rect: TreemapRect,
        label: &str,
        value: Option<&str>,
        style: &crate::ir::NodeStyle,
    ) {
        if label.trim().is_empty() {
            return;
        }
        let pad_x = self.config.treemap.label_padding_x.min(rect.w * 0.12).max(2.0);
        let pad_y = self.config.treemap.label_padding_y.min(rect.h * 0.12).max(2.0);
        let avail_w = (rect.w - pad_x * 2.0).max(0.0);
        let avail_h = (rect.h - pad_y * 2.0).max(0.0);
        if let Some((label_block, size, value_block, v_size, gap)) =
            fit_leaf_text(label, value, avail_w, avail_h, self.theme, self.config)
        {
            let value_h = value_block.as_ref().map(|b| b.height).unwrap_or(0.0);
            let total_h = label_block.height + if value_block.is_some() { gap + value_h } else { 0.0 };
            let top = rect.y + (rect.h - total_h) / 2.0;
            let cx = rect.x + rect.w / 2.0;
            let label_y = top + label_block.height / 2.0;
            let label_height = label_block.height;
            self.texts.push(TreemapTextLayout {
                x: cx,
                y: label_y,
                label: label_block,
                font_size: size,
                anchor: "middle".to_string(),
                color: style.text_color.clone(),
                font_weight: None,
            });
            if let Some(value_block) = value_block {
                let value_y = top + label_height + gap + value_block.height / 2.0;
                self.texts.push(TreemapTextLayout {
                    x: cx,
                    y: value_y,
                    label: value_block,
                    font_size: v_size,
                    anchor: "middle".to_string(),
                    color: style.text_color.clone(),
                    font_weight: None,
                });
            }
        } else {
            // Tiny tile: put a numbered badge inside the tile and link it to a
            // numbered legend row (with matching swatch) so the label still
            // points back to its exact box.
            let number = self.callouts.len() + 1;
            self.callouts.push(Callout {
                number,
                label: label.to_string(),
                value: value.map(str::to_string),
                context: None,
                fill: style.fill.clone(),
                stroke: style.stroke.clone(),
            });
            let badge_size = (rect.w.min(rect.h) * 0.7).clamp(7.0, 16.0);
            let badge_x = rect.x + (rect.w - badge_size) / 2.0;
            let badge_y = rect.y + (rect.h - badge_size) / 2.0;
            self.boxes.push(TreemapBoxLayout {
                id: format!("__treemap_badge_{}_{}", id, number),
                x: badge_x,
                y: badge_y,
                width: badge_size,
                height: badge_size,
                rx: badge_size / 2.0,
                style: crate::ir::NodeStyle {
                    fill: Some("#FFFFFF".to_string()),
                    stroke: Some(self.theme.primary_border_color.clone()),
                    stroke_width: Some(1.0),
                    text_color: Some(self.theme.primary_text_color.clone()),
                    ..Default::default()
                },
                link: None,
            });
            let text_size = (badge_size * 0.62).clamp(5.0, 9.0);
            let number_block = measure_treemap_text(
                &number.to_string(),
                text_size,
                badge_size,
                false,
                self.theme,
                self.config,
            );
            self.texts.push(TreemapTextLayout {
                x: badge_x + badge_size / 2.0,
                y: badge_y + badge_size / 2.0,
                label: number_block,
                font_size: text_size,
                anchor: "middle".to_string(),
                color: Some(self.theme.primary_text_color.clone()),
                font_weight: Some("600".to_string()),
            });
        }
    }
}


fn worst_aspect_ratio(side: f32, sum: f32, max: f32, min: f32) -> f32 {
    let side2 = side * side;
    let sum2 = sum * sum;
    if side2 <= 0.0 || sum2 <= 0.0 || min <= 0.0 {
        return f32::INFINITY;
    }
    (side2 * max / sum2).max(sum2 / (side2 * min))
}

fn squarify_rec(
    items: &[(String, f32)],
    areas: &[f32],
    rect: TreemapRect,
    out: &mut Vec<(String, f32, TreemapRect)>,
) {
    if items.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    if items.len() == 1 {
        out.push((items[0].0.clone(), items[0].1, rect));
        return;
    }
    let side = rect.w.min(rect.h);
    let mut count = 1usize;
    let mut row_sum = areas[0];
    let mut row_max = areas[0];
    let mut row_min = areas[0];
    let mut best = worst_aspect_ratio(side, row_sum, row_max, row_min);
    while count < items.len() {
        let area = areas[count];
        let next_sum = row_sum + area;
        let next_max = row_max.max(area);
        let next_min = row_min.min(area);
        let ratio = worst_aspect_ratio(side, next_sum, next_max, next_min);
        if ratio > best {
            break;
        }
        best = ratio;
        row_sum = next_sum;
        row_max = next_max;
        row_min = next_min;
        count += 1;
    }
    if rect.w >= rect.h {
        let col_w = (row_sum / rect.h.max(1e-6)).min(rect.w).max(1e-6);
        let mut y = rect.y;
        for (idx, item) in items.iter().take(count).enumerate() {
            let h = if idx + 1 == count {
                (rect.y + rect.h - y).max(0.0)
            } else {
                areas[idx] / col_w
            };
            out.push((
                item.0.clone(),
                item.1,
                TreemapRect::new(rect.x, y, col_w, h),
            ));
            y += h;
        }
        let rem = TreemapRect::new(
            rect.x + col_w,
            rect.y,
            (rect.w - col_w).max(0.0),
            rect.h,
        );
        squarify_rec(&items[count..], &areas[count..], rem, out);
    } else {
        let row_h = (row_sum / rect.w.max(1e-6)).min(rect.h).max(1e-6);
        let mut x = rect.x;
        for (idx, item) in items.iter().take(count).enumerate() {
            let w = if idx + 1 == count {
                (rect.x + rect.w - x).max(0.0)
            } else {
                areas[idx] / row_h
            };
            out.push((
                item.0.clone(),
                item.1,
                TreemapRect::new(x, rect.y, w, row_h),
            ));
            x += w;
        }
        let rem = TreemapRect::new(
            rect.x,
            rect.y + row_h,
            rect.w,
            (rect.h - row_h).max(0.0),
        );
        squarify_rec(&items[count..], &areas[count..], rem, out);
    }
}

fn squarify_tiles(
    ids: &[String],
    weights: &[f32],
    rect: TreemapRect,
    _gap: f32,
) -> Vec<(String, f32, TreemapRect)> {
    let mut out = Vec::with_capacity(ids.len());
    if ids.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
        return out;
    }
    let items: Vec<(String, f32)> = ids
        .iter()
        .cloned()
        .zip(weights.iter().copied())
        .collect();
    let total: f32 = weights.iter().copied().sum();
    if total <= 0.0 || !total.is_finite() {
        return out;
    }
    let scale = rect.w * rect.h / total;
    let areas: Vec<f32> = weights.iter().map(|w| (w * scale).max(0.0)).collect();
    squarify_rec(&items, &areas, rect, &mut out);
    out
}

/// The share of a section's colour in a leaf's fill: the leaf sits on the page in a
/// tint of its section's `cScale` slot (`mix(background, cScale<i>, 35%)`).
const LEAF_FILL_SHARE: f32 = 0.35;

/// The treemap's paint for one palette slot.
///
/// A section fills its `cScale<i>` slot, outlined in `cScalePeer<i>` (the slot darkened
/// by 10 points) and labelled with the slot's ink (`cScaleLabel<i>`); a leaf fills a
/// tint of the slot mixed into the page and takes contrast-aware ink for that fill
/// (`cScaleLeafLabel<i>`). A consumer's own `style`/`classDef` still wins.
struct TreemapPaint {
    fill: String,
    stroke: String,
    ink: String,
}

fn treemap_paint(slot: usize, section: bool, theme: &Theme) -> TreemapPaint {
    let scale = theme.scale_slot(slot);
    if section {
        TreemapPaint {
            fill: scale.fill,
            stroke: scale.peer,
            ink: scale.ink,
        }
    } else {
        let fill = tint_of(&theme.background, &scale.fill, LEAF_FILL_SHARE)
            .unwrap_or_else(|| scale.fill.clone());
        let ink = theme.ink_for(&fill);
        TreemapPaint {
            fill,
            stroke: scale.peer,
            ink,
        }
    }
}
