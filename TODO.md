# Mermaid renderer audit TODO

Audit inputs: `audit/examples/` (42 locked examples), `audit/manifest.json`,
`audit/examples.lock.json`, `audit/run_audit.py`, `audit/results.json`, and `audit/AUDIT.md`.
Mermaid.js visual/aesthetic changes from the last 12 months were filtered with `jev-1.16`
(3,967 candidates → 1,705 accepted); the shortlist is in
`audit/mermaid-js-aesthetics-summary.md` (full list in `audit/mermaid-js-aesthetics.csv`).

Re-verified against v0.5.0 (`79177c9`) by rerunning
`python3 audit/run_audit.py --mmdr target/release/mmdr`:

- the example lock holds and the regenerated `audit/results.json` is **byte-identical** to the
  committed one, so the audit results are current (no regeneration was needed);
- all 42 examples still pass every objective gate (kind, labels, bounds, text overlaps,
  occlusion, determinism);
- **audit coverage is stale**, not the results: the suite exercises 11 of the 25 diagram kinds
  the parser supports (`DiagramKind` has no example for `Class`, `State`, `Er`, `Journey`,
  `Timeline`, `Requirement`, `C4`, `Sankey`, `ZenUML`, `Block`, `Packet`, `Kanban`,
  `Architecture`, `Radar`), and none of the examples cover theme presets/palette slots, config
  overrides, `--check` diagnostics, or Mermaid v13 embedded diagrams.
- the objective gates only measure text boxes, so the connector-geometry defects below are
  invisible to `results.json` (they were measured with `--dumpLayout`).
- a second inspection pass re-rendered the audit examples and re-verified all 9
  reviewer-flagged examples (19 concrete visual/layout defects); exact measurements from the
  generated SVGs are recorded inline below.

Priority: **P0** = wrong/unsupported output or lost content; **P1** = serious readability or
parity gap; **P2** = polish, config, and regression hardening.

---

## P0 — Diagram identity, missing syntax, missing diagram types

- [x] **Stop unknown/hyphenated headers silently falling back to `Flowchart`.**
      `treeView`/`treeView-beta` and `venn`/`venn-beta` are detected explicitly; unknown
      hyphenated headers no longer match as bare flowchart edges, and `looks_like_flowchart_edge_syntax`
      rejects lone-hyphen tokens. Regression tests live in `tests/audit_examples.rs`.
