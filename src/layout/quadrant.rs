use std::collections::BTreeMap;

use crate::config::LayoutConfig;
use crate::ir::Graph;
use crate::theme::Theme;

use super::text::measure_label;
use super::{DiagramData, Layout, QuadrantLayout, QuadrantPointLayout, TextBlock};

fn quadrant_palette(_theme: &Theme) -> Vec<String> {
    vec![
        "#6366f1".to_string(), // indigo
        "#f59e0b".to_string(), // amber
        "#10b981".to_string(), // emerald
        "#ef4444".to_string(), // red
        "#8b5cf6".to_string(), // violet
        "#06b6d4".to_string(), // cyan
    ]
}

fn finite_unit_interval(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn compute_quadrant_layout(
    graph: &Graph,
    theme: &Theme,
    config: &LayoutConfig,
) -> Layout {
    let padding = theme.font_size * 1.6;
    let grid_size = 360.0;
    // Measure title
    let title = graph
        .quadrant
        .title
        .as_ref()
        .map(|t| measure_label(t, theme, config));
    let title_height = title.as_ref().map(|t| t.height + padding).unwrap_or(0.0);

    // Measure axis labels
    let x_left = graph
        .quadrant
        .x_axis_left
        .as_ref()
        .map(|t| measure_label(t, theme, config));
    let x_right = graph
        .quadrant
        .x_axis_right
        .as_ref()
        .map(|t| measure_label(t, theme, config));
    let y_bottom = graph
        .quadrant
        .y_axis_bottom
        .as_ref()
        .map(|t| measure_label(t, theme, config));
    let y_top = graph
        .quadrant
        .y_axis_top
        .as_ref()
        .map(|t| measure_label(t, theme, config));

    // Measure quadrant labels
    let q_labels: [Option<TextBlock>; 4] = [
        graph.quadrant.quadrant_labels[0]
            .as_ref()
            .map(|t| measure_label(t, theme, config)),
        graph.quadrant.quadrant_labels[1]
            .as_ref()
            .map(|t| measure_label(t, theme, config)),
        graph.quadrant.quadrant_labels[2]
            .as_ref()
            .map(|t| measure_label(t, theme, config)),
        graph.quadrant.quadrant_labels[3]
            .as_ref()
            .map(|t| measure_label(t, theme, config)),
    ];

    let y_axis_label_width = y_bottom
        .as_ref()
        .map(|t| t.width)
        .unwrap_or(0.0)
        .max(y_top.as_ref().map(|t| t.width).unwrap_or(0.0));
    let x_axis_height = x_left
        .as_ref()
        .map(|t| t.height + padding)
        .unwrap_or(padding);

    let axis_gap = theme.font_size * 2.2;
    let base_grid_x = (y_axis_label_width + axis_gap + padding).max(padding * 2.0);
    let grid_y = title_height + padding;

    // Measure points before fixing the canvas bounds. QuadrantPointLayout has a
    // single anchor shared by the marker and its label, so reserve only the
    // actual label overflow instead of a fixed blank margin on every side.
    let palette = quadrant_palette(theme);
    let measured_points: Vec<(f32, f32, TextBlock, String)> = graph
        .quadrant
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let x = finite_unit_interval(p.x);
            let y = finite_unit_interval(p.y);
            let label = measure_label(&p.label, theme, config);
            (x, y, label, palette[i % palette.len()].clone())
        })
        .collect();

    let min_point_left = measured_points
        .iter()
        .map(|(x, _, label, _)| base_grid_x + x * grid_size - label.width / 2.0)
        .fold(f32::INFINITY, f32::min);
    let left_overflow = if min_point_left.is_finite() {
        (padding - min_point_left).max(0.0)
    } else {
        0.0
    };
    let grid_x = base_grid_x + left_overflow;

    let mut content_right = grid_x + grid_size;
    for (x, _, label, _) in &measured_points {
        content_right = content_right.max(grid_x + x * grid_size + label.width / 2.0);
    }
    if let Some(title) = &title {
        content_right = content_right.max(grid_x + grid_size / 2.0 + title.width / 2.0);
    }
    if let Some(label) = &x_right {
        content_right = content_right.max(grid_x + grid_size * 0.75 + label.width / 2.0);
    }
    // Dense point clouds need extra room for the collision-free label placement
    // to fan labels out around the plot. Sparse charts stay compact.
    let label_area: f32 = measured_points
        .iter()
        .map(|(_, _, label, _)| label.width * label.height)
        .sum();
    let dense_margin = if label_area > grid_size * grid_size * 0.2 {
        160.0
    } else {
        0.0
    };
    let width = content_right + padding + dense_margin;

    let mut content_top = 0.0_f32;
    let mut content_bottom = grid_y + grid_size + x_axis_height;
    for (_, y, label, _) in &measured_points {
        let py = grid_y + (1.0 - y) * grid_size;
        content_top = content_top.min(py - label.height / 2.0);
        content_bottom = content_bottom.max(py + label.height / 2.0);
    }
    if let Some(label) = &x_left {
        content_bottom = content_bottom.max(grid_y + grid_size + 20.0 + label.height / 2.0);
    }
    if let Some(label) = &x_right {
        content_bottom = content_bottom.max(grid_y + grid_size + 20.0 + label.height / 2.0);
    }
    let top_shift = (-content_top + padding * 0.5).max(0.0);
    let grid_y = grid_y + top_shift;
    let height = content_bottom + top_shift + padding + dense_margin;

    let points: Vec<QuadrantPointLayout> = measured_points
        .into_iter()
        .map(|(x, y, label, color)| QuadrantPointLayout {
            label,
            x: grid_x + x * grid_size,
            y: grid_y + (1.0 - y) * grid_size,
            color,
        })
        .collect();

    Layout {
        kind: graph.kind,
        nodes: BTreeMap::new(),
        edges: Vec::new(),
        subgraphs: Vec::new(),
        width,
        height,
        diagram: DiagramData::Quadrant(QuadrantLayout {
            title,
            title_y: title_height / 2.0 + top_shift,
            x_axis_left: x_left,
            x_axis_right: x_right,
            y_axis_bottom: y_bottom,
            y_axis_top: y_top,
            quadrant_labels: q_labels,
            points,
            grid_x,
            grid_y,
            grid_width: grid_size,
            grid_height: grid_size,
        }),
    }
}
