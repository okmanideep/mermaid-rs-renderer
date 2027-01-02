//! Default theme and override-precedence coverage.
//!
//! The renderer now defaults to a soft, monospace aesthetic. These tests pin
//! the parts of that aesthetic that are contractual:
//!   * monospace typography and the slate palette,
//!   * rounded nodes with a browser/resvg-compatible shadow filter,
//!   * rounded connectors and floating edge-label pills,
//!   * softly tinted dashed subgraphs,
//!   * explicit themes/options and Mermaid style directives still winning.

use mermaid_rs_renderer::{
    Config, LayoutConfig, RenderOptions, Theme, compute_layout, parse_mermaid, render,
    render_with_options,
};

#[test]
fn default_render_uses_monospace_aesthetic() {
    let svg = render(
        "flowchart TD\n\
           subgraph ingest[Ingestion Pipeline]\n\
             A[Alpha] -->|validate| B{Beta}\n\
           end\n\
           B --> C[Gamma]\n",
    )
    .expect("flowchart renders");

    // Typography and palette.
    assert!(svg.contains("JetBrains Mono"));
    assert!(
        svg.contains(".SF NS Mono"),
        "the monospace stack should include a medium-weight fallback"
    );
    assert!(svg.contains("font-size=\"14\""));
    assert!(svg.contains("font-weight=\"500\""), "medium text weight");
    assert!(svg.contains("#1E293B"), "dark slate text");
    assert!(svg.contains("stroke=\"#64748B\""), "muted slate connectors");
    assert!(svg.contains("stroke=\"#CBD5E1\""), "refined node borders");

    // Rounded nodes + soft drop shadow (classic filter primitive chain).
    assert!(svg.contains("<filter id=\"mmdr-node-shadow\""));
    assert!(svg.contains("feGaussianBlur"));
    assert!(svg.contains("feFlood"));
    assert!(
        svg.matches("feGaussianBlur").count() >= 3,
        "shadows should use layered blur passes for a smooth falloff"
    );
    assert!(
        svg.contains("x=\"-100%\" y=\"-100%\" width=\"300%\" height=\"300%\""),
        "the filter region must be large enough to avoid hard shadow cutoffs"
    );
    assert!(svg.contains("rx=\"10.00\" ry=\"10.00\""));
    assert!(svg.contains("stroke-width=\"1.5\""));
    assert!(svg.contains("stroke-width=\"2.5\""), "thicker connectors");

    // Floating edge-label pill.
    assert!(
        svg.contains(
            "rx=\"12.00\" ry=\"12.00\" fill=\"#FFFFFF\" fill-opacity=\"1.00\" stroke=\"#E2E8F0\""
        ),
        "edge labels should render inside white pills with a light stroke"
    );
    assert!(
        svg.contains("stroke-width=\"1.00\" filter=\"url(#mmdr-node-shadow)\""),
        "edge-label pills should share the soft node shadow"
    );

    // The subgraph takes palette slot 0 (mermaid-js `borderColorArray` /
    // `bkgColorArray`: Tailwind-400 inside Tailwind-50), still dashed and
    // generously rounded, with contrast ink on its title.
    assert!(
        svg.contains("fill=\"#fdf4ff\" stroke=\"#e879f9\""),
        "the subgraph should use palette slot 0: {svg}"
    );
    assert!(svg.contains("data-color-id=\"color-0\""));
    assert!(svg.contains("stroke-dasharray=\"4 3\""));
    assert!(svg.contains("text-anchor=\"start\""));
    assert!(
        svg.contains("fill=\"#1E293B\""),
        "contrast ink on the title"
    );

    // Rounded, straight-backed arrowhead instead of the old triangle.
    assert!(svg.contains(" Q 0.00,0.00 "));
    assert!(svg.contains("stroke-linejoin=\"round\""));
    assert!(svg.contains("stroke-linecap=\"round\""));
}

#[test]
fn explicit_modern_theme_keeps_legacy_style() {
    let svg = render_with_options(
        "flowchart LR\n  A[Alpha] --> B[Beta]\n",
        RenderOptions::modern(),
    )
    .expect("flowchart renders");

    assert!(!svg.contains("mmdr-node-shadow"));
    assert!(
        svg.contains("rx=\"3.00\" ry=\"3.00\""),
        "legacy node radius"
    );
    assert!(svg.contains("stroke-width=\"2\""), "legacy connector width");
    assert!(svg.contains("#F8FAFC"), "modern theme fill");
}