- [ ] **Embedded diagrams (`mermaid <id>["Title"] { … }`) are unsupported** — Mermaid v13
      feature (`0ef50dc`, ADR-15, <https://mermaid.js.org/syntax/embedded-diagrams>).
      - **What Mermaid.js supports:** a `flowchart`/`graph` or `stateDiagram(-v2)` node may hold
        a *complete* diagram of any type (`sequenceDiagram`, `erDiagram`, `classDiagram`,
        `mindmap`, `json`, another `flowchart`, …) inside a `mermaid <id>["Optional Title"] { … }`
        block. The block is one node: outer edges attach to `<id>`, `class`/`classDef`/`style`
        apply to the box, it may sit in a `subgraph` or as a state, the optional title renders
        in a header strip, and flowchart/state blocks nest up to **4 levels**. The body is
        dedented automatically, may carry its own frontmatter/config section (diagram section
        only — the theme/fonts come from the host and an inner `theme: dark` is ignored with
        `EMBED_CONFIG_IGNORED`), and a folded block (`id@{ view: collapsed }`) is not parsed.
        Only a line starting `mermaid <id> … {` opens a block: `mermaid`, `mermaid["T"]` and
        `mermaid --> B` stay ordinary nodes.
      - **What this renderer does today (verified on the docs examples):** no block parsing at
        all, and the failure is silent. `flowchart LR / mermaid auth["Auth Handshake"] { … }`
        yields phantom nodes `mermaid` (title dropped), `auth`, `sequenceDiagram`, `Client`,
        `IdP`, `>Client:`, `>IdP:` and `}`, with the inner sequence messages turned into
        flowchart edges; the state-diagram host leaks inner flowchart nodes (`Cart`,
        `Pay --> Receipt` as a state label). `--check` warns only for the flowchart host
        (`unrecognized-statement … is ignored`, exit 0) while still emitting that garbage, and
        is completely silent for the state host.
      - Work: recognise the block opener, parse the body with the normal diagram detector
        (recursively, depth-limited), render it into a framed box with header strip and reuse it
        as a node (edges keep attaching to `<id>`), hoist inner diagnostics, and report an error
        for a block whose body does not start with a diagram type. Keep `mermaid` usable as a
        plain node id.
- [x] **Implement `treeView` / `treeView-beta`** (`packages/diagram-treeview` upstream).
      - Parser: box-drawing preprocessor (`├──`, `└──`, `│`, `┣━━`, `┗━━`, `┃`) and
        indentation trees, quoted/bare names, trailing `/` directory styling, `:::highlight`
        class annotation, `icon(...)`, `## description`, title/accTitle/accDescr, comments.
      - Layout/render: row-per-node with indentation and connector stubs, folder/file icons,
        highlight row, description column, unicode and consecutive-space preservation
        (continuous guide lines still missing — see P1).
      - Upstream refs: `2199ed77b`, `222b347f8`, `fc2f70d70`, `bd4e38a77`.
- [x] **Implement `venn` / `venn-beta`** (`packages/diagram-venn` upstream).
      - Parser: `title`, `set id["label"]: size`, `union A,B["label"]: size`,
        `text A,B t1["label"]`, indented `text ...`, `style` (`fill`, `fill-opacity`,
        `stroke`, `stroke-width`, `color`), comments/directives.
      - Layout: deterministic circle layout for 2–8 sets with finite set areas, union/text
        labels with collision-free placement and opaque label backplates.
      - Render: translucent set circles, set/union/text labels, title, style fills/strokes.
      - Upstream refs: `656548e32`, `5700be6a8`, `88dfb9bc6`, `ceb5f475c`, `8ab4ea679`.
- [ ] **Remaining polish:** the full finite set-area `venn.js` solver (current layout is a
      deterministic geometric approximation; the declared set sizes are honoured — `venn/01`
      radii 98.39 / 110.00 / 80.33 give area ratios 0.80 / 1.00 / 0.53 for 12 / 15 / 8 — but
      positional optimisation is geometric), the `fill-opacity` style keyword (no match in
      `parser.rs` / `layout/venn.rs`; `venn/03` only exercises `fill`/`stroke`/`color`),
      `venn1`–`venn8` theme slot names, and treeView `?` fallback square for unknown icons.
- [ ] **Venn `style` values containing commas are truncated:** `venn/01_sets_unions` writes
      `style A fill:#ff6b6b, stroke:rgb(1, 2, 3), stroke-width:4px` and the SVG comes out
      with the invalid attribute `stroke="rgb(1"` (the entry splitter cuts on the commas
      inside `rgb(…)`). Quote-aware or parenthesis-aware splitting is needed.
- [ ] Venn label backplates touch/overlap: `venn/01` stacks `Shared`/`APIs` and
      `Go`/`Full-stack` backplates against each other even though no text overlaps; in
      `venn/02` `Design` (x 473.8–534.7, y 225.3–251.3) overlaps `Research`
      (x 465.9–535.7, y 250.2–273.5) and `Product design` overlaps `Design`.

## P0 — Parser feature gaps in supported diagrams

### Flowchart
- [x] Support the new **`A@{ shape: rounded, label: "..." }`** node syntax and common shape
      names; label re-declarations preserve both labels instead of dropping content.
- [x] Support **flag shape** `A>label]` and fix hyphenated labels being split as extra edges.
- [x] Support **multiline quoted labels** `A["one\n two"]` and **`accDescr { ... }` blocks**;
      strip/handle frontmatter `title` and render it via the shared diagram title band.
- [x] Subgraph `id [title]` forms, subgraph `direction`, `classDef`/`class`, `click` links
      and edge styles were already parsed; verified by `flowchart/01`–`05`.
- [ ] **`((Circle))` renders as a double ring, same as `(((Double circle)))`** —
      `flowchart/01`: `G((Circle))` draws two concentric circles (r 41.20 filled + 37.20
      outline) exactly like `H(((Double circle)))` (r 70.60 + 66.60); only size differs, so
      the two shapes are indistinguishable. Draw `circle` as one ring and keep the inner ring
      only for `double-circle`.
- [ ] Apply upstream shape-measurement/wrapping fixes for every non-rectangular shape
      (`e69104220`, `f238884fc`, `e4a4c9999`, `0256d4b7e`); see the parallelogram text-overflow
      item in P1.

### Sequence
- [x] **Remove the hard 14-character wrap cap** in `measure_sequence_text`; labels now use
      the configured wrap width and lanes widen for long messages.
- [x] Render **participant `box ... end`** groups with a reserved header band so the box
      label no longer collides with participant boxes.
- [x] Support **`rect <colour>`** as a background tint rather than a frame label, removing
      the overlapping `[rgb(...)]` frame label.
- [x] Support **`-)` / async open arrows** (message and label preserved), plus existing
      activation shortcuts.
- [x] Support **`par_over ... end`** and nested `par`/`alt`/`opt`/`loop`/`critical` frames.
- [x] Implement **`autonumber <start> <step>`** step.
- [ ] Participant `create` / `destroy` lifetimes are parsed into the participant order, but
      the lifeline/box lifetime geometry is not yet visually trimmed; `link` URL/title is
      attached as non-visual metadata (and therefore not counted as canvas text in the audit).
- [x] Note/frame label layout: reduced hard wrapping and kept frame labels readable.
- [ ] Adopt remaining upstream sequence geometry tweaks (`b16180bac`, `b463a1e80`,
      `c9b2c03ec`, `cca641a0a`, `720203e64`).

### Gantt
- [x] **Skip/parse gantt metadata**: `accTitle`, `accDescr { ... }`, `click`, `includes`,
      `topAxis`, `inclusiveEndDates`, `weekday`/`weekend` no longer become tasks.
- [x] **Fix date-range calculation**: `after` chains resolve implicit IDs derived from the
      task label, fallback cursor no longer adds absolute epochs, and all tasks clamp into
      the computed 2026 axis.
- [x] **Long task labels**: full labels are rendered in the label column (no first-word
      truncation), compact lanes reserve label width, and rows grow to prevent overlap.
- [x] Section band / task colours now read the shared `cScale` palette instead of hard-coded
      hues (`gantt_section_palette`).
- [ ] First section band/milestone contrast polish (`f74d985f0`, `1dff9e52e`, `86d29f001`)
      and compact vertical marker sizing (`8e2938681`).

### GitGraph
- [x] **Parse `order:N` as branch metadata**, not part of the branch name; ghost lanes gone.
- [x] Implement **`cherry-pick id:"..." [parent:"..."] [tag:"..."]`** with cherry-pick marker
      and tag rendering.
- [x] Long branch/commit/tag labels render without overlap on the audit examples.
- [x] Parse direction on header (`gitGraph TB:`, `BT`) and render merge/highlight/reverse/
      cherry-pick symbols; upstream `9bd3a452a`, `981a62e4e`, `b5c136bc7`.

### Mindmap
- [x] Parse and apply **`classDef` / `:::class` / `::icon(...)`** decorators instead of
      creating nodes; classes apply through the shared node-style resolver.
- [x] Support **cloud/bang shapes** `id)Cloud(` / `id))Bang((` and strip quotes from labels.
- [x] Wrap labels at `mindmap.maxNodeWidth` (default 120 px, clamp 120..1200) with
      word-safe wrapping so long words/unicode labels are never split into missing text;
      `::icon` metadata is captured on nodes.
- [ ] Render `::icon(...)` glyphs in mindmap shapes and add markdown-string support
      (`aab01d3cb`, `bee150940`) — `mindmap/03_classes_icons_markdown` still draws plain text.

### QuadrantChart
- [x] **Parse quoted point labels containing `:`** without splitting at the inner colon.
- [x] Strip surrounding quotes from axis labels and point labels.
- [x] Collision-free point label placement inside the canvas (`render_quadrant`) with
      dynamic canvas margins: sparse matrices (e.g. `01_strategy`) stay compact with no
      fixed 160 px blank border, while dense label clouds add extra placement space and a
      full-canvas fallback scan guarantees no overlapping point labels.
- [ ] Wrap axis/quadrant titles at 90% of span (`4cf6d65be`, `dc975e87d`) and isolate
      per-quadrant theme fills (`1621e7992`) — `layout/quadrant.rs` still paints no
      palette-driven quadrant fills.

### Treemap
- [x] **Weighted treemap layout** (section/leaf areas proportional to values, comma-separated
      values like `1,200` parsed) with adaptive padding on deep levels.
- [x] **Squarified layout** matching mermaid-cli d3 treemap aspect ratios, with section
      header band (label left, value right) that reserves space before children so values
      such as `Licensing` / `150` are never covered.
- [x] **Fit labels inside their tiles**: leaf labels word-wrap and shrink down to a
      readable minimum (with word-boundary checks, never mid-word splits) and stay centred
      in their own box, matching how mermaid-cli keeps labels in tiles instead of a
      detached legend. Only tiles too small for any whole word get a numbered badge linked
      to a numbered legend row with a matching colour swatch and parent path.
- [x] Render **title**, `accTitle`/`accDescr`, and `classDef`/`:::class` styles.
- [x] Sections read `cScale` slots and leaf labels take contrast-aware ink (`Theme::ink_for`,
      `layout/treemap.rs`).
- [ ] `fill-opacity`, section fill cycling and `valueFormat` (`a7fcf1b60`, `337e7d370`), and
      exact mermaid-cli truncation with `...` when a tile is too small for any label.

### Pie
- [x] Preserve source slice/colour order (removed value sorting), slice/legend colours read
      the series palette with per-slot outlines, and keep the existing guards for
      zero/positive sums and CJK title fitting.
- [ ] **Tiny slices are dropped from the pie while staying in the legend** —
      `pie/02_many_small_slices`: `compute_pie_layout` filters `percent < pie.min_percent`
      (default `1.0`) out of the wedges but builds the legend from every `graph.pie_slices`.
      The three values `1`, `1`, `0.2` of total `100.2` (0.998%, 0.998%, 0.20%) vanish from
      the circle, leaving a 7.9° white wedge between the last drawn slice (2%) and 12 o'clock,
      while all 11 legend rows remain. Render every slice (Mermaid.js has no min-percent
      drop) or filter the legend the same way.
- [ ] Multi-column legends for tall legends (`5750a4abb`, `8a4d78388`), wrapped multiline
      legend labels (`56af30c1b`), legend position/inner-hole config (`0d40953d6`, `7962375d7`).

### XYChart
- [x] **Legends for named bar/line series** with swatches and wrapping rows; series colours
      come from `plotColorArray`.
- [x] **Support `horizontal` orientation** with category labels on the left and numeric
      axis along the bottom.
- [x] Support **per-point labels** (`line [8 "goal", 8, 7 "min", 7]`) and clamp labels
      inside the plot.
- [x] Clip/truncate series to category count, draw bars from zero, and centre/fit titles.

---

## P1 — Flowchart connector landing geometry

Measured on the regenerated audit layouts (`--dumpLayout`, last routed segment vs. the
target border normal): **9 of 63 arrowheads in the five flowchart examples arrive 90° off
perpendicular.** The arrowhead marker uses `orient="auto"`, so it follows that last segment —
these are visible defects, and `results.json` cannot see them.

- [ ] **Arrowheads must land perpendicular to the node border.** Observed cases and causes:
  - terminal segment running *along* the side it lands on: `flowchart/04` `P4 → V` (horizontal
    run hugging the top border of `Validate`), `flowchart/03` `B → ERR`, `flowchart/03`
    `C → E` (vertical arrival on a left border), `flowchart/02` `API1 → DB` (horizontal arrival
    on the cylinder's top border).
  - one sub-pixel hook at the very end flips the marker: `flowchart/03` `E → ERR` ends with a
    1.1 px vertical segment after a long horizontal run, so the arrowhead points up instead of
    right.
  - bounding-box side rays instead of facet normals: `flowchart/04` `SRC1/SRC3 → Router`
    (diamond) and `flowchart/02` `API1 → DB` land on a 45° facet; `flowchart/01` `L → M`
    arrives horizontally at the bottom-most, *tangent* point of the `((circle))`. In
    `flowchart/04` `REPORT → Router` the port is resolved on the bottom facet, so the last
    segment crosses the diamond interior before ending on the far facet.
  - The router already has `enforce_flowchart_endpoint_ports`, but `bundle_flowchart_fanouts`
    (runs last) rebuilds fan-out branches from the *existing* endpoint without re-checking the
    target port side, and the late `simplify_flowchart_axis_oscillations` /
    `collapse_axis_aligned_flowchart_handoffs` passes can erase the perpendicular stub.
  - Fix shape: `anchor_point_for_node` intersects the outline with a ray along the *bbox-side*
    normal and is never told the arrival direction, so a vertical arrival is projected onto a
    slanted facet; derive the port from the facet normal instead, forbid terminal segments
    collinear with the side they touch, run port enforcement after fan-out bundling, and drop
    sub-2 px terminal jogs before marker orientation is decided.
- [ ] **Vertically aligned thick edge makes a needless S-jog** — `flowchart/01`
      `M ==>|thick| N`: the `M` circle center x=218.21 (bottom y=191.2) and the `N` rect center
      x=217.62 (top y=243.95) differ by 0.6 px, but the route starts on the circle's lower-left
      arc at x=186.21, bends to x=212.73 over y=207.6–227.6 and enters `N` 5 px left of centre.
      Prefer a straight vertical edge when |Δx| is within tolerance and suppress these
      micro-S bends in the routing cleanup passes.
- [ ] Fix cross-subgraph routing through nested clusters (`flowchart/02` passes the objective
      text gates, but routes still clip subgraph borders and stack arrowheads on shared
      borders; `ea99081ae`, `f0e2c581e`, `05e91ead6`).
- [ ] Reduce label pileups and long-canvas distortion in cycles/back edges:
      `flowchart/03_edges_labels_cycles` is still 1676×258 (aspect 6.5) with labels near edges
      and several arrowheads crowded onto the `Return 400` / `Retry payment` cluster.
- [ ] Verify shape-specific sizing and label wrapping for every shape, including CJK text
      (`e69104220`, `f238884fc`, `044ecf89b`).

## P1 — Audit render defects by diagram

All items below were measured on the current v0.5.0 renders of the locked audit examples
(the objective text gates do not detect any of them).

- **Flowchart**
  - [ ] **Parallelogram labels cross the slanted borders** — `flowchart/01`:
    `C[/Input / Output/]` (117.6 px at 14 px) spans x 60.5–178.1 while the polygon interior
    at the glyph top (y≈581) is 65.3–185.2 and at the glyph bottom (y≈595) 54.2–174.1, so
    the text crosses the left slant by ~4.8 px and the right slant by ~4.0 px;
    `D[\Manual operation\]` (134.4 px) crosses the slants by 3–7 px. Size/wrap labels
    against the interior width at the text band, not the bounding-box width.
- **Sequence**
  - [ ] **Bottom self-message collides with the bottom participant box** — `sequence/02`:
    `S->>S: emit metrics` loops down to y=1368.4 while the footer `Server` box spans
    y 1355.4–1420.4; the box is painted after edges and hides the return arm and arrowhead.
    Reserve room for self-messages above footer boxes (or omit footer boxes when a loop
    extends below them).
  - [ ] **`loop` header overlaps its pentagon badge** — `sequence/02`: `[retry up to 3 times]`
    (bbox x 501.9–678.3, y 613.6–627.6) overlaps the `loop` badge
    (x 464–519.2, y 603.2–623.2) by ~17×10 px. Place the title after the badge with a gap
    and wrap/shrink or widen the frame when it does not fit.
  - [ ] **Self-message label lands in the wrong `par` section** — `sequence/02`: the
    `process payload` label rect (x 526.1–678.1, y 357.0–385.0) sits 152 px left of the
    `W->>W` loop (x 681.8–716.8) inside the `par` frame and below its divider (y=353.6), so
    it reads as part of the `[audit]` band; the loop itself spans y 341–376 across the
    divider. Place self-loop labels above/next to the loop and keep the loop inside its
    section band.
- **Pie**
  - [ ] **Title is offset and crowds the pie** — `pie/02`: the title is centred on the pie
    (x=254.5) instead of the chart+legend canvas (centre 383.9), and its baseline y=25 sits
    only 3 px above the pie top (y=28). Centre it over the full content and reserve a title
    band above the pie.
- **QuadrantChart**
  - [ ] **Point marker overlaps a quadrant title** — `quadrant/01`: `Feature C` marker
    (circle at 305.2,302, r=5) overlaps the `Watch` title (bbox x 266.2–308.2, y≈291.5–303).
  - [ ] **Edge point labels leave the quadrant border** — `quadrant/01`: `Feature G` label
    (x 512.2–587.8) crosses the right border x=557.2 by 30.6 px; `Feature F` label
    (x 177.4–253.0) crosses the left border x=197.2 by 19.8 px. Keep labels inside the grid
    (or clamp them to the quadrant bounds) when resolving collisions.
  - [ ] **Title wraps unnecessarily** — `quadrant/01`: `Product Strategy Matrix` renders as
    `Product Strategy` / `Matrix` although one line is 184.8 px at 14 px inside a 615.6 px
    canvas / 360 px grid. Cause: the generic `measure_label` wraps at the default
    `max_label_width_chars=22` measured at a 16 px baseline (23 chars > 22); measure titles at
    their render size/unwrapped content width.
- **Gantt**
  - [ ] **Inconsistent task-label placement** — `gantt/01`: `Backend API` and `Web UI` draw
    their label centred inside the bar (11.31 px, `text-anchor="middle"`) while the other 8
    tasks use the left label column, leaving those two rows blank on the left. Cause:
    `render_gantt` switches to an inside label whenever
    `task.width >= text_width + 2*pad && bar_height >= font*1.1`. Use one placement rule for
    every task (Mermaid's left label column, or a consistent inside/outside rule).
- **GitGraph**
  - [ ] **`TB` header pill collides with commit A** — `gitgraph/04`: in `gitGraph TB`, the
    commit `A` HIGHLIGHT bullet square spans y 24.0–40.0 and overlaps the `main` branch
    header pill (y 0–24.56) by 0.56 px. Leave a gap between the header row and the first
    commit row.
  - [ ] **`develop` branch is low contrast** — `gitgraph/04`: branch slot `#f9f986` is
    1.11:1 against the white canvas; its line, commit circles and the white cherry-pick
    glyph inside the pale-yellow circle are nearly invisible. Choose branch colours with
    adequate background contrast and use contrast ink for the cherry-pick glyph.
  - [ ] **Right-side tags are clipped by the canvas** — `gitgraph/04`: the rotated `merged`
    and `picked` tag polygons reach x=230.34 while the viewBox ends at x=226.34 (−30.8 +
    257.14), clipping ~4 px. Include rotated tag extents in the canvas bounds.
- **TreeView**
  - [ ] **Guide lines are disconnected ticks** — `treeview/01`: each nested row draws only
    `M line_x,row.y-font*0.55 L line_x,row.y L icon_x-3,row.y` (≈9 px vertical + 3 px
    horizontal) with no trunk from the parent or continuation between siblings, instead of
    Mermaid's continuous `│`, `├──`, `└──` guides. Draw ancestor trunks at every depth and
    proper elbow ends (last child `└──`, otherwise `├──`).
- **Mindmap**
  - [ ] **Root label has low contrast** — `mindmap/01`: `Platform Roadmap` renders `#000000`
    on `git0` `#7373f8` = 5.54:1 (theme ink `#1E293B` only 3.86:1, white 3.79:1); the fill is
    too dark/saturated for either ink to read comfortably. Root text already comes from
    `gitBranchLabel0 = ink_for(git0)`, so the fix is a lighter/softer root fill (or a theme
    fill that leaves adequate contrast headroom).
  - [ ] **Branches are straight line segments** — `mindmap/01`: all 19 edges are two-point
    `M … L …` polylines; only the `tidy-tree`/`lr-tree` algorithms set `curve_edges`, while
    the default layout emits center-to-center straight edges. Use Mermaid's `curveBasis` /
    organic curved branches for the default algorithm too.
- **Venn**
  - [ ] **Excessive blank margins** — `venn/02`: circles occupy x 243.2–526.0 (37% of the
    760 px width) and y 109.2–427.8 of the 524.35 px height, leaving 234–243 px side margins
    and ~96 px below; `compute_venn_layout` hard-codes `width = 760.0` and
    `height = center_y + 260.0`. Fit the canvas to the actual circle/label bounding box plus
    padding.

## P1 — Cross-cutting text, theme, accessibility

- [x] **Automatic colour assignment (mermaid-js palettes)** landed in v0.5.0: 12-slot
      `borderColorArray`/`bkgColorArray`, `cScale*`, `seriesColorArray`/`plotColorArray`,
      `pieStroke<n>`, 8-slot git palette, `Theme::from_base_colors`/`derive_palettes`,
      percentile-free colour maths (`parse_color`, `luminance`, `contrast_ratio`,
      `Theme::ink_for`) and `themeVariables` palette overrides. Wired into flowchart
      subgraphs (`data-color-id="color-N"`), pie, treemap, mindmap, gantt, gitgraph, journey
      and xychart.
- [ ] Finish **contrast-aware ink** on the diagrams that still use fixed label colours: only
      treemap leaves and palette-painted subgraph titles call `Theme::ink_for` directly today;
      gantt band/task labels (`#FFFFFF`/`#0F172A` by luminance), gitgraph glyphs and the
      remaining diagram types do not. Mindmap root text already goes through
      `gitBranchLabel0 = ink_for(git0)`, but the `git0` `#7373f8` fill caps it at 5.54:1 (white
      3.79:1) — the fill palette, not the ink fallback, needs fixing there
      (`1dff9e52e`, `704742112`, `b5c136bc7`, `0e3f1acb8`).
- [ ] Replace ad-hoc per-diagram text measurement/wrapping with one shared label layout
      supporting markdown, bullets, HTML subset, CJK/emoji width and intentional line breaks
      (`64c738a30`, `e385c2b0f`, `0f51732ce`, `123b4e3bd`, `18bf92d2b`).
- [ ] Decode HTML entities in rendered labels across all diagram types (`3c159ac03`, `864c09e4b`).
- [ ] Emit accessible `<title>`/`<desc>` from `accTitle`/`accDescr` consistently across all
      diagram types (currently parsed/skipped, not emitted).
- [ ] Standardize font stack and metrics (including monospace fallback) (`1c44b13f6`).

## P2 — Regression gates and cleanup

- [x] Add the 42 audit examples to a Rust regression test (`tests/audit_examples.rs`):
      expected diagram kind, finite/bounded layout dimensions, deterministic SVG, plus
      feature assertions for the newly supported syntax and unknown-header rejection.
- [x] Add parse-error tests for unsupported/unknown headers and malformed examples.
- [x] Re-ran `audit/run_audit.py` against v0.5.0; `audit/results.json` reproduces
      byte-for-byte (0 field diffs over all 42 examples), so the committed results are current.
      Run it after each batch and keep this TODO in sync with landed fixes.
- [ ] **Expand the audit example set** — 11 of 25 supported diagram kinds have examples. Add
      `class`, `state`, `er`, `journey`, `timeline`, `requirement`, `c4`, `sankey`, `zenuml`,
      `block`, `packet`, `kanban`, `architecture`, `radar` (with `manifest.json` entries and a
      refreshed `examples.lock.json`), plus examples for theme presets/palette slots, config
      files, `--check` diagnostics/invalid input, and embedded diagrams.
- [ ] Expand automated checks from text boxes to geometry and paint: node overlap, edge
      crossings, cross-subgraph edge length, port side alignment, arrowhead/port
      perpendicularity (the 9 offenders found above), whitespace/utilization, shape
      containment (parallelogram text), marker/label vs title collisions (quadrant),
      out-of-canvas polygons (gitgraph tags), pie slice/legend consistency, straight vs
      curved connectors (mindmap), and stroke/glyph contrast.
- [ ] Add `--check` diagnostics for connector geometry, and for source the renderer silently
      mis-parses (embedded blocks warn only for the flowchart host while emitting phantom
      nodes).

---

### Appendix: decision-model filter provenance

- Clone: `tmp/mermaid.js`, `mermaid-js/mermaid@ef22d26f0` (2026-12-25), window 2025-12-25 to
  2026-12-25. (The local clone has since moved to `88161523`, 2026-12-28, which is where the
  v13 embedded-diagram docs/ADR-15 were read for the P0 item above.)
- Extracted 7,164 non-merge one-liners; 3,967 candidate subjects sent to `jev-1.16`; 1,705
  accepted as visual/aesthetic/rendering changes.
- Scope mentions among accepted commits: flowchart 116, sequence 70, gantt 37, gitgraph 18,
  mindmap 26, pie 27, quadrant 18, treemap 22, treeview 24, xychart 28, venn 21.
- Selected 76 upstream fixes are mapped to TODO areas in
  `audit/mermaid-js-aesthetics-summary.md`; full accepted list is
  `audit/mermaid-js-aesthetics.csv`.
