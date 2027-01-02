//! Automatic colour assignment: mermaid-js's palette slots (`color-N`), the scale
//! palettes and the contrast ink they carry.
//!
//! These tests pin the render-level behaviour an audit viewer notices:
//!   * flowchart subgraphs take palette slots in source order, wrapping at 12,
//!   * authored `style` / `init` overrides still win over the derived palette,
//!   * pie slices, treemap tiles, mindmap sections, gantt bands, gitgraph branches and
//!     xychart series read their palettes instead of one flat colour.

use mermaid_rs_renderer::theme::{contrast_ratio, mix_colors, shift_hsl, tint_of};
use mermaid_rs_renderer::{
    LayoutConfig, RenderOptions, Theme, compute_layout, parse_mermaid, render, render_svg,
    render_with_options,
};

/// Every subgraph rectangle that carries a palette slot: `(color_id, fill, stroke, area)`.
fn slotted_rects(svg: &str) -> Vec<(String, String, String, f32)> {
    let mut out = Vec::new();
    for chunk in svg.split("<rect ").skip(1) {
        let tag = chunk.split("/>").next().unwrap_or(chunk);
        let attr = |name: &str| -> Option<String> {
            let needle = format!("{name}=\"");
            let start = tag.find(&needle)? + needle.len();
            let rest = &tag[start..];
            let end = rest.find('"')?;
            Some(rest[..end].to_string())
        };
        if let (Some(id), Some(fill), Some(stroke)) =
            (attr("data-color-id"), attr("fill"), attr("stroke"))
        {
            let width: f32 = attr("width").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let height: f32 = attr("height").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            out.push((id, fill, stroke, width * height));
        }
    }
    out
}

fn render_svg_with(source: &str, theme: &Theme) -> String {
    let parsed = parse_mermaid(source).expect("parses");
    let config = LayoutConfig::default();
    let layout = compute_layout(&parsed.graph, theme, &config);
    render_svg(&layout, theme, &config)
}