#[test]
fn class_def_style_and_link_style_override_defaults() {
    let svg = render(
        "flowchart LR\n\
           classDef hot fill:#FEF3C7,stroke:#F59E0B,color:#92400E,stroke-width:2\n\
           A[Alpha] -->|go| B[Beta]\n\
           class B hot\n\
           style A fill:#ECFEFF,stroke:#06B6D4,stroke-width:3\n\
           linkStyle 0 stroke:#EF4444,stroke-width:2.5\n",
    )
    .expect("flowchart renders");

    // classDef
    assert!(svg.contains("fill=\"#FEF3C7\""));
    assert!(svg.contains("stroke=\"#F59E0B\""));
    assert!(svg.contains("fill=\"#92400E\""));
    // style
    assert!(svg.contains("fill=\"#ECFEFF\""));
    assert!(svg.contains("stroke=\"#06B6D4\""));
    // linkStyle
    assert!(svg.contains("stroke=\"#EF4444\""));
    assert!(svg.contains("stroke-width=\"2.5\""));
}

#[test]
fn partial_theme_and_layout_json_fall_back_to_defaults() {
    let theme: Theme =
        serde_json::from_str(r##"{"primary_color":"#123456"}"##).expect("partial theme parses");
    assert_eq!(theme.primary_color, "#123456");
    assert_eq!(theme.node_corner_radius, 10.0);
    assert_eq!(theme.node_stroke_width, 1.5);
    assert!(theme.node_shadow);
    assert_eq!(theme.edge_label_corner_radius, 12.0);

    let layout: LayoutConfig =
        serde_json::from_str(r#"{"node_spacing":42.0}"#).expect("partial layout parses");
    assert_eq!(layout.node_spacing, 42.0);
    assert_eq!(layout.rank_spacing, 72.0);
    assert_eq!(layout.node_padding_x, 16.0);
    assert_eq!(layout.node_padding_y, 12.0);
    assert_eq!(layout.edge_label_padding_x, 6.0);
    assert_eq!(layout.edge_label_padding_y, 3.0);
}

#[test]
fn default_config_and_render_options_use_default_theme() {
    assert_eq!(
        Config::default().theme.font_family,
        Theme::default().font_family
    );
    assert_eq!(
        RenderOptions::default().theme.font_family,
        Theme::default().font_family
    );
    assert_eq!(
        Theme::from_name("default")
            .expect("default preset resolves")
            .font_family,
        Theme::default().font_family
    );

    // Named presets keep their previous palettes.
    assert_eq!(Theme::modern().primary_color, "#F8FAFC");
    assert_eq!(Theme::mermaid_default().primary_color, "#ECECFF");
    assert_eq!(Theme::dark().background, "#333333");
}

#[test]
fn monospace_labels_fit_inside_node_padding() {
    let parsed =
        parse_mermaid("flowchart LR\n  A[iiiiiiiiiiiiiiiiiiii] --> B[WWWWWWWWWWWWWWWWWWWW]\n")
            .expect("flowchart parses");
    let theme = Theme::default();
    let config = LayoutConfig::default();
    let layout = compute_layout(&parsed.graph, &theme, &config);

    for node in layout
        .nodes
        .values()
        .filter(|node| !node.hidden && node.anchor_subgraph.is_none())
    {
        assert!(
            node.label.width + config.node_padding_x * 2.0 <= node.width + 0.5,
            "{} label ({}) must fit inside node width {}",
            node.id,
            node.label.width,
            node.width
        );
        assert!(
            node.label.height + config.node_padding_y * 2.0 <= node.height + 0.5,
            "{} label ({}) must fit inside node height {}",
            node.id,
            node.label.height,
            node.height
        );
    }
}

#[test]
fn default_theme_assigns_a_palette_slot_per_subgraph() {
    // Two sibling subgraphs take slots 0 and 1; neither falls back to the flat
    // slate cluster fill the default theme used before.
    let svg = render(
        "flowchart TD\n\
         subgraph one[One]\n  A[Alpha]\n end\n\
         subgraph two[Two]\n  B[Beta]\n end\n",
    )
    .expect("flowchart renders");
    assert!(svg.contains("data-color-id=\"color-0\""));
    assert!(svg.contains("data-color-id=\"color-1\""));
    assert!(svg.contains("fill=\"#fdf4ff\" stroke=\"#e879f9\""));
    assert!(svg.contains("fill=\"#f0fdfa\" stroke=\"#2dd4bf\""));
    assert!(
        !svg.contains("fill=\"#F8FAFC\" stroke=\"#E2E8F0\""),
        "the flat slate cluster fill is gone"
    );
    assert_eq!(Theme::default().border_palette().len(), 12);
}
