use std::collections::{BTreeMap, HashMap};

use super::text::measure_label_with_font_size;
use super::*;

#[derive(Clone)]
struct LabelRequest {
    preferred: (f32, f32),
    label: TextBlock,
    color: String,
}

fn venn_palette() -> Vec<String> {
    vec![
        "#ff6b6b".to_string(),
        "#4dabf7".to_string(),
        "#51cf66".to_string(),
        "#ffd43b".to_string(),
        "#cc5de8".to_string(),
        "#22b8cf".to_string(),
        "#ff922b".to_string(),
        "#94d82d".to_string(),
    ]
}

fn rect_overlap(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 && a.0 + a.2 > b.0 && a.1 < b.1 + b.3 && a.1 + a.3 > b.1
}

fn place_label(
    req: LabelRequest,
    occupied: &mut Vec<(f32, f32, f32, f32)>,
    bounds: (f32, f32),
) -> VennLabelLayout {
    let w = req.label.width.max(1.0);
    let h = req.label.height.max(1.0);
    let (max_w, max_h) = bounds;
    let gap = 4.0_f32;
    let mut chosen = req.preferred;
    let offsets = [
        (0.0, 0.0),
        (0.0, h + gap),
        (0.0, -(h + gap)),
        (w * 0.5 + gap, h * 0.5 + gap),
        (-(w * 0.5 + gap), h * 0.5 + gap),
        (w * 0.5 + gap, -(h * 0.5 + gap)),
        (-(w * 0.5 + gap), -(h * 0.5 + gap)),
    ];
    'outer: for ring in 0..24 {
        for (ox, oy) in offsets {
            let scale = if ring == 0 { 0.0 } else { ring as f32 * 0.5 };
            let cx =
                (req.preferred.0 + ox * (1.0 + scale)).clamp(w / 2.0 + 8.0, max_w - w / 2.0 - 8.0);
            let cy =
                (req.preferred.1 + oy * (1.0 + scale)).clamp(h / 2.0 + 8.0, max_h - h / 2.0 - 8.0);
            let rect = (cx - w / 2.0 - 2.0, cy - h / 2.0 - 1.0, w + 4.0, h + 2.0);
            if !occupied.iter().any(|r| rect_overlap(*r, rect)) {
                chosen = (cx, cy);
                occupied.push(rect);
                break 'outer;
            }
        }
    }
    VennLabelLayout {
        x: chosen.0,
        y: chosen.1,
        label: req.label,
        color: req.color,
    }
}

