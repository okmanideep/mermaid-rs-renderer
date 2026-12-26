# Mermaid renderer audit TODO

Audit inputs: `audit/examples/` (42 exhaustive examples), `audit/manifest.json`,
`audit/run_audit.py`, `audit/results.json`, and `audit/AUDIT.md`.
Mermaid.js visual/aesthetic changes from the last 12 months were filtered with `jev-1.16`
(3,967 candidates → 1,705 accepted); the shortlist is in
`audit/mermaid-js-aesthetics-summary.md` (full list in `audit/mermaid-js-aesthetics.csv`).

Implementation revision status: all 42 audit examples now parse to their expected diagram
kind and pass the objective gates (labels, no text overlaps, no occlusion, bounds,
determinism). `treeView` and `venn` are now first-class supported diagrams.

Priority: **P0** = wrong/unsupported output or lost content; **P1** = serious readability or
parity gap; **P2** = polish, config, and regression hardening.

---

## P0 — Diagram identity and missing diagram types

- [x] **Stop unknown/hyphenated headers silently falling back to `Flowchart`.**
      `treeView`/`treeView-beta` and `venn`/`venn-beta` are detected explicitly; unknown
      hyphenated headers no longer match as bare flowchart edges, and `looks_like_flowchart_edge_syntax`
      rejects lone-hyphen tokens. Regression tests live in `tests/audit_examples.rs`.
- [x] **Implement `treeView` / `treeView-beta`** (`packages/diagram-treeview` upstream).
      - Parser: box-drawing preprocessor (`├──`, `└──`, `│`, `┣━━`, `┗━━`, `┃`) and
        indentation trees, quoted/bare names, trailing `/` directory styling, `:::highlight`
        class annotation, `icon(...)`, `## description`, title/accTitle/accDescr, comments.
      - Layout/render: row-per-node with indentation/connector lines, folder/file icons,
        highlight row, description column, unicode and consecutive-space preservation.
      - Upstream refs: `2199ed77b`, `222b347f8`, `fc2f70d70`, `bd4e38a77`.
- [x] **Implement `venn` / `venn-beta`** (`packages/diagram-venn` upstream).
      - Parser: `title`, `set id["label"]: size`, `union A,B["label"]: size`,
        `text A,B t1["label"]`, indented `text ...`, `style` (`fill`, `fill-opacity`,
        `stroke`, `stroke-width`, `color`), comments/directives.
      - Layout: deterministic circle layout for 2–8 sets with finite set areas, union/text
        labels with collision-free placement and opaque label backplates.
      - Render: translucent set circles, set/union/text labels, title, style fills/strokes.
      - Upstream refs: `656548e32`, `5700be6a8`, `88dfb9bc6`, `ceb5f475c`, `8ab4ea679`.
- [ ] **Remaining polish:** implement the full finite set-area `venn.js` solver (current
      layout is a deterministic geometric approximation), `fill-opacity` style keyword and
      `venn1`–`venn8` theme slot names, plus treeView `?` fallback square for unknown icons.

## P0 — Parser feature gaps in supported diagrams

### Flowchart
- [x] Support the new **`A@{ shape: rounded, label: "..." }`** node syntax and common shape
      names; label re-declarations preserve both labels instead of dropping content.
- [x] Support **flag shape** `A>label]` and fix hyphenated labels being split as extra edges.
- [x] Support **multiline quoted labels** `A["one\n two"]` and **`accDescr { ... }` blocks**;
      strip/handle frontmatter `title` and render it via the shared diagram title band.
- [x] Subgraph `id [title]` forms, subgraph `direction`, `classDef`/`class`, `click` links
      and edge styles were already parsed; verified by `flowchart/01`–`05`.
- [ ] Apply upstream shape-measurement/wrapping fixes for every non-rectangular shape
      (`e69104220`, `f238884fc`, `e4a4c9999`, `0256d4b7e`).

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
      (`aab01d3cb`, `bee150940`).

### QuadrantChart
- [x] **Parse quoted point labels containing `:`** without splitting at the inner colon.
- [x] Strip surrounding quotes from axis labels and point labels.
- [x] Collision-free point label placement inside the canvas (`render_quadrant`) with
      dynamic canvas margins: sparse matrices (e.g. `01_strategy`) stay compact with no
      fixed 160 px blank border, while dense label clouds add extra placement space and a
      full-canvas fallback scan guarantees no overlapping point labels.
