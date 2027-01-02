use std::collections::BTreeMap;

use super::text::measure_label_with_font_size;
use super::*;

pub(super) fn compute_treeview_layout(
    graph: &Graph,
    theme: &Theme,
    config: &LayoutConfig,
) -> Layout {
    let font = theme.font_size.max(16.0);
    let pad = 20.0_f32;
    let indent = 22.0_f32;
    let icon_size = 12.0_f32;
    let icon_gap = 8.0_f32;
    let row_gap = 8.0_f32;
    let desc_gap = 18.0_f32;

    let title = graph.title.as_ref().map(|t| {
        measure_label_with_font_size(t, font * 1.1, config, false, theme.font_family.as_str())
    });
    let title_band = title.as_ref().map(|t| t.height + 18.0).unwrap_or(0.0);

    let mut rows = Vec::new();
    let mut y = pad + title_band;
    let mut max_right = 0.0_f32;
    for node in &graph.treeview.nodes {
        let label = measure_label_with_font_size(
            &node.label,
            font,
            config,
            false,
            theme.font_family.as_str(),
        );
        let desc = node.description.as_ref().map(|d| {
            measure_label_with_font_size(
                d,
                (font * 0.85).max(11.0),
                config,
                false,
                theme.font_family.as_str(),
            )
        });
        let row_h = label
            .height
            .max(desc.as_ref().map(|d| d.height).unwrap_or(0.0))
            .max(font * 1.2)
            + row_gap;
        let row_x = pad;
        let content_x = pad + node.depth as f32 * indent;
        let label_x = content_x + icon_size + icon_gap;
        let mut right = label_x + label.width;
        if let Some(d) = desc.as_ref() {
            right = label_x + label.width + desc_gap + d.width;
        }
        // Also allow connector space for the row background.
        max_right = max_right.max(right);
        rows.push(TreeViewNodeLayout {
            id: node.id.clone(),
            x: label_x,
            y: y + row_h / 2.0,
            width: label.width,
            height: label.height,
            row_x,
            row_width: 0.0,
            depth: node.depth,
            label,
            description: desc,
            icon: node.icon.clone(),
            is_dir: node.is_dir,
            highlight: node.highlight
                || node
                    .classes
                    .iter()
                    .any(|c| c.eq_ignore_ascii_case("highlight")),
        });
        y += row_h;
    }
    let width = (max_right + pad).max(220.0);
    for row in &mut rows {
        row.row_width = width - row.row_x * 2.0;
    }
    let height = y + pad;

    Layout {
        kind: graph.kind,
        nodes: BTreeMap::new(),
        edges: Vec::new(),
        subgraphs: Vec::new(),
        width,
        height,
        diagram: DiagramData::TreeView(TreeViewLayout {
            title,
            rows,
            width,
            height,
        }),
    }
}
