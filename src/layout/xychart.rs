use super::*;

/// Number of decimals needed so that `step`-spaced tick labels stay distinct.
fn tick_decimals(step: f32) -> usize {
    let step = step.abs();
    if step == 0.0 {
        return 0;
    }
    let mut decimals = 0usize;
    while decimals < 6 {
        let scale = 10f32.powi(decimals as i32);
        if ((step * scale).round() / scale - step).abs() <= step * 1e-3 {
            break;
        }
        decimals += 1;
    }
    decimals
}

/// The chart series palette: the theme's `plotColorArray` (mermaid-js's shared chart
/// palette, `BASE_PLOT` when the theme sets none), which the `default` theme fills with a
/// soft indigo followed by its item colours.
fn xychart_palette(theme: &Theme) -> Vec<String> {
    let palette = theme.plot_palette();
    if palette.is_empty() {
        vec![theme.primary_border_color.clone()]
    } else {
        palette
    }
}

pub(super) fn compute_xychart_layout(
    graph: &Graph,
    theme: &Theme,
    config: &LayoutConfig,
) -> Layout {
    let data = &graph.xychart;
    let horizontal = data.horizontal;
    let padding = 40.0;
    let font = theme.font_size.max(12.0);
    let legend_font = (font * 0.85).max(10.0);

    let title = data.title.as_ref().map(|t| measure_label(t, theme, config));
    let title_height = title
        .as_ref()
        .map(|t| (t.height + 12.0).max(30.0))
        .unwrap_or(0.0);

    let colors = xychart_palette(theme);
    let series_colors: Vec<String> = (0..data.series.len())
        .map(|idx| colors[idx % colors.len()].clone())
        .collect();

    // Legend: one compact row (wraps into additional rows when needed).
    let legend_entries: Vec<(String, TextBlock, String, crate::ir::XYSeriesKind)> = data
        .series
        .iter()
        .enumerate()
        .filter_map(|(idx, s)| {
            let label = s.label.as_ref()?;
            let block = measure_label_with_font_size(
                label,
                legend_font,
                config,
                false,
                theme.font_family.as_str(),
            );
            Some((label.clone(), block, series_colors[idx].clone(), s.kind))
        })
        .collect();

    let category_blocks: Vec<_> = data
        .x_axis_categories
        .iter()
        .map(|c| measure_label(c, theme, config))
        .collect();
    let max_cat_width = category_blocks
        .iter()
        .map(|b| b.width)
        .fold(0.0_f32, f32::max);
    let max_cat_height = category_blocks
        .iter()
        .map(|b| b.height)
        .fold(0.0_f32, f32::max);

    let measured_pair_spacing = data
        .x_axis_categories
        .windows(2)
        .map(|pair| {
            let wa = measure_label(&pair[0], theme, config).width;
            let wb = measure_label(&pair[1], theme, config).width;
            (wa + wb) / 2.0 + 12.0
        })
        .fold(0.0_f32, f32::max);
    let plot_width = if horizontal {
        400.0_f32
    } else {
        400.0_f32.max(measured_pair_spacing * data.x_axis_categories.len().max(1) as f32)
    };
    let plot_height = if horizontal {
        let count = data.x_axis_categories.len().max(1);
        (count as f32 * 54.0).max(220.0)
    } else {
        250.0
    };
    let y_axis_width = if horizontal {
        max_cat_width + 24.0
    } else {
        60.0
    };
    let axis_label_band = 26.0_f32;
    let x_axis_height = if horizontal {
        max_cat_height.max(font) + 18.0 + axis_label_band * 2.0
    } else {
        max_cat_height + 16.0 + axis_label_band
    };

    let base_content_width = y_axis_width + plot_width;
    let legend_swatch = 10.0_f32;
    let legend_gap = 14.0_f32;
    let legend_row_h = legend_font * 1.45;
    let mut legend_placements: Vec<(f32, f32, usize)> = Vec::new();
    let mut rows: Vec<(f32, Vec<usize>)> = Vec::new();
    let mut current_row: Vec<usize> = Vec::new();
    let mut current_w = 0.0_f32;
    for (idx, (_, block, _, _)) in legend_entries.iter().enumerate() {
        let entry_w = legend_swatch + 6.0 + block.width;
        if !current_row.is_empty() && current_w + legend_gap + entry_w > base_content_width {
            rows.push((current_w, std::mem::take(&mut current_row)));
            current_w = 0.0;
        }
        if !current_row.is_empty() {
            current_w += legend_gap;
        }
        current_w += entry_w;
        current_row.push(idx);
    }
    if !current_row.is_empty() {
        rows.push((current_w, current_row));
    }
    let legend_row_count = rows.len();
    let legend_height = if legend_row_count == 0 {
        0.0
    } else {
        legend_row_count as f32 * legend_row_h + 8.0
    };

    let content_width =
        base_content_width.max(rows.iter().map(|(w, _)| *w).fold(0.0_f32, f32::max));
    let width = padding * 2.0 + content_width;
    let plot_x = padding + y_axis_width;
    let plot_y = padding + title_height + legend_height;

    // Layout legend rows centered over the plot area.
    let mut legend_base_y = padding + title_height;
    for (row_w, row) in &rows {
        let mut x = plot_x + (plot_width - row_w) / 2.0;
        let y = legend_base_y + legend_row_h / 2.0;
        for &idx in row {
            let (_, block, _, _) = &legend_entries[idx];
            legend_placements.push((x, y, idx));
            x += legend_swatch + 6.0 + block.width + legend_gap;
        }
        legend_base_y += legend_row_h;
    }
    let legend: Vec<XYChartLegendItem> = legend_placements
        .into_iter()
        .map(|(x, y, idx)| {
            let (_, block, color, kind) = &legend_entries[idx];
            XYChartLegendItem {
                x,
                y,
                label: block.clone(),
                color: color.clone(),
                kind: *kind,
            }
        })
        .collect();

    let all_values: Vec<f32> = data
        .series
        .iter()
        .flat_map(|s| s.values.iter().copied().filter(|v| v.is_finite()))
        .collect();
    let min_val = data
        .y_axis_min
        .filter(|v| v.is_finite())
        .unwrap_or_else(|| all_values.iter().copied().fold(0.0_f32, f32::min).min(0.0));
    let max_val = data
        .y_axis_max
        .filter(|v| v.is_finite())
        .unwrap_or_else(|| all_values.iter().copied().fold(0.0_f32, f32::max));
    let raw_range = max_val - min_val;
    let range = if raw_range.abs() < 1e-6 {
        1.0
    } else {
        raw_range
    };

    let num_categories = data
        .x_axis_categories
        .len()
        .max(
            data.series
                .iter()
                .map(|s| s.values.len())
                .max()
                .unwrap_or(0),
        )
        .max(1);
    let bar_count = data
        .series
        .iter()
        .filter(|s| s.kind == crate::ir::XYSeriesKind::Bar)
        .count()
        .max(1);

    let mut bars = Vec::new();
    let mut lines = Vec::new();
    let mut point_labels = Vec::new();

    if horizontal {
        let group_h = plot_height / num_categories as f32;
        let bar_thickness = ((group_h * 0.62) / bar_count as f32).max(4.0);
        let zero_frac = ((0.0 - min_val) / range).clamp(0.0, 1.0);
        let zero_x = plot_x + zero_frac * plot_width;
        let mut bar_series_idx = 0usize;
        for (series_idx, series) in data.series.iter().enumerate() {
            let color = series_colors[series_idx].clone();
            match series.kind {
                crate::ir::XYSeriesKind::Bar => {
                    for (i, value) in series.values.iter().copied().enumerate() {
                        if !value.is_finite() || i >= num_categories {
                            continue;
                        }
                        let frac = ((value - min_val) / range).clamp(0.0, 1.0);
                        let val_x = plot_x + frac * plot_width;
                        let x0 = zero_x.min(val_x);
                        let bar_w = (zero_x - val_x).abs().max(2.0);
                        let cy = plot_y + (i as f32 + 0.5) * group_h;
                        let y = cy - (bar_count as f32 * bar_thickness) / 2.0
                            + bar_series_idx as f32 * bar_thickness;
                        bars.push(XYChartBarLayout {
                            x: x0,
                            y,
                            width: bar_w,
                            height: (bar_thickness - 2.0).max(2.0),
                            value,
                            color: color.clone(),
                        });
                    }
                    bar_series_idx += 1;
                }
                crate::ir::XYSeriesKind::Line => {
                    let points: Vec<(f32, f32)> = series
                        .values
                        .iter()
                        .enumerate()
                        .filter(|(i, v)| v.is_finite() && *i < num_categories)
                        .map(|(i, v)| {
                            let x = plot_x + ((v - min_val) / range).clamp(0.0, 1.0) * plot_width;
                            let y = plot_y + (i as f32 + 0.5) * group_h;
                            (x, y)
                        })
                        .collect();
                    if let Some(labels) = data.point_labels.get(&series_idx) {
                        for (idx, text) in labels {
                            if let Some(&(x, y)) = points.get(*idx) {
                                let block = measure_label_with_font_size(
                                    text,
                                    font * 0.8,
                                    config,
                                    false,
                                    theme.font_family.as_str(),
                                );
                                let lx = x.clamp(
                                    plot_x + block.width / 2.0 + 2.0,
                                    plot_x + plot_width - block.width / 2.0 - 2.0,
                                );
                                let ly = (y - block.height / 2.0 - 6.0)
                                    .max(plot_y + block.height / 2.0 + 2.0);
                                point_labels.push(XYChartPointLabel {
                                    x: lx,
                                    y: ly,
                                    label: block,
                                    color: theme.primary_text_color.clone(),
                                });
                            }
                        }
                    }
                    lines.push(XYChartLineLayout { points, color });
                }
            }
        }
    } else {
        let group_w = plot_width / num_categories as f32;
        let bar_padding = group_w * 0.1;
        let bar_width = ((group_w - bar_padding * 2.0) / bar_count as f32).max(2.0);
        let mut bar_series_idx = 0usize;
        for (series_idx, series) in data.series.iter().enumerate() {
            let color = series_colors[series_idx].clone();
            match series.kind {
                crate::ir::XYSeriesKind::Bar => {
                    for (i, value) in series.values.iter().copied().enumerate() {
                        if !value.is_finite() || i >= num_categories {
                            continue;
                        }
                        let frac = ((value - min_val) / range).clamp(0.0, 1.0);
                        let x = plot_x
                            + i as f32 * group_w
                            + bar_padding
                            + bar_series_idx as f32 * bar_width;
                        let zero_frac = ((0.0 - min_val) / range).clamp(0.0, 1.0);
                        let zero_y = plot_y + plot_height - zero_frac * plot_height;
                        let val_y = plot_y + plot_height - frac * plot_height;
                        let y = zero_y.min(val_y);
                        let h = (zero_y - val_y).abs().max(2.0);
                        bars.push(XYChartBarLayout {
                            x,
                            y,
                            width: (bar_width - 2.0).max(2.0),
                            height: h,
                            value,
                            color: color.clone(),
                        });
                    }
                    bar_series_idx += 1;
                }
                crate::ir::XYSeriesKind::Line => {
                    let points: Vec<(f32, f32)> = series
                        .values
                        .iter()
                        .enumerate()
                        .filter(|(i, v)| v.is_finite() && *i < num_categories)
                        .map(|(i, v)| {
                            let x = plot_x + (i as f32 + 0.5) * group_w;
                            let y = plot_y + plot_height
                                - ((v - min_val) / range).clamp(0.0, 1.0) * plot_height;
                            (x, y)
                        })
                        .collect();
                    if let Some(labels) = data.point_labels.get(&series_idx) {
                        for (idx, text) in labels {
                            if let Some(&(x, y)) = points.get(*idx) {
                                let block = measure_label_with_font_size(
                                    text,
                                    font * 0.8,
                                    config,
                                    false,
                                    theme.font_family.as_str(),
                                );
                                let lx = x.clamp(
                                    plot_x + block.width / 2.0 + 2.0,
                                    plot_x + plot_width - block.width / 2.0 - 2.0,
                                );
                                let ly = (y - block.height / 2.0 - 6.0)
                                    .max(plot_y + block.height / 2.0 + 2.0);
                                point_labels.push(XYChartPointLabel {
                                    x: lx,
                                    y: ly,
                                    label: block,
                                    color: theme.primary_text_color.clone(),
                                });
                            }
                        }
                    }
                    lines.push(XYChartLineLayout { points, color });
                }
            }
        }
    }

    let x_axis_categories: Vec<(String, f32)> = data
        .x_axis_categories
        .iter()
        .enumerate()
        .map(|(i, cat)| {
            if horizontal {
                let cy = plot_y + (i as f32 + 0.5) * (plot_height / num_categories as f32);
                (cat.clone(), cy)
            } else {
                let cx = plot_x + (i as f32 + 0.5) * (plot_width / num_categories as f32);
                (cat.clone(), cx)
            }
        })
        .collect();

    let num_ticks = 5usize;
    let tick_step = range / num_ticks as f32;
    let decimals = tick_decimals(tick_step);
    let y_axis_ticks: Vec<(String, f32)> = (0..=num_ticks)
        .map(|i| {
            let value = min_val + (i as f32 / num_ticks as f32) * range;
            let frac = i as f32 / num_ticks as f32;
            if horizontal {
                let x = plot_x + frac * plot_width;
                (format!("{:.*}", decimals, value), x)
            } else {
                let y = plot_y + plot_height - frac * plot_height;
                (format!("{:.*}", decimals, value), y)
            }
        })
        .collect();

    let x_axis_label = data
        .x_axis_label
        .as_ref()
        .map(|l| measure_label_with_font_size(l, font, config, true, theme.font_family.as_str()));
    let y_axis_label = data
        .y_axis_label
        .as_ref()
        .map(|l| measure_label_with_font_size(l, font, config, true, theme.font_family.as_str()));

    let x_axis_height = x_axis_height.max(
        y_axis_label
            .as_ref()
            .map(|l| l.height + 20.0)
            .unwrap_or(0.0),
    );
    let height = plot_y + plot_height + x_axis_height + padding * 0.6;

    Layout {
        kind: graph.kind,
        nodes: BTreeMap::new(),
        edges: Vec::new(),
        subgraphs: Vec::new(),
        diagram: DiagramData::XYChart(XYChartLayout {
            title,
            title_y: padding + title_height / 2.0,
            x_axis_label,
            x_axis_label_y: plot_y + plot_height + max_cat_height + 16.0 + axis_label_band * 0.5,
            y_axis_label,
            y_axis_label_x: if horizontal {
                padding * 0.4
            } else {
                padding * 0.5
            },
            x_axis_categories,
            y_axis_ticks,
            bars,
            lines,
            legend,
            point_labels,
            horizontal,
            plot_x,
            plot_y,
            plot_width,
            plot_height,
            width,
            height,
        }),
        width,
        height,
    }
}