- [ ] Wrap axis/quadrant titles at 90% of span (`4cf6d65be`, `dc975e87d`) and isolate
      per-quadrant theme fills (`1621e7992`) as config parity.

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
- [ ] Leaf contrast-aware ink, `fill-opacity`, section fill cycling and `valueFormat`
      (`a7fcf1b60`, `25e42a1c4`, `704742112`, `66e6f67eb`, `337e7d370`), and exact
      mermaid-cli truncation with `...` when a tile is too small for any label.

### Pie
- [x] Preserve source slice/colour order (removed value sorting) and existing guards for
      zero/positive sums and CJK title fitting.
- [ ] Multi-column legends for tall legends (`5750a4abb`, `8a4d78388`), wrapped multiline
      legend labels (`56af30c1b`), legend position/inner-hole config (`0d40953d6`, `7962375d7`).

### XYChart
- [x] **Legends for named bar/line series** with swatches and wrapping rows.
- [x] **Support `horizontal` orientation** with category labels on the left and numeric
      axis along the bottom.
- [x] Support **per-point labels** (`line [8 "goal", 8, 7 "min", 7]`) and clamp labels
      inside the plot.
- [x] Clip/truncate series to category count, draw bars from zero, and centre/fit titles.

---

## P1 — Flowchart layout, routing, and readability

- [ ] Fix cross-subgraph routing through nested clusters (`flowchart/02` now passes the
      objective text gates but route aesthetics can still improve; `ea99081ae`, `f0e2c581e`,
      `05e91ead6`).
- [ ] Reduce label pileups and long-canvas distortion in cycles/back edges:
      `flowchart/03_edges_labels_cycles` remains 1676×258 with labels near edges.
- [ ] Verify shape-specific sizing and label wrapping for every shape, including CJK text
      (`e69104220`, `f238884fc`, `044ecf89b`).

## P1 — Cross-cutting text, theme, accessibility

- [ ] Replace ad-hoc per-diagram text measurement/wrapping with one shared label layout
      supporting markdown, bullets, HTML subset, CJK/emoji width and intentional line breaks
      (`64c738a30`, `e385c2b0f`, `0f51732ce`, `123b4e3bd`, `18bf92d2b`).
- [ ] Decode HTML entities in rendered labels across all diagram types (`3c159ac03`, `864c09e4b`).
- [ ] Emit accessible `<title>`/`<desc>` from `accTitle`/`accDescr` consistently across all
      diagram types (currently parsed/skipped, not emitted).
- [ ] Shared contrast check / theme-aware ink selection for fills (gantt bands, treemap
      leaves, quadrant fills, dark themes; `1dff9e52e`, `704742112`, `b5c136bc7`, `0e3f1acb8`).
- [ ] Standardize font stack and metrics (including monospace fallback) (`1c44b13f6`).

## P2 — Regression gates and cleanup

- [x] Add the 42 audit examples to a Rust regression test (`tests/audit_examples.rs`):
      expected diagram kind, finite/bounded layout dimensions, deterministic SVG, plus
      feature assertions for the newly supported syntax and unknown-header rejection.
- [x] Add parse-error tests for unsupported/unknown headers and malformed examples.
- [ ] Expand automated checks from text boxes to node/edge geometry: node overlap, edge
      crossings, cross-subgraph edge length, port side alignment, whitespace/utilization.
- [x] Re-ran `audit/run_audit.py`; `audit/results.json` and `audit/AUDIT.md` are up to date.
      Run it after each batch and keep this TODO in sync with landed fixes.

---

### Appendix: decision-model filter provenance

- Clone: `tmp/mermaid.js`, `mermaid-js/mermaid@ef22d26f0` (2026-12-25), window 2025-12-25 to
  2026-12-25.
- Extracted 7,164 non-merge one-liners; 3,967 candidate subjects sent to `jev-1.16`; 1,705
  accepted as visual/aesthetic/rendering changes.
- Scope mentions among accepted commits: flowchart 116, sequence 70, gantt 37, gitgraph 18,
  mindmap 26, pie 27, quadrant 18, treemap 22, treeview 24, xychart 28, venn 21.
- Selected 76 upstream fixes are mapped to TODO areas in
  `audit/mermaid-js-aesthetics-summary.md`; full accepted list is
  `audit/mermaid-js-aesthetics.csv`.
