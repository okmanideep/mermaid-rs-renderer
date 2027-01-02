# Changelog

## Unreleased

### Vector scene API
- `render_scene` now renders with `theme.node_shadow = false` instead of
  failing with `vector scene does not support masks or filters`. The default
  theme paints its node drop shadow with an SVG `<filter>` primitive that the
  scene display list has no blur primitive for, so every default-themed
  flowchart failed to convert. Other filters and masks still return errors.
  The `scene` doctest, `scene` unit tests and `tests/scene_suite.rs` pass again
  under `--all-features`.

## v0.5.0 (2026-12-30)

### Automatic colour assignment (mermaid-js palettes)
- Adopted mermaid-js's palette slots: `Theme` now carries the 12-slot
  `border_color_array` (`borderColorArray`), `bkg_color_array` (`bkgColorArray`),
  `c_scale`/`c_scale_inv`/`c_scale_label` (`cScale`, `cScaleInv`, `cScaleLabel`),
  `series_color_array`, `plot_color_array`, the per-slot `pie_stroke_colors`
  (`pieStroke<n>`) and an 8-slot git palette, with mermaid-js's values for the
  `default`/`modern` (Tailwind-400/50/300, indigo git palette), `base` and `dark`
  themes. A theme that sets only its base colours derives the rest with
  mermaid-js's `hueSources`/`darkenedScale`/`gitSources`/`BASE_SERIES` rules
  (`Theme::from_base_colors`, `Theme::derive_palettes`).
- Colour maths for the derivations and for contrast-aware ink: `parse_color`,
  `luminance`, `contrast_ratio`, `mix_colors`, `tint_of`, `shift_hsl`,
  `invert_color`, `best_mono_ink`, and `Theme::ink_for(fill)` (the theme's label
  ink while it reaches WCAG AA, else black or white).
- Flowchart subgraphs take a palette slot in a pre-order walk of the nesting
  forest (`paletteOrder`), fill `bkgColorArray[slot]`, stroke
  `borderColorArray[slot]`, ink their title by contrast and emit
  `data-color-id="color-N"`. Authored `style`/`classDef` still wins.
- Pie slices read the series palette with the indigo family's per-slot outlines
  and 50% page blend; treemap sections read `cScale` with `cScalePeer` outlines
  and leaves a tint of their section's slot with contrast ink; mindmap sections
  read `cScale` (the old fixed hsl section list is gone, `mindmap.sectionColors`
  still overrides); gantt section bands and task bars read `cScale` slots;
  gitgraph branches and journey sections read the git palette; xychart series
  read `plotColorArray`.
- `themeVariables` in a config file or `%%{init}%%` directive can override whole
  palettes (`borderColorArray`, `bkgColorArray`, `cScale`, …) or single slots
  (`cScale3`, `cScaleLabel3`), and continue to win over derived values.

### Compound layout fixes
- Packed sibling subgraphs stay apart: the sibling separation pass measured the
  gap from a box's already-shifted start and then stored that delta as the
  total shift, so with three or more siblings in one band the shift banked for
  an earlier sibling was lost and the boxes still overlapped (six or more
  unconnected top-level subgraphs visibly overlapped at render time). It now
  computes the absolute shift each box needs and keeps the running maximum.

## v0.4.0 (2026-12-26)

### New Default Flowchart Aesthetic
- Flowcharts now default to a soft, modern theme: JetBrains Mono at weight
  500, with `.SF NS Mono` and `ui-monospace` fallbacks so a real Medium face is
  available on macOS when JetBrains Mono is not installed. Crisp white nodes
  with 1.5px slate
  borders, layered `resvg`-compatible drop shadows on nodes and edge-label
  pills, thicker rounded connectors, rounded straight-backed arrowheads,
  floating edge-label pills, and softly tinted dashed subgraphs.
- Shadow filters now use a large `300%` filter region and three blur layers
  (contact, penumbra, ambient), avoiding the straight, hard shadow cutoffs
  produced by the default filter bounds.
- `Theme::default()` now returns this aesthetic, and the `default` preset name
  (`--theme default`) resolves to it; `Config::default()` and
  `RenderOptions::default()` use it. Mermaid's classic palette is reachable as
  `--theme base` / `--theme mermaid` (`Theme::mermaid_default()`), and
  `Theme::modern()` and the other classic presets keep their previous geometry
  and colors. `RenderOptions` no longer carries a named constructor for this
  theme; `RenderOptions::default()` is the single entry point.