pub(super) fn compute_venn_layout(graph: &Graph, theme: &Theme, config: &LayoutConfig) -> Layout {
    let font = theme.font_size.max(14.0);
    let data = &graph.venn;
    let palette = venn_palette();
    let n = data.sets.len().max(1);

    let width = 760.0_f32;
    let title = graph.title.as_ref().map(|t| {
        measure_label_with_font_size(t, font * 1.35, config, false, theme.font_family.as_str())
    });
    let title_band = title.as_ref().map(|t| t.height + 26.0).unwrap_or(20.0);
    let max_size = data
        .sets
        .iter()
        .map(|s| s.size)
        .fold(0.0_f32, f32::max)
        .max(0.001);
    let base_r = match n {
        1 => 150.0,
        2 => 125.0,
        3 => 110.0,
        _ => 95.0,
    };
    let center_x = width / 2.0;
    let center_y = title_band + 210.0;
    let height = center_y + 260.0;

    let palette_colors = palette.clone();
    let mut circles = Vec::new();
    let mut center_of: HashMap<String, (f32, f32)> = HashMap::new();
    for (idx, set) in data.sets.iter().enumerate() {
        let radius = base_r * (set.size / max_size).sqrt().clamp(0.72, 1.08);
        let (dx, dy) = match n {
            1 => (0.0, 0.0),
            2 => {
                let d = radius * 0.55 + 40.0;
                if idx == 0 { (-d, 0.0) } else { (d, 0.0) }
            }
            3 => {
                let angle = std::f32::consts::FRAC_PI_2 + idx as f32 * std::f32::consts::TAU / 3.0;
                let d = radius * 0.62;
                (angle.cos() * d, angle.sin() * d)
            }
            _ => {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + idx as f32 * std::f32::consts::TAU / n as f32;
                let d = base_r * 0.72;
                (angle.cos() * d, angle.sin() * d)
            }
        };
        let cx = center_x + dx;
        let cy = center_y + dy;
        center_of.insert(set.id.clone(), (cx, cy));
        let style = graph.node_styles.get(&set.id).cloned().unwrap_or_default();
        let fill = style
            .fill
            .clone()
            .filter(|f| f != "none")
            .unwrap_or_else(|| palette_colors[idx % palette_colors.len()].clone());
        let stroke = style
            .stroke
            .clone()
            .filter(|s| s != "none")
            .unwrap_or_else(|| fill.clone());
        let stroke_width = style.stroke_width.unwrap_or(1.5).max(0.5);
        circles.push(VennCircleLayout {
            id: set.id.clone(),
            label: set.label.clone(),
            x: cx,
            y: cy,
            radius,
            fill,
            stroke,
            stroke_width,
        });
    }

    let mut requests: Vec<LabelRequest> = Vec::new();
    // Set labels near the outer edge of their circle.
    for (idx, circle) in circles.iter().enumerate() {
        let set = &data.sets[idx];
        let style = graph.node_styles.get(&set.id).cloned().unwrap_or_default();
        let color = style
            .text_color
            .clone()
            .unwrap_or_else(|| theme.primary_text_color.clone());
        let label = measure_label_with_font_size(
            &set.label,
            font * 1.05,
            config,
            false,
            theme.font_family.as_str(),
        );
        let angle = if n == 1 {
            -std::f32::consts::FRAC_PI_2
        } else {
            ((circle.y - center_y).atan2(circle.x - center_x)).max(-std::f32::consts::PI)
        };
        let lx = circle.x + angle.cos() * (circle.radius * 0.72);
        let ly = circle.y + angle.sin() * (circle.radius * 0.72);
        requests.push(LabelRequest {
            preferred: (lx, ly),
            label,
            color,
        });
    }
    // Union labels near the centroid of their member sets.
    for union in &data.unions {
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut count = 0.0;
        for id in &union.sets {
            if let Some((cx, cy)) = center_of.get(id) {
                sx += cx;
                sy += cy;
                count += 1.0;
            }
        }
        let pref = if count > 0.0 {
            (sx / count, sy / count)
        } else {
            (center_x, center_y)
        };
        let style = graph
            .node_styles
            .get(&union.id)
            .cloned()
            .unwrap_or_default();
        let color = style
            .text_color
            .clone()
            .unwrap_or_else(|| theme.primary_text_color.clone());
        let label = measure_label_with_font_size(
            &union.label,
            font,
            config,
            false,
            theme.font_family.as_str(),
        );
        requests.push(LabelRequest {
            preferred: pref,
            label,
            color,
        });
    }
    // Text labels.
    for text in &data.texts {
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut count = 0.0;
        for id in &text.sets {
            if let Some((cx, cy)) = center_of.get(id) {
                sx += cx;
                sy += cy;
                count += 1.0;
            }
        }
        let pref = if count > 0.0 {
            (sx / count, sy / count + 18.0)
        } else {
            (center_x, center_y)
        };
        let style = text
            .id
            .as_ref()
            .and_then(|id| graph.node_styles.get(id))
            .cloned()
            .unwrap_or_default();
        let color = style
            .text_color
            .clone()
            .unwrap_or_else(|| theme.primary_text_color.clone());
        let label = measure_label_with_font_size(
            &text.label,
            font * 0.92,
            config,
            false,
            theme.font_family.as_str(),
        );
        requests.push(LabelRequest {
            preferred: pref,
            label,
            color,
        });
    }

    let mut occupied = Vec::new();
    let mut labels = Vec::new();
    // Sort larger labels first for stable placement.
    requests.sort_by(|a, b| {
        (b.label.width * b.label.height)
            .partial_cmp(&(a.label.width * a.label.height))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for req in requests {
        labels.push(place_label(req, &mut occupied, (width, height)));
    }

    Layout {
        kind: graph.kind,
        nodes: BTreeMap::new(),
        edges: Vec::new(),
        subgraphs: Vec::new(),
        width,
        height,
        diagram: DiagramData::Venn(VennLayout {
            title,
            circles,
            labels,
            width,
            height,
        }),
    }
}
