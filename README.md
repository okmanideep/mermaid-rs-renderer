<div align="center">

# mmdr

**100–1400x faster Mermaid rendering. Pure Rust. Zero browser dependencies.**

[Installation](#installation) | [Quick Start](#quick-start) | [Benchmarks](#performance) | [Examples](#diagram-types)

</div>

> **Note:** This library is under active early development. Visual output quality is improving rapidly but may not yet match mermaid-cli in all cases. Bug reports and PRs are welcome.

## Performance

mmdr renders diagrams **100–1400x faster** than mermaid-cli by eliminating browser overhead.
With the built-in font cache (warm after first run), tiny diagrams reach **500–900×** (and `--fastText` exceeds **1600×**).

<p align="center">
  <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/benchmarks/comparison.svg" alt="Performance comparison" width="600">
</p>

<div align="center">

| Diagram | mmdr | mermaid-cli | Speedup |
|:--------|-----:|------------:|--------:|
| Flowchart | 4.49 ms | 1,971 ms | **439x** |
| Class Diagram | 4.67 ms | 1,907 ms | **408x** |
| State Diagram | 3.97 ms | 1,968 ms | **496x** |
| Sequence Diagram | 2.71 ms | 1,906 ms | **704x** |

<sub>Tested on Intel Core Ultra 7 265V, Linux 6.18.7 | mermaid-cli 11.4.2 via Puppeteer/Chromium</sub>

</div>

<details>
<summary><strong>Font cache (default, warm after first run)</strong></summary>

Once the font cache is populated, tiny/common diagrams reach **500–900×**:

| Diagram (tiny) | mmdr (warm cache) | mermaid-cli | Speedup |
|:--|--:|--:|--:|
| Flowchart | 2.96 ms | 2,259 ms | **764×** |
| Class | 2.55 ms | 2,347 ms | **919×** |
| State | 2.67 ms | 2,111 ms | **789×** |
| Sequence | 3.75 ms | 2,010 ms | **536×** |

<sub>Measured Feb 2, 2026 on the same machine.</sub>
</details>

<details>
<summary><strong>Fast text metrics (optional, fastest)</strong></summary>

Enable `--fastText` to use calibrated fallback widths for ASCII labels (avoids font DB load).
On tiny/common diagrams this reaches **1600–2069×** speedups:

| Diagram (tiny) | mmdr `--fastText` | mermaid-cli | Speedup |
|:--|--:|--:|--:|
| Flowchart | 1.32 ms | 2,116 ms | **1,601×** |
| Class | 1.23 ms | 2,314 ms | **1,880×** |
| State | 1.09 ms | 2,258 ms | **2,069×** |
| Sequence | 1.16 ms | 2,158 ms | **1,868×** |

<sub>Measured Feb 2, 2026 on the same machine.</sub>
</details>

<p align="center">
  <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/benchmarks/breakdown.svg" alt="Pipeline breakdown" width="500">
</p>

<details>
<summary><strong>Library Performance (no CLI overhead)</strong></summary>

When used as a Rust library, mmdr is even faster with no process spawn overhead:

<p align="center">
  <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/benchmarks/library.svg" alt="Library performance" width="500">
</p>

| Diagram | Library Time |
|:--------|-------------:|
| Flowchart | 1.49 ms |
| Class Diagram | 2.51 ms |
| State Diagram | 2.04 ms |
| Sequence Diagram | 0.07 ms |

These are raw render times measured with Criterion, ideal for embedding in applications.

</details>

<details>
<summary><strong>Extended Benchmarks</strong></summary>

Performance on larger diagrams:

| Diagram | Nodes | mmdr | mermaid-cli | Speedup |
|:--------|------:|-----:|------------:|--------:|
| flowchart (small) | 10 | 3.38 ms | 1,910 ms | 565x |
| flowchart (medium) | 50 | 8.71 ms | 2,018 ms | 232x |
| flowchart (large) | 200 | 47.00 ms | 2,276 ms | 48x |

The speedup advantage decreases for very large diagrams as actual layout computation becomes more significant relative to browser startup overhead. The 200-node case above is still **48x faster** in this measurement.

</details>

## Why mmdr?

The official `mermaid-cli` spawns a **headless Chromium browser** for every diagram, adding 2-3 seconds of startup overhead.

| Use Case | mermaid-cli | mmdr |
|:---------|:------------|:-----|
| CI/CD pipeline with 50 diagrams | ~2 minutes | **< 1 second** |
| Real-time editor preview | Unusable lag | **Instant** |
| Batch doc generation | Coffee break | **Blink of an eye** |

mmdr parses Mermaid syntax natively in Rust and renders directly to SVG. No browser. No Node.js. No Puppeteer.

## Installation

```bash
# crates.io (recommended)
cargo install mermaid-rs-renderer

# From source
cargo install --path .

# Scoop (Windows)
scoop bucket add mmdr https://github.com/1jehuang/scoop-mmdr && scoop install mmdr

# Nix (flake)
nix run github:1jehuang/mermaid-rs-renderer -- --help
nix profile install github:1jehuang/mermaid-rs-renderer
```

### Cross-compiling macOS binaries

Release binaries for Intel and Apple Silicon macOS can be built on Linux or
macOS with [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) and
Zig:

```bash
cargo install cargo-zigbuild --locked
rustup target add x86_64-apple-darwin aarch64-apple-darwin
./scripts/build-darwin.sh
# or
make build-darwin
```

The script builds both targets by default, places binaries in
`target/<target>/release/mmdr`, and writes release archives to
`dist/mmdr-<target>.tar.gz`. Pass `--no-package` to skip archives, or pass
specific targets such as `aarch64-apple-darwin`.

To build all Linux and macOS release archives locally, tag the release, and
publish it to GitHub with `gh`, use `./scripts/release.sh` (see
[docs/release.md](https://github.com/1jehuang/mermaid-rs-renderer/blob/master/docs/release.md)).
The release and build scripts work on both Linux and macOS and use
`cargo zigbuild` for every target.

## Quick Start

```bash
# Pipe diagram to stdout
echo 'flowchart LR; A-->B-->C' | mmdr -e svg

# Read from stdin, write to a file (use '-i -' for explicit stdin)
echo 'flowchart LR; A-->B-->C' | mmdr -i - -o out.svg -e svg

# File to file
mmdr -i diagram.mmd -o output.svg -e svg
mmdr -i diagram.mmd -o output.png -e png

# Render all diagrams from a Markdown file
mmdr -i README.md -o ./diagrams/ -e svg
```

By default the output uses the diagram's natural dimensions (the root SVG
`width`/`height` match the `viewBox`, so there is no letterbox padding).
Pass `--width`/`--height` to force explicit output dimensions.

## Validation

Validate Mermaid source without emitting SVG/PNG. `--check` accepts raw Mermaid
(files or stdin; Markdown fences are not extracted), runs parse + layout/render
validation, and reports structured diagnostics with 1-based line/column
positions. Exit status is `0` when valid and non-zero when errors are found.

```bash
# Human-readable diagnostics
mmdr --check -i diagram.mmd

# Machine-readable JSON: {"valid": ..., "diagnostics": [...]}
mmdr --check --json -i diagram.mmd

# Promote silently-dropped-construct warnings to errors
mmdr --check --strict -i diagram.mmd
```

Warnings flag ignored `%%{...}%%` directives, unsupported `%%{init: ...}%%`
options, overridden `init` directives, undefined `classDef` references
(`:::missingClass` / `class A missingClass`), and unrecognized sequence
statements. Diagnostics use the severity `error` or `warning` and codes such
as `unexpected-token`, `invalid-directive`, `undefined-class`, and
`ignored-init-option`.

## Diagram Types

mmdr supports **23 Mermaid diagram types**:

| Category | Diagrams |
|:---------|:---------|
| **Core** | Flowchart, Sequence, Class, State |
| **Data** | ER Diagram, Pie Chart, XY Chart, Quadrant Chart, Sankey |
| **Planning** | Gantt, Timeline, Journey, Kanban |
| **Architecture** | C4, Block, Architecture, Requirement |
| **Other** | Mindmap, Git Graph, ZenUML, Packet, Radar, Treemap |

<table>
<tr>
<td align="center" width="50%">
<strong>Flowchart</strong><br>
<img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/flowchart_mmdr.svg" alt="Flowchart" width="100%">
</td>
<td align="center" width="50%">
<strong>Class Diagram</strong><br>
<img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/class_mmdr.svg" alt="Class Diagram" width="100%">
</td>
</tr>
<tr>
<td align="center" width="50%">
<strong>State Diagram</strong><br>
<img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/state_mmdr.svg" alt="State Diagram" width="100%">
</td>
<td align="center" width="50%">
<strong>Sequence Diagram</strong><br>
<img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/sequence_mmdr.svg" alt="Sequence Diagram" width="100%">
</td>
</tr>
</table>

<details>
<summary><strong>Compare with mermaid-cli output</strong></summary>

| Type | mmdr | mermaid-cli |
|:-----|:----:|:-----------:|
| Flowchart | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/flowchart_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/flowchart_official.svg" width="350"> |
| Class | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/class_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/class_official.svg" width="350"> |
| State | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/state_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/state_official.svg" width="350"> |
| Sequence | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/sequence_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/sequence_official.svg" width="350"> |
| ER Diagram | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/er_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/er_official.svg" width="350"> |
| Pie Chart | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/pie_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/pie_official.svg" width="350"> |
| Gantt | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/gantt_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/gantt_official.svg" width="350"> |
| Mindmap | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/mindmap_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/mindmap_official.svg" width="350"> |
| Timeline | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/timeline_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/timeline_official.svg" width="350"> |
| Journey | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/journey_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/journey_official.svg" width="350"> |
| Git Graph | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/gitgraph_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/gitgraph_official.svg" width="350"> |
| XY Chart | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/xychart_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/xychart_official.svg" width="350"> |
| Quadrant | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/quadrant_mmdr.svg" width="350"> | <img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/comparisons/quadrant_official.svg" width="350"> |

</details>

## More Diagrams

<details>
<summary><strong>Node Shapes</strong></summary>

| Shape | Syntax |
|:------|:-------|
| Rectangle | `[text]` |
| Round | `(text)` |
| Stadium | `([text])` |
| Diamond | `{text}` |
| Hexagon | `{{text}}` |
| Cylinder | `[(text)]` |
| Circle | `((text))` |
| Double Circle | `(((text)))` |
| Subroutine | `[[text]]` |
| Parallelogram | `[/text/]` |
| Trapezoid | `[/text\]` |
| Asymmetric | `>text]` |

</details>

<details>
<summary><strong>Edge Styles</strong></summary>

| Type | Syntax | Description |
|:-----|:-------|:------------|
| Arrow | `-->` | Standard arrow |
| Open | `---` | No arrowhead |
| Dotted | `-.->` | Dashed line with arrow |
| Thick | `==>` | Bold arrow |
| Circle end | `--o` | Circle decoration |
| Cross end | `--x` | X decoration |
| Diamond end | `<-->` | Bidirectional |
| With label | `--\|text\|-->` | Labeled edge |

</details>

<details>
<summary><strong>Subgraphs</strong></summary>

```
flowchart TB
    subgraph Frontend
        A[React App] --> B[API Client]
    end
    subgraph Backend
        C[Express Server] --> D[(PostgreSQL)]
    end
    B --> C
```

Subgraphs support:
- Custom labels
- Direction override (`direction LR`)
- Nesting
- Styling

</details>

<details>
<summary><strong>Styling Directives</strong></summary>

```
flowchart LR
    A[Start] --> B[End]

    classDef highlight fill:#f9f,stroke:#333
    class A highlight

    style B fill:#bbf,stroke:#333
    linkStyle 0 stroke:red,stroke-width:2px
```

Supported:
- `classDef` - Define CSS classes
- `class` - Apply classes to nodes
- `:::class` - Inline class syntax
- `style` - Direct node styling
- `linkStyle` - Edge styling
- `%%{init}%%` - Theme configuration

</details>

## Features

**Diagram types:** `flowchart` / `graph` | `sequenceDiagram` | `classDiagram` | `stateDiagram-v2` | `erDiagram` | `pie` | `gantt` | `journey` | `timeline` | `mindmap` | `gitGraph` | `xychart-beta` | `quadrantChart` | `sankey-beta` | `kanban` | `C4Context` | `block-beta` | `architecture-beta` | `requirementDiagram` | `zenuml` | `packet-beta` | `radar-beta` | `treemap`

**Node shapes:** rectangle, round-rect, stadium, circle, double-circle, diamond, hexagon, cylinder, subroutine, trapezoid, parallelogram, asymmetric

**Edges:** solid, dotted, thick | Decorations: arrow, circle, cross, diamond | Labels

**Styling:** `classDef`, `class`, `:::class`, `style`, `linkStyle`, `%%{init}%%`

**Layout:** subgraphs with direction, nested subgraphs, automatic spacing

## Configuration

```bash
mmdr -i diagram.mmd -o out.svg -c config.json
mmdr -i diagram.mmd -o out.svg --nodeSpacing 60 --rankSpacing 120
mmdr -i diagram.mmd -o out.svg --preferredAspectRatio 16:9
mmdr -i diagram.mmd -o out.svg --theme dark
```

Flowcharts default to a soft, modern aesthetic: JetBrains Mono at weight
500 (falling back to `.SF NS Mono`, which ships a real Medium weight on macOS,
then other monospace faces), crisp white nodes with 1.5px slate
borders, soft drop shadows, thick rounded connectors with rounded
straight-backed arrowheads, floating edge-label pills, and softly tinted
subgraphs. This is the `default` theme (`--theme default`, or `Theme::default()`).
Use `--theme modern` (or `Theme::modern()`) for the
previous look, and `--theme base` for Mermaid's classic palette. Every
`Theme` / `LayoutConfig` field remains overridable through the library, CLI
flags, JSON config, and Mermaid `style` / `classDef` / `linkStyle` directives.

`preferredAspectRatio` is layout-aware for graph diagrams: the renderer first rebalances geometry toward the target ratio, then fits final SVG dimensions to that ratio.

<details>
<summary><strong>config.json example</strong></summary>

```json
{
  "themeVariables": {
    "primaryColor": "#F8FAFF",
    "primaryTextColor": "#1C2430",
    "primaryBorderColor": "#C7D2E5",
    "lineColor": "#7A8AA6",
    "secondaryColor": "#F0F4FF",
    "tertiaryColor": "#E8EEFF",
    "edgeLabelBackground": "#FFFFFF",
    "clusterBkg": "#F8FAFF",
    "clusterBorder": "#C7D2E5",
    "background": "#FFFFFF",
    "fontFamily": "JetBrains Mono, .SF NS Mono, ui-monospace, monospace",
    "fontSize": 14
  },
  "preferredAspectRatio": "16:9",
  "flowchart": {
    "nodeSpacing": 60,
    "rankSpacing": 72
  }
}
```

</details>

### Pinning text measurement with `--font-file`

Use a font file directly instead of installing it in a host font directory. The option is repeatable, so additional faces can be supplied for fallback stacks:

```bash
mmdr -i diagram.mmd -o out.svg \
  --configFile config.json \
  --font-file ./fonts/Inter-Regular.ttf \
  --font-file ./fonts/Fallback-Regular.ttf
```

For deterministic geometry, instantiate a **static face at the weight used by the diagram** and make its name-table family exactly match the first family in `themeVariables.fontFamily`. For example, pair an `Inter` regular face with:

```json
{"themeVariables": {"fontFamily": "Inter, monospace"}}
```

Keep a fallback such as `monospace` so browsers can substitute for missing glyphs. `--font-file` supplies the bytes used to measure labels during layout; it does not embed the font in the SVG. The SVG still contains `<text>`/`<tspan>` elements with the configured font stack, so readers see the supplied family only when the viewing page also provides that font (for example with `@font-face`). A missing, unreadable, or invalid font file is an error. If no configured family can be resolved, mmdr warns on stderr and uses approximate metrics.

## How It Works

<img src="https://raw.githubusercontent.com/1jehuang/mermaid-rs-renderer/master/docs/diagrams/architecture.svg" alt="Architecture comparison" width="100%">

**mmdr** implements the entire Mermaid pipeline natively:

```
.mmd → parser.rs → ir.rs → layout.rs → render.rs → SVG → resvg → PNG
```

**mermaid-cli** requires browser infrastructure:

```
.mmd → mermaid-js → layout → Browser DOM → Puppeteer → Chromium → Screenshot → PNG
```

| | mmdr | mermaid-cli |
|:--|:-----|:------------|
| Runtime | Native binary | Node.js + Chromium |
| Cold start | ~3 ms | ~2,000 ms |
| Memory | ~15 MB | ~300+ MB |
| Dependencies | None | Node.js, npm, Chromium |

## Library Usage

Use mmdr as a Rust library in your project:

```toml
[dependencies]
mermaid-rs-renderer = "0.4.0"
```

<details>
<summary><strong>Minimal dependencies (for embedding)</strong></summary>

For tools like Zola that only need SVG rendering, disable default features to avoid CLI and PNG dependencies:

```toml
[dependencies]
mermaid-rs-renderer = { version = "0.4.0", default-features = false }
```

| Feature | Default | Description |
|:--------|:-------:|:------------|
| `cli` | Yes | CLI binary and clap dependency |
| `png` | Yes | PNG output via resvg/usvg |

With current locked dependencies, this reduces the dependency graph from about 123 crates to about 71 crates.

</details>

For unreleased commits only:

```toml
[dependencies]
mermaid-rs-renderer = { git = "https://github.com/1jehuang/mermaid-rs-renderer", rev = "<commit-sha>" }
```

```rust
use mermaid_rs_renderer::{render, render_with_options, RenderOptions};

// Simple one-liner
let svg = render("flowchart LR; A-->B-->C").unwrap();

// With custom options
let opts = RenderOptions::modern()
    .with_node_spacing(60.0)
    .with_rank_spacing(80.0);
let svg = render_with_options("flowchart TD; X-->Y", opts).unwrap();

// Validate without rendering (structured diagnostics + optional strict warnings)
use mermaid_rs_renderer::{CheckOptions, check_mermaid};
let report = check_mermaid("flowchart LR\n  A:::missing --> B", CheckOptions::strict());
assert!(!report.is_valid());
println!("{} warning(s)", report.warning_count());
```

<details>
<summary><strong>Full pipeline control</strong></summary>

```rust
use mermaid_rs_renderer::{
    parse_mermaid, compute_layout, render_svg,
    Theme, LayoutConfig,
};

let diagram = "flowchart LR; A-->B-->C";

// Stage 1: Parse
let parsed = parse_mermaid(diagram).unwrap();
println!("Parsed {} nodes", parsed.graph.nodes.len());

// Stage 2: Layout
let theme = Theme::default(); // monospace default theme
let config = LayoutConfig::default();
let layout = compute_layout(&parsed.graph, &theme, &config);

// Stage 3: Render
let svg = render_svg(&layout, &theme, &config);
```

</details>

<details>
<summary><strong>With timing information</strong></summary>

```rust
use mermaid_rs_renderer::{render_with_timing, RenderOptions};

let result = render_with_timing(
    "flowchart LR; A-->B",
    RenderOptions::default()
).unwrap();

println!("Rendered in {:.2}ms", result.total_ms());
println!("  Parse:  {}us", result.parse_us);
println!("  Layout: {}us", result.layout_us);
println!("  Render: {}us", result.render_us);
```

</details>

## Development

```bash
cargo test
cargo run -- -i docs/diagrams/architecture.mmd -o target/out.svg -e svg
```

**Benchmarks:**
```bash
cargo bench --features benchmark --bench renderer  # Microbenchmarks
cargo build --locked --release && python3 scripts/bench_compare.py  # full suite vs mermaid-cli
python3 scripts/bench_render.py --help  # focused end-to-end PNG benchmark options
```

For a faster optimized development build, use `cargo build --profile release-fast`.
The regular release profile keeps fat LTO for published binaries.

Release process: see [docs/release.md](https://github.com/1jehuang/mermaid-rs-renderer/blob/master/docs/release.md).

## License

MIT


### Native vector Scene API

Enable the optional `scene` feature to draw diagrams with a desktop/GPU/vector
renderer without a bitmap or SVG widget:

```toml
mermaid-rs-renderer = { version = "0.4.0", default-features = false, features = ["scene"] }
```

```rust
use mermaid_rs_renderer::{render_scene, RenderOptions, SceneCommand};

let scene = render_scene("flowchart TD; A[Start] --> B[Done]", RenderOptions::default())?;
// Allocate the complete scene.width × scene.height canvas, then fit/scale it
// uniformly into the host UI. Replay scene.commands in order.
for command in &scene.commands {
    if let SceneCommand::FillPath { path, paint, fill_rule } = command {
        // Submit path to your native vector painter with paint and fill_rule.
    }
}
```

**Implementation today:** this is an SVG-normalized vector scene, not a direct
layout backend. It reuses mmdr's existing strict parser, init directives, layout
and SVG geometry, then normalizes the SVG with `usvg`. It never rasterizes and
has no dependency on `resvg` unless the separate `png` feature is enabled.

- `Scene { width, height, commands }` uses canvas-local logical pixels. ViewBox,
  nested transforms and text placement are already applied. Clip to the canvas.
- `FillPath` contains `MoveTo`, `LineTo`, `QuadTo`, `CubicTo`, and `Close` commands.
  Text is shaped into glyph outlines using cached installed system fonts. No
  text shaping or font lookup is required by the scene consumer, but outlines
  do not retain selectable/accessibility text. Install suitable fonts for the
  languages used. Output can vary with installed fonts.
- Strokes are expanded into filled paths before transformation, preserving
  width, caps, joins and dashes, including nonuniform transforms.
- Paints are unpremultiplied sRGB `Color { r, g, b, a }` (RGB bytes, float alpha)
  or padded linear gradients with explicit canvas-local endpoints and stops.
  `FillRule` preserves nonzero/even-odd filling.
- Replay balanced `PushClip`/`PopClip` and `PushLayer`/`PopLayer` commands.
  Layers require **group** opacity and `Normal`/`Multiply` blending, not
  per-primitive alpha multiplication. XY charts use plot clips, Sankey links
  use linear gradients and multiply blending, and pie slices use group opacity.
  A painter lacking these operations must report or explicitly document any
  approximation rather than silently discard them.
- All 23 current diagram kinds are covered by scene regression fixtures. C4
  person icons now use a shared vector silhouette instead of an embedded PNG,
  so both SVG and Scene output remain vector at every scale.
- Embedded images/bitmap glyphs, radial gradients, patterns, masks, filters,
  other blend modes and complex clip unions return errors rather than trigger
  raster fallback. No implicit opaque background is added beyond the existing
  SVG emitter's theme background.
- The default theme's node drop shadow is an SVG `<filter>` primitive the vector
  display list cannot express, so `render_scene` renders with
  `theme.node_shadow = false` (flat nodes) instead of failing every
  default-themed flowchart. Render the SVG with `node_shadow = false` too when
  SVG and scene output must match exactly.

`render_scene(input, RenderOptions)` returns `anyhow::Result<Scene>` and preserves
strict `ParseError` diagnostics through `anyhow` downcasting. The scene types are
available both at the crate root and in `mermaid_rs_renderer::scene`.