- New extensible `Theme` knobs (`node_corner_radius`, `node_stroke_width`,
  `node_shadow*`, `edge_stroke_width`, `edge_corner_radius`,
  `edge_label_corner_radius`, `edge_label_stroke_color`, `subgraph_*`) and
  `LayoutConfig::edge_label_padding_*`, all `serde(default)` for partial configs.
- Increased default `node_spacing` (60), `rank_spacing` (72), and node text
  padding (36x20) for generous breathing room.
- Monospace font stacks are now measured with monospace advances in the text
  fallback, preventing label clipping when JetBrains Mono is not installed.
- Added a configurable `Theme::font_weight` (500 for the default theme, 400 for
  classic
  presets), plus 2.5px default flow/sequence connector widths and rounded line
  caps/arrowhead corners.
- `classDef` / `style` / `linkStyle` directives and explicit `RenderOptions`,
  CLI, and JSON overrides continue to take precedence over the new defaults.
- Font-stack family names that are not plain CSS identifiers (such as the
  macOS fallback `.SF NS Mono`) are now single-quoted in emitted
  `font-family` attributes. Previously the leading dot invalidated the whole
  declaration, so exported SVGs silently fell back to a serif font and ignored
  `font-weight="500"`.

### Compound Layout Fixes
- Free nodes no longer land inside a subgraph's rank span: ranking is
  topology-only, so a consumer of a cluster could be assigned a rank the
  cluster occupies. Those nodes are now moved below the span up front, instead
  of being geometrically evicted afterwards (which inverted rank order and
  turned downstream edges into upward arrows).
- Evicting a node from a subgraph box now shifts the whole rank band on that
  side rather than the node alone, so same-rank neighbours keep their place and
  layers stay monotonic.
- Top-level subgraph gaps are inserted between rank bands instead of between
  cluster members, so separating cluster boxes can no longer slide a box past
  free nodes that share its ranks.
- Reduced default node text padding from 36x20 to 16x12, and refreshed the
  aspect-chain layout golden to match.

### Edge Labels Are Painted Over, Not Routed Around
- Flowchart edges no longer detour around edge-label pills. Labels render as
  opaque pills drawn over the connectors, so an edge can run straight through
  its own label; the previous behaviour turned straight runs into S-bends and
  U-turns, and a fan-out with one label per branch (for example eight
  identical `federation` labels) degenerated into a weave between pills.
- Flowchart labels no longer reserve routing corridors that every other edge
  has to dodge, and the own-label detour pass is gone. Class, ER, state and
  requirement diagrams keep the reservations.
- Flowchart labels are no longer pushed off their own path after placement
  (`move_flowchart_labels_off_own_edges` and the own-path nudge are gone), so
  they stay at the position the placement search chose and stop landing on top
  of nodes.
- A last flowchart pass slides a centre label along its own connector when it
  still lands on a node box or another label. A pill drawn under a node is
  unreadable; a pill parked on its own line only hides the line it covers.
- The flowchart invariant "route overlaps its own center label box" is dropped
  for the same reason: a covered segment behind an opaque pill is intended.
- Tests: add a fan-out regression that fails when repeated labels deflect their
  routes (backtracking or a >1.5x path/span ratio).

### Mermaid-Compatible Connector Styles
- `flowchart.curve` is now honoured. Routed connectors were always painted as a
  rounded polyline; `curve: basis` (and the spline variants that approximate it:
  `natural`, `cardinal`, `monotoneX/Y`, `bumpX/Y`) now paints the same routed
  points as a cubic B-spline, `linear`/`step` skip the corner rounding, and
  `rounded` keeps the renderer's own look and stays the default. Set it through
  `%%{init: {"flowchart": {"curve": "basis"}}}%%`, a config file, or
  `LayoutConfig::flowchart.curve`. Routing is untouched, so arrowhead tangents
  and label anchors do not move between curve styles.
- New opt-in `flowchart.bundleFanouts` rewrites a hub's outgoing fan-out as
  dagre/Mermaid does: one lane per branch spread across the source side, a
  straight drop in each lane, and a single turn band just above the target rank,
  instead of N independent diagonals that criss-cross the cluster. Off by
  default because the layout objective scores per-edge length and bends, and a
  bundle spends both to make the hub readable; enable it when the hub is the
  point of the diagram.

### Fonts
- Added repeatable `--font-file` CLI options for direct font-byte registration and deterministic text measurement without host font installation.
- Supplied faces take precedence over same-named system faces, and byte-specific cache keys prevent stale metrics when a font file changes.
- Invalid font files now fail with the path in the error, and unresolved font stacks warn that text metrics are approximate.

