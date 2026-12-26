# Mermaid renderer audit — key-scope examples

Scope: `flowchart`, `sequenceDiagram`, `gantt`, `gitGraph`, `mindmap`, `pie`,
`quadrantChart`, `treemap`, `treeView`, `xychart`, `venn`.

## Objective criteria

Every example in `audit/examples/` is checked with `audit/run_audit.py` against the same
objective gates:

1. **Acceptance / diagram identity** — the CLI renders successfully and `--dumpLayout` reports
   the expected diagram kind. Unsupported/unknown headers must fail clearly instead of being
   parsed as another diagram type.
2. **Feature coverage** — the example exercises the diagram's core syntax (shapes, connectors,
   frames, sections, axes, annotations, metadata, styles, directions, edge cases).
3. **Label completeness** — labels listed in `audit/manifest.json` must appear in the output.
   A missing expected label is a lost node, dropped point, or truncated text. Non-visual
   metadata (e.g. sequence `link` tooltip `Dashboard`) is excluded from canvas-label checks.
4. **No text collisions** — approximate monospace text boxes must not overlap another text box
   by more than 15% of the smaller box, and must not be painted over by a later opaque shape.
5. **Canvas fit** — no text box may extend outside the SVG `viewBox`.
6. **Determinism** — rendering twice produces byte-identical SVG.
7. **Visual review** — rendered PNGs are inspected for shape fidelity, connector routing, label
   wrapping/clipping, spacing, contrast, and extreme aspect ratios.

Run it with:

```sh
python3 audit/run_audit.py --mmdr /path/to/mmdr
```

The example sources are locked by SHA-256 in `audit/examples.lock.json`; `run_audit.py`
verifies the lock before running and fails on any modified, missing, or added `.mmd` file.
Before/after PNGs are generated from the exact same locked source bytes with:

```sh
python3 audit/render_before_after.py \
  --before-bin /path/to/baseline/mmdr \
  --after-bin target/release/mmdr \
  --out-dir /tmp/audit-compare
```

The current output is saved in `audit/results.json`. All 42 examples render deterministically
and pass all objective gates after the implementation revision.

## Current results summary

| Scope | Examples | Expected kind | Missing labels | Text overlaps | Occluded text | Status |
|:--|--:|:--|--:|--:|--:|:--|
| flowchart | 5 | 5/5 | 0 | 0 | 0 | Pass — new shape syntax, multiline labels, flag shapes, title/accDescr fixed |
| sequence | 4 | 4/4 | 0 | 0 | 0 | Pass — `-)`, `par_over`, `box`, `rect` colour, autonumber step, wrap cap fixed |
| gantt | 4 | 4/4 | 0 | 0 | 0 | Pass — metadata skipped, after/date range fixed, labels untruncated |
| gitgraph | 4 | 4/4 | 0 | 0 | 0 | Pass — `order:N`, cherry-pick, TB header and tags fixed |
| mindmap | 4 | 4/4 | 0 | 0 | 0 | Pass — class/icon decorators parsed, cloud/bang, quoting and wrapping fixed |
| pie | 4 | 4/4 | 0 | 0 | 0 | Pass — source order preserved; legend/theme config parity remains optional |
| quadrant | 3 | 3/3 | 0 | 0 | 0 | Pass — quoted colon labels parsed, dynamic margins (compact sparse / extra space dense), collision-free |
| treemap | 4 | 4/4 | 0 | 0 | 0 | Pass — squarified weighted layout, section headers keep values visible, labels fitted inside tiles, numbered callouts only for tiny tiles |
| treeview | 3 | 3/3 | 0 | 0 | 0 | Pass — new TreeView parser/layout/renderer |
| xychart | 4 | 4/4 | 0 | 0 | 0 | Pass — legends, horizontal orientation, point labels, title fit |
| venn | 3 | 3/3 | 0 | 0 | 0 | Pass — new Venn parser/layout/renderer |

### Before / after findings summary

The first audit (before implementation) found semantic and geometric defects without crashes:
flowchart advanced syntax split into phantom nodes; sequence dropped `-)` messages and ignored
`par_over`/autonumber step; gantt metadata became tasks and compact/`after` cases produced a
2082 axis; gitgraph `order:N` became ghost lanes and cherry-pick was dropped; mindmap
decorators became overlapping nodes; quadrant quoted labels containing `:` were dropped;
treemap ignored values and dropped 28 labels; treeView/venn silently fell back to Flowchart;
xychart had no legends, point labels or horizontal orientation.

After the implementation revision, every row above is clean in `audit/results.json`:
0 missing labels, 0 out-of-bounds text, 0 text overlaps, 0 occluded text for all 42 examples.

## Mermaid.js history filter

`tmp/mermaid.js` was cloned from `mermaid-js/mermaid` (HEAD `ef22d26f0`, 2026-12-25). The
last 12 months contain 7,164 non-merge commits; 3,967 candidate one-liners were sent to the
`jev-1.16` System One decision model, which accepted 1,705 as visual/aesthetic/rendering
changes. See `audit/mermaid-js-aesthetics-summary.md` for counts, shortlisted fixes, and
`audit/mermaid-js-aesthetics.csv` for the full accepted list.
