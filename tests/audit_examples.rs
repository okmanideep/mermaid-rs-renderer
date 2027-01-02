use std::fs;
use std::path::PathBuf;

use mermaid_rs_renderer::layout::validate_layout_invariants;
use mermaid_rs_renderer::{
    DiagramKind, LayoutConfig, Theme, compute_layout, parse_mermaid, render_svg,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn visible_text(svg: &str) -> String {
    let mut raw = String::new();
    let mut in_tag = false;
    for ch in svg.chars() {
        if ch == '<' {
            in_tag = true;
            raw.push(' ');
        } else if ch == '>' {
            in_tag = false;
            raw.push(' ');
        } else if !in_tag {
            raw.push(ch);
        }
    }
    let decoded = raw
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn audit_examples_parse_to_expected_kind_and_render_deterministically() {
    let root = repo_root();
    let manifest_text = fs::read_to_string(root.join("audit/manifest.json")).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&manifest_text).unwrap();
    let entries = manifest.as_object().unwrap();
    assert_eq!(entries.len(), 42, "manifest example count");

    let theme = Theme::modern();
    let config = LayoutConfig::default();

    for (name, spec) in entries {
        let mmd_path = root.join("audit/examples").join(format!("{name}.mmd"));
        let input = fs::read_to_string(&mmd_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", mmd_path.display()));
        let parsed =
            parse_mermaid(&input).unwrap_or_else(|e| panic!("failed to parse {name}: {e}"));
        let expected_kind = spec["kind"].as_str().unwrap();
        let actual_kind = format!("{:?}", parsed.graph.kind);
        assert_eq!(
            actual_kind, expected_kind,
            "diagram kind mismatch for {name}"
        );

        let layout = compute_layout(&parsed.graph, &theme, &config);
        assert!(
            layout.width.is_finite() && layout.width > 0.0,
            "{name} width"
        );
        assert!(
            layout.height.is_finite() && layout.height > 0.0,
            "{name} height"
        );
        assert!(
            layout.width / layout.height < 40.0,
            "{name} has extreme aspect {}x{}",
            layout.width,
            layout.height
        );

        let svg1 = render_svg(&layout, &theme, &config);
        let svg2 = render_svg(&layout, &theme, &config);
        assert_eq!(svg1, svg2, "{name} must render deterministically");
        assert!(svg1.starts_with("<svg"), "{name} must emit SVG");
        assert!(svg1.contains("</svg>"), "{name} must close SVG");
    }
}

#[test]
fn new_and_previously_unsupported_diagram_headers_are_recognized() {
    for (input, kind) in [
        (
            "treeView-beta\n  root/\n    child.ts",
            DiagramKind::TreeView,
        ),
        ("treeView\n  root/\n    child.ts", DiagramKind::TreeView),
        ("venn-beta\n  set A[\"A\"]: 2", DiagramKind::Venn),
        ("venn\n  set A[\"A\"]: 2", DiagramKind::Venn),
    ] {
        let parsed = parse_mermaid(input).unwrap_or_else(|e| panic!("{input:?}: {e}"));
        assert_eq!(parsed.graph.kind, kind);
    }
    for input in [
        "unknown-beta\nA --> B",
        "treeviewish\nA --> B",
        "venn-like\nA --> B",
    ] {
        assert!(
            parse_mermaid(input).is_err(),
            "unexpectedly accepted: {input:?}"
        );
    }
}

#[test]
fn advanced_parser_syntax_examples_keep_expected_content() {
    let root = repo_root();
    let cases: &[(&str, &[&str])] = &[
        (
            "flowchart/05_advanced_syntax.mmd",
            &[
                "Advanced flowchart syntax",
                "One line and a second line",
                "Deploy",
                "Release gate",
            ],
        ),
        (
            "mindmap/04_icons_and_decorators.mmd",
            &["On effectiveness", "Cloud", "Bang", "Hexagon", "a string"],
        ),
        (
            "gitgraph/04_directions_cherry_pick.mmd",
            &["picked", "A", "B", "C", "M", "D"],
        ),
        (
            "quadrant/02_dense_labels.mmd",
            &[
                "Idea: unified customer profile",
                "Idea: loyalty point transfer",
            ],
        ),
        (
            "xychart/04_horizontal_labels_autorange.mmd",
            &["2025", "2026", "Target", "goal", "min"],
        ),
        (
            "treemap/04_titles_classes_deep.mmd",
            &["Budget Allocation 2026", "Experiment A", "Support", "1,200"],
        ),
    ];
    for (rel, expected) in cases {
        let input = fs::read_to_string(root.join("audit/examples").join(rel)).unwrap();
        let parsed = parse_mermaid(&input).unwrap();
        let graph = &parsed.graph;
        let theme = Theme::modern();
        let config = LayoutConfig::default();
        let layout = compute_layout(graph, &theme, &config);
        let svg = render_svg(&layout, &theme, &config);
        let text = visible_text(&svg);
        for label in *expected {
            let needle = label.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                text.contains(&needle),
                "{rel}: rendered SVG is missing expected label {label:?}"
            );
        }
    }
}

#[test]
fn sequence_regression_fixtures_satisfy_layout_invariants() {
    let root = repo_root();
    for rel in [
        "benches/fixtures/expanded/sequence_frames_notes.mmd",
        "docs/comparison_sources/sequence_microservice.mmd",
        "tests/fixtures/sequence/nested_alt.mmd",
    ] {
        let input = fs::read_to_string(root.join(rel)).unwrap();
        let parsed = parse_mermaid(&input).unwrap();
        let layout = compute_layout(&parsed.graph, &Theme::modern(), &LayoutConfig::default());
        if let Err(errors) = validate_layout_invariants(&layout) {
            panic!(
                "{rel}: {}",
                errors
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ")
            );
        }
    }
}