/// A source with real newlines: Rust's `\`-continuation would swallow the indentation
/// that mermaid's parsers rely on.
fn lines(lines: &[&str]) -> String {
    let mut out = String::new();
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[test]
fn flowchart_subgraphs_take_palette_slots_in_source_order() {
    let source = lines(&[
        "flowchart TD",
        "  subgraph outer[Outer]",
        "    subgraph inner[Inner]",
        "      I[Inner node]",
        "    end",
        "    O[Outer node]",
        "  end",
        "  subgraph second[Second]",
        "    S[Second node]",
        "  end",
    ]);
    let svg = render(&source).expect("flowchart renders");

    let slots = slotted_rects(&svg);
    assert_eq!(slots.len(), 3, "one slot per subgraph: {slots:?}");
    // A pre-order walk of the nesting forest: Outer (0), its child Inner (1), then
    // Second (2) — the same order mermaid-js's `paletteOrder` walks.
    let mut by_id: Vec<&(String, String, String, f32)> = slots.iter().collect();
    by_id.sort_by_key(|entry| entry.0.clone());
    let ids: Vec<&str> = by_id.iter().map(|entry| entry.0.as_str()).collect();
    assert_eq!(ids, vec!["color-0", "color-1", "color-2"]);

    // The largest rectangle is the outer subgraph, and it takes slot 0.
    let largest = slots
        .iter()
        .max_by(|a, b| a.3.partial_cmp(&b.3).unwrap())
        .expect("a rect");
    assert_eq!(largest.0, "color-0");
    assert_eq!(largest.1, "#fdf4ff", "bkgColorArray[0]");
    assert_eq!(largest.2, "#e879f9", "borderColorArray[0]");

    // Slots 1 and 2 are the next Tailwind pairs.
    assert_eq!(by_id[1].1, "#f0fdfa");
    assert_eq!(by_id[1].2, "#2dd4bf");
    assert_eq!(by_id[2].1, "#fff7ed");
    assert_eq!(by_id[2].2, "#fb923c");

    // The subgraph title uses contrast ink on the palette fill, not the muted slate.
    assert!(
        svg.contains("fill=\"#1E293B\""),
        "contrast ink on the title"
    );
    for (_, fill, _, _) in &slots {
        let ink = "#1E293B";
        assert!(
            contrast_ratio(ink, fill).unwrap() >= 4.5,
            "{ink} on {fill} should reach AA"
        );
    }
    // Rendering is deterministic: the slots never shuffle.
    assert_eq!(
        slotted_rects(&render_svg_with(&source, &Theme::default())),
        slots
    );
}

#[test]
fn subgraph_slots_wrap_after_twelve() {
    let mut source = String::from("flowchart TD\n");
    for i in 0..13 {
        source.push_str(&format!(
            "  subgraph s{i}[Section {i}]\n    n{i}[Node {i}]\n  end\n"
        ));
    }
    let svg = render(&source).expect("flowchart renders");
    let slots = slotted_rects(&svg);
    assert_eq!(slots.len(), 13, "one slot per subgraph: {slots:?}");
    let ids: Vec<&str> = slots.iter().map(|entry| entry.0.as_str()).collect();
    // Slot 11 is the last of the twelve, then the palette wraps back to slot 0.
    assert!(ids.contains(&"color-11"), "{ids:?}");
    assert_eq!(
        ids.iter().filter(|id| **id == "color-0").count(),
        2,
        "the thirteenth subgraph wraps into slot 0: {ids:?}"
    );
    assert_eq!(
        slots
            .iter()
            .filter(|entry| entry.0 == "color-0")
            .map(|entry| (entry.1.as_str(), entry.2.as_str()))
            .collect::<Vec<_>>(),
        vec![("#fdf4ff", "#e879f9"), ("#fdf4ff", "#e879f9")],
        "the wrapped slot is the same pair"
    );
}

#[test]
fn authored_subgraph_style_wins_over_the_palette() {
    let svg = render(&lines(&[
        "flowchart TD",
        "  subgraph a[Authored]",
        "    A[Alpha]",
        "  end",
        "  subgraph b[Palette]",
        "    B[Beta]",
        "  end",
        "  style a fill:#123456,stroke:#654321",
    ]))
    .expect("flowchart renders");

    // The authored style is spread last: its fill and stroke win.
    assert!(svg.contains("fill=\"#123456\""), "authored fill: {svg}");
    assert!(svg.contains("stroke=\"#654321\""), "authored stroke");
    assert!(
        !svg.contains("fill=\"#fdf4ff\""),
        "slot 0's fill is overridden"
    );
    // The authored subgraph still consumed slot 0, so the next one is slot 1.
    assert!(
        svg.contains("fill=\"#f0fdfa\" stroke=\"#2dd4bf\""),
        "the following subgraph takes slot 1"
    );
    assert!(svg.contains("data-color-id=\"color-1\""));
}

#[test]
fn classic_theme_paints_no_subgraph_palette() {
    let svg = render_with_options(
        &lines(&[
            "flowchart TD",
            "  subgraph a[Cluster]",
            "    A[Alpha]",
            "  end",
        ]),
        RenderOptions {
            theme: Theme::mermaid_default(),
            ..RenderOptions::default()
        },
    )
    .expect("flowchart renders");
    // The classic theme carries no `borderColorArray`, so the subgraph keeps the
    // theme's cluster colours and no slot id.
    assert!(svg.contains("fill=\"#FFFFDE\""), "classic cluster fill");
    assert!(svg.contains("stroke=\"#AAAA33\""), "classic cluster border");
    assert!(!svg.contains("data-color-id"), "{svg}");
}

#[test]
fn init_directive_palettes_override_the_derived_ones() {
    let svg = render(&lines(&[
        "%%{init: {\"themeVariables\": {\"borderColorArray\": \"#112233,#445566\", \"bkgColorArray\": [\"#ffeedd\",\"#ddeeff\"], \"cScale0\": \"#abcdef\"}}}%%",
        "flowchart TD",
        "  subgraph one[One]",
        "    A[A]",
        "  end",
        "  subgraph two[Two]",
        "    B[B]",
        "  end",
    ]))
    .expect("flowchart renders");

    let slots = slotted_rects(&svg);
    assert_eq!(slots.len(), 2, "{slots:?}");
    // The authored palette is used whole, and wraps after its own length.
    assert_eq!(slots[0].1, "#ffeedd");
    assert_eq!(slots[0].2, "#112233");
    assert_eq!(slots[1].1, "#ddeeff");
    assert_eq!(slots[1].2, "#445566");
    // The slot ink follows the authored fill, not a hard-coded slate.
    let ink = "#1E293B";
    assert!(contrast_ratio(ink, "#ffeedd").unwrap() >= 4.5);
    assert!(svg.contains(&format!("fill=\"{ink}\"")), "{svg}");

    // A numbered `cScale<n>` override keeps the rest of the derived scale and is what
    // the other diagram types read.
    let theme: Theme = serde_json::from_str(
        r##"{"c_scale":["#abcdef","#111111","#222222","#333333","#444444","#555555","#444444","#555555","#666666","#777777","#888888","#999999"]}"##,
    )
    .expect("theme parses");
    assert_eq!(theme.scale_slot(0).fill, "#abcdef");
    // The peer is derived from the authored entry.
    assert_eq!(
        theme.scale_slot(0).peer,
        shift_hsl("#abcdef", 0.0, -10.0).unwrap()
    );
}

#[test]
fn pie_slices_cycle_the_series_palette_with_slot_strokes() {
    let svg = render(&lines(&[
        "pie title Spend",
        "  \"Alpha\": 4",
        "  \"Beta\": 3",
        "  \"Gamma\": 2",
    ]))
    .expect("pie renders");
    let theme = Theme::default();
    let (first_fill, _) = theme.pie_slice_paint(0);
    let (second_fill, _) = theme.pie_slice_paint(1);
    assert!(
        svg.contains(&format!("fill=\"{first_fill}\"")),
        "slice 0 fill: {svg}"
    );
    assert!(
        svg.contains(&format!("fill=\"{second_fill}\"")),
        "slice 1 fill"
    );
    // Each slice is outlined in its slot's strong colour, not the page colour.
    assert!(svg.contains("stroke=\"#e879f9\""), "slot 0 outline");
    assert!(svg.contains("stroke=\"#2dd4bf\""), "slot 1 outline");
    // The fills are 50% mixes of those strong colours into the page.
    assert_eq!(first_fill, mix_colors("#FFFFFF", "#e879f9", 0.5).unwrap());
}

#[test]
fn treemap_tiles_take_scale_slots_with_contrast_ink() {
    let svg = render(&lines(&[
        "treemap-beta",
        "  \"Root\"",
        "    \"Section A\": 60",
        "      \"Leaf A1\": 40",
        "      \"Leaf A2\": 20",
        "    \"Section B\": 40",
        "      \"Leaf B1\": 40",
    ]))
    .expect("treemap renders");
    let theme = Theme::default();

    // The root is the first section, so it takes slot 0; Section A takes slot 1 and
    // Section B slot 2. Sections fill their `cScale` slot and are outlined in
    // `cScalePeer` (the slot darkened by 10 points).
    for slot in 0..3 {
        let section = theme.scale_slot(slot);
        assert!(
            svg.contains(&format!("fill=\"{}\"", section.fill)),
            "section slot {slot} should use {}",
            section.fill
        );
        assert!(
            svg.contains(&format!("stroke=\"{}\"", section.peer)),
            "section slot {slot} should be outlined in {}",
            section.peer
        );
    }

    // A leaf fills a tint of its section's slot mixed into the page, and its ink is the
    // contrast ink for that drawn fill.
    let leaf = tint_of("#FFFFFF", &theme.scale_slot(1).fill, 0.35).unwrap();
    assert!(
        svg.contains(&format!("fill=\"{leaf}\"")),
        "leaf fill {leaf}"
    );
    let ink = theme.ink_for(&leaf);
    assert_eq!(ink, "#1E293B");
    assert!(svg.contains(&format!("fill=\"{ink}\"")), "leaf ink {ink}");
    assert!(
        contrast_ratio(&ink, &leaf).unwrap() >= 4.5,
        "{ink} on {leaf} should reach AA"
    );
}

#[test]
fn mindmap_sections_take_scale_slots() {
    let svg = render(&lines(&[
        "mindmap",
        "  root((Root))",
        "    Branch one",
        "      Leaf a",
        "    Branch two",
        "      Leaf b",
    ]))
    .expect("mindmap renders");
    let theme = Theme::default();
    let fills: Vec<String> = (0..4).map(|slot| theme.scale_slot(slot).fill).collect();
    let mut seen = 0;
    for fill in &fills {
        if svg.contains(&format!("fill=\"{fill}\"")) {
            seen += 1;
        }
    }
    assert!(
        seen >= 2,
        "the mindmap sections should take different cScale slots: {fills:?}"
    );
    // The root keeps the git palette's slot 0.
    assert!(svg.contains(&format!("fill=\"{}\"", theme.git_palette()[0])));
}

#[test]
fn gantt_section_bands_take_scale_slots() {
    let svg = render(&lines(&[
        "gantt",
        "  title Plan",
        "  dateFormat YYYY-MM-DD",
        "  section Discovery",
        "  Interview :a1, 2026-01-01, 5d",
        "  section Build",
        "  Backend :a2, 2026-01-06, 5d",
        "  section Launch",
        "  Deploy :a3, 2026-01-11, 5d",
    ]))
    .expect("gantt renders");
    let theme = Theme::default();
    // The three bands read cScale slots 0, 1 and 2.
    for slot in 0..3 {
        let fill = theme.scale_slot(slot).fill;
        assert!(
            svg.contains(&format!("fill=\"{fill}\"")),
            "band {slot} should use {fill}"
        );
    }
}

#[test]
fn gitgraph_branches_take_the_git_palette() {
    let svg = render(&lines(&[
        "gitGraph",
        "  commit id: \"a\"",
        "  branch develop",
        "  commit id: \"b\"",
        "  checkout main",
        "  branch feature",
        "  commit id: \"c\"",
    ]))
    .expect("gitgraph renders");
    let theme = Theme::default();
    // The indigo family's git palette, slot by slot.
    for slot in 0..3 {
        let color = theme.git_palette()[slot].clone();
        assert!(svg.contains(&color), "branch {slot} should use {color}");
    }
    // Branch label ink is contrast ink on the branch colour.
    for (color, ink) in theme
        .git_palette()
        .iter()
        .zip(theme.git_branch_label_palette())
    {
        assert!(
            contrast_ratio(&ink, color).unwrap() >= 4.5,
            "{ink} on {color} should reach AA"
        );
    }
}

#[test]
fn xychart_series_take_the_plot_palette() {
    let svg = render(&lines(&[
        "xychart-beta",
        "  title \"Sales\"",
        "  x-axis [Q1, Q2, Q3]",
        "  y-axis \"Units\" 0 --> 100",
        "  bar [30, 50, 70]",
        "  line [40, 45, 60]",
    ]))
    .expect("xychart renders");
    let theme = Theme::default();
    // `plotColorArray`: a soft indigo for the bars, then the item colours.
    let plot = theme.plot_palette();
    assert_eq!(plot[0], "#c9cbf5");
    assert!(svg.contains(&format!("fill=\"{}\"", plot[0])), "bar fill");
    assert!(
        svg.contains(&format!("stroke=\"{}\"", plot[1])),
        "line stroke"
    );
}

#[test]
fn theme_serde_keeps_partial_palette_overrides() {
    let theme: Theme = serde_json::from_str(r##"{"border_color_array":["#ff0000","#00ff00"]}"##)
        .expect("partial theme parses");
    assert_eq!(theme.border_color_array.len(), 2);
    // The other palettes keep their defaults.
    assert_eq!(theme.bkg_color_array.len(), 12);
    let first = theme.slot_paint(0).unwrap();
    assert_eq!(first.stroke, "#ff0000");
    assert_eq!(first.fill, "#fdf4ff");
    // Two-slot palette wraps at two.
    assert_eq!(theme.slot_paint(2).unwrap().slot, 0);
    assert_eq!(theme.slot_paint(3).unwrap().stroke, "#00ff00");
}