## v0.3.0 (2026-07-02)

### Render Size Metadata API
- Added `measure_svg_dimensions` / `render_svg_with_dimensions` and a `--size` CLI flag so embedders can get exact output dimensions before rasterizing.
- CLI defaults to the diagram's natural dimensions (#83).

### Subgraph Containment Overhaul
- Sibling subgraph membership now matches mermaid-js (`flowDb.makeUniq`): a node belongs to the first subgraph that claims it, so referencing it in a later subgraph no longer forces boxes to overlap.
- New routing pass detours edges around subgraph boxes that contain neither endpoint.
- New placement pass evicts non-member nodes that visually land inside subgraph boxes.
- Hard gate is now 215 GREEN / 0 RED across the corpus (was 9 RED fixtures with 25 intruding edges).

### Layout and Routing Fixes
- Port-driven grid placement and port-aware routing for architecture-beta (#112, #59).
- Capped crossing-avoidance detours in flowchart route selection (#79).
- Hardened routing against empty candidate lists (#37).
- Fixed flowchart edge zig-zag and orbit artifacts; kept back-edge outer lanes through port refinement.
- Routed C4 connectors around intervening shapes.
- Separated state pseudostate markers from overlapping states.
- Fixed 'unexpected token end' for sequence frames and block-beta named groups (#102).
- Fixed gantt task ids ending in a duration letter being misparsed.

### Themes and Styling
- Added dark/forest/neutral theme presets and `--theme` CLI flag (#73).
- Fixed pie slice colors, legend overlap (#69), and CJK title clipping (#112).
- Added `mindmap.edgeColor` config (#49).

### Quality Gates and Detection
- Hard gate gained semantic containment predicates (foreign-node containment, member escape), label-overflow, and canvas-overflow detectors.
- Layout dumps now expose edge label anchors/extents for external metric tooling.
- Added determinism, invariant, semantic, and output-shape suites plus baseline ratcheting.

### Packaging
- Release builds use fat LTO (#13); arm64 release artifacts (#71); Nix flake (#99).

## v0.2.2 (2026-04-23)

### Visual and Layout Fixes
- Fixed sequence diagram `alt` frame geometry and prevented wide section labels from panicking layout.
- Fixed compact flowchart label decorations.
- Made dotted edges visually distinct from solid edges.
- Fixed class diagram stereotypes being rendered as members.
- Fixed class diagram arrowheads being hidden under node boxes.
- Fixed state diagram description lines so titles are preserved and descriptions accumulate.
- Fixed empty-subgraph layout panic by keeping graph-level and local subgraph indexes mapped correctly.

### Rendering and Theme Fixes
- Fixed invalid non-ASCII hex color values causing panics.
- Preserved quoted font-family normalization for SVG text output.

### Gantt
- Added compact Gantt display mode via YAML frontmatter (`displayMode: compact`).

### Dependencies and Release
- Updated `anyhow`, `clap`, `criterion`, `regex`, and release action dependencies.
- Added release workflow automation for Homebrew and AUR package updates.

## v0.2.0 (2026-02-07)

### Layout Engine Overhaul
- Rewrote flowchart layout with improved routing, subgraph compaction, and tighter node spacing
- Auto-place edge labels with collision-aware search grid
- Added edge label relaxation for Flowchart, State, ER, and Requirement diagrams
- Node overlap resolver now runs for all diagram types when overlaps are detected
- Finer-grained label placement search for closer label-to-edge proximity

### Visual Quality Improvements
- Redesigned ER diagram tables with cleaner styling
- Redesigned pie charts with improved label readability
- Redesigned journey diagram layout
- Improved state diagram composite labels and marker sizing
- Improved gantt chart rendering: section bands, color coding, in-bar labels
- Improved mindmap, class, and flowchart rendering polish
- Compact subgraph sizing across diagram types

### Parser Fixes
- Parse `-- "text" -->` quoted edge label syntax (fixes #27)

### Performance
- Added font cache for text metrics — avoids redundant font lookups
- Added `--fastText` option for approximate text width metrics

### Benchmarking & Quality
- Layout quality scoring vs mermaid-cli
- 16 new stress fixtures for benchmarks
- Expanded comparison examples across all diagram types
- Sankey link path detection in quality checks

## v0.1.3 (2026-02-02)

Initial public release with 13 diagram types and 100-1400x performance vs mermaid-cli.
