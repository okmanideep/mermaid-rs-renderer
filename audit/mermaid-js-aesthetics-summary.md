# Mermaid.js visual/aesthetic commit filter (last 12 months)

- Clone: `tmp/mermaid.js` (mermaid-js/mermaid at `ef22d26f0`, 2026-12-25)
- Window: 2025-12-25 .. 2026-12-25
- Non-merge commit subjects extracted: 7164
- Candidate one-liners sent to `jev-1.16` (excluding docs/tests/chore/ci/build/release and non-visual refactor/perf): 3967
- Decision model accepted as visual/aesthetic/rendering changes: 1705 (43.0%)
- Full accepted list: `audit/mermaid-js-aesthetics.csv`

| Diagram scope | Accepted commits mentioning scope |
|:--|--:|
| flowchart | 116 |
| sequence | 70 |
| gantt | 37 |
| gitgraph | 18 |
| mindmap | 26 |
| pie | 27 |
| quadrant | 18 |
| treemap | 22 |
| treeview | 24 |
| xychart | 28 |
| venn | 21 |

## Selected fixes shortlisted for adoption

| Scope | Commit | One-liner | Adopt for |
|:--|:--|:--|:--|
| flowchart | `e4a4c9999` | fix(flowchart): make the title box taller for subGraphTitleMargin.top (D936, mermaid-js#9222) | Subgraph title margin/title spacing |
| flowchart | `e69104220` | fix(flowchart): size non-rectangular shapes from the label's height too | Non-rectangular shapes clip labels |
| flowchart | `f238884fc` | fix(flowchart): preserve stadium caps and exempt selected shapes from label wrapping | Shape-aware label wrapping/caps |
| flowchart | `ea99081ae` | fix(flowchart): drop cyclic subgraph memberships before layout (D871) | Cyclic/nested subgraph membership |
| flowchart | `f0e2c581e` | fix(flowchart): treat a member kept by a deeper nested subgraph as nested | Nested subgraph containment |
| flowchart | `05e91ead6` | fix(core): end labels clear of every edge's labels (#152 review) | Edge-end label collision avoidance |
| flowchart | `17ab1f6c6` | fix(core): end markers as obstacles for edge-end labels (#201) | Arrowhead obstacles for labels |
| flowchart | `0256d4b7e` | feat(flowchart): place subgraph titles with subGraphTitlePosition and titlePosition | Subgraph title placement config |
| sequence | `0425e7af4` | fix(sequence): wrap messages between adjacent participants inside the lifelines (#1239) | Message wrapping within the span |
| sequence | `fbc2a8313` | fix(sequence): widen the gap for a message label wider than its lifelines in cells | Widen lanes for long messages |
| sequence | `b16180bac` | fix(sequence): keep message labels off their lifelines in cells | Message label/lifeline collision |
| sequence | `b463a1e80` | fix(sequence): place message text at v12's height above its line (#1237) | Message baseline placement |
| sequence | `c9b2c03ec` | fix(sequence): start the first row's content below every participant's name | First row clearance under participant boxes |
| sequence | `cca641a0a` | fix(sequence): symmetric arrowheads, lifeline-centred autonumbers, and aligned activation tops | Arrowhead/autonumber/activation alignment |
| sequence | `e53640e6d` | fix(sequence): add rect background theme support across themes | Sequence `rect` background support |
| gantt | `57551bba9` | fix(gantt): a label wider than its drawn bar goes outside it (#1249, D729) | Long bar labels overflow |
| gantt | `7acfcb05b` | fix(gantt): keep a task's label beside its bar when the task ends before its start | Reversed task timing labels |
| gantt | `cf9e9692a` | fix(gantt): keep every task of a reversed time axis inside the plot | Reversed time axis bounds |
| gantt | `7e8a8d5ab` | fix(gantt): end the time axis at a late task's start | Time axis bounds from late tasks |
| gantt | `8850219a5` | fix(gantt): tick a one-instant domain and clamp excludes to the plot | Degenerate time domains |
| gantt | `f74d985f0` | fix(gantt): first band clears the grid and bar fills, milestone hint for an id in the duration field | First section band/milestone parsing |
| gantt | `1dff9e52e` | fix(gantt): zebra section bands, contrast measured as drawn (#1249, D730) | Section band readability/contrast |
| gantt | `8e2938681` | fix(gantt): size vert markers to compacted rows in compact mode | Compact mode marker sizing |
| gitgraph | `9bd3a452a` | fix: align branch label background with text for multi-line labels in LR GitGraph | Multi-line/long branch labels |
| gitgraph | `981a62e4e` | fix(gitGraph): correct BT orientation arc sweep flags in drawArrow() | BT orientation arrows |
| gitgraph | `b5c136bc7` | fix(gitgraph): fill the classic cherry-pick body with textColor (#1287) | Commit type body styling |
| mindmap | `c2b7e150a` | fix(mindmap): wrap square, rounded and hexagon labels at 120 px by default (#1174, D744) | Mindmap label wrapping |
| mindmap | `d734d027d` | fix(mindmap): clamp mindmap.maxNodeWidth to 120..1200 and wrap every shape at it (D769) | Consistent max node width |
| mindmap | `430ac9b4d` | fix(mindmap): centre node labels when htmlLabels is false | Centered node text |
| mindmap | `3e8f53071` | fix(mindmap): edge ids from the child alone, numeric-string config, bang arc radius (#387) | Bang/cloud shape rendering |
| mindmap | `f467d882a` | feat(v13): mindmap ::icon() draws the icons extension's glyph (#328) | Mindmap icon syntax |
| pie | `5750a4abb` | fix(pie): break a legend taller than the canvas into columns (D616) | Overflowing legend columns |
| pie | `8a4d78388` | fix(pie): wrap legend columns within pie circle height to stay below title (#9304) | Legend/title collision |
| pie | `56af30c1b` | fix(pie): review fixes: multi-line labels clear of each other, markdown strings, no Infinity, language-service changesets, minimal isValidId | Multi-line legend labels |
| pie | `232466dd5` | fix: prevent long pie chart titles from being clipped | Long title clipping |
| pie | `0b076b0ce` | fix(pie): keep slice angles finite for tiny positive sums | Tiny slice angle robustness |
| pie | `d31993fe2` | fix: pie: Don't sort, keep order. Keep color order constant. | Slice/color ordering parity |
| quadrant | `4cf6d65be` | fix(quadrant): wrap axis labels at 90% of allocated span (D809, #1262) | Axis label wrapping |
| quadrant | `dc975e87d` | fix(quadrant): wrap quadrant labels at 90% of quadrant width (D809, #1264) | Quadrant title wrapping |
| quadrant | `7e4a1a203` | fix(v13): quadrant point stroke and bounds; MIGRATION colour rows (#312 review) | Point bounds/clamping |
| quadrant | `1558fa9f4` | Position and key text quadrant points; simplify chart rendering (D931) | Point label positioning |
| quadrant | `1621e7992` | fix(quadrant): setting only quadrant1Fill no longer recolours quadrants 2-4 (#1265, D738) | Per-quadrant theme fill isolation |
| treemap | `84c003fda` | Draw weighted treemap tiles and key sub-cell values (D931) | Weighted tile layout + values |
| treemap | `337e7d370` | feat(treemap): custom layout (TreemapLayout) and valueFormat (#485) | Custom layout/value formatting |
| treemap | `a7fcf1b60` | fix(treemap): keep leaf values under taller labels and preserve classDef fill-opacity | Leaf value placement/wrapping |
| treemap | `25e42a1c4` | fix(treemap): leaf labels take one ink, treemapLeafLabelColor (D898, mermaid-js/mermaid-v13#1662) | Leaf label ink/contrast |
| treemap | `66e6f67eb` | fix(treemap): cycle section fills through slots 1 to 12 (#844) | Section fill cycling |
| treemap | `704742112` | fix(treemap): leaf ink per fill, measured on the section's and the leaf's fill (D898) | Contrast-aware leaf ink |
| xychart | `6ae9be758` | fix(xychart): keep data labels readable when short stub bars cannot fit them inside (#1374) | Data label placement |
| xychart | `fcc0899ad` | fix(xychart): move overflowing outside data labels inside their bars (#1439) | Overflowing data labels |
| xychart | `32d9be917` | fix(xychart): clip out-of-range line plots to the plot area | Out-of-range line clipping |
| xychart | `05111aba3` | fix(xychart): clip both line ends against original segment and check pre-clip parity | Line clipping endpoints |
| xychart | `8dcdce40e` | fix(xychart): truncate plot data to match x-axis category count | Series/category count mismatch |
| xychart | `4a722fb62` | fix(xychart): centre the title over the plot area | Title centering |
| xychart | `7917c1a5d` | fix(xychart): measure text in SVG units and only show the title when it fits | Title fit |
| xychart | `b9074fca0` | feat(xychart): add per-point text labels for line charts | Per-point data labels |
| xychart | `1c8bcb40d` | Add legends to XY charts | XY chart legend |
| xychart | `d60f43cff` | fix(xychart): cap data-label size, clear lines/point labels, draw bars from zero (#1374) | Data-label sizing/bars from zero |
| xychart | `1d2b05075` | fix(xychart): one data-label size across all bar plots (D748) | Uniform data-label size |
| treeview | `fc2f70d70` | fix(treeView): preserve consecutive spaces and unicode in labels | TreeView UTF-8/whitespace labels |
| treeview | `bd4e38a77` | fix(treeview): draw v12's ? square for an icon that cannot be drawn (#1283) | Missing icon fallback |
| treeview | `2199ed77b` | feat(treeView): T4 SVG renderer, icons and treeView's theme table (#575) | TreeView renderer baseline |
| treeview | `222b347f8` | fix(treeView): #578 review, roomy padding, shared name read-back, highlighted() on the model | TreeView highlight row/padding |
| venn | `88dfb9bc6` | fix(venn): auto-inject pairwise subsets for set unions in renderer | Unions render pairwise subsets |
| venn | `ceb5f475c` | fix(venn): start text grids below the labels and keep them inside the area (D750) | Venn text region placement |
| venn | `5700be6a8` | feat(venn): T4 SVG renderer and theme table (#495) | Venn renderer baseline |
| venn | `656548e32` | feat(venn): T3 layout and venn.js solver (#491) | Venn circle solver |
| core | `64c738a30` | feat(core/text): add layoutLabel with markdown, bullets, HTML subset and CJK wrapping | Shared label layout/CJK wrap |
| core | `e385c2b0f` | fix(core): label pieces end where glyphs end around CJK punctuation and marks (D901, mermaid-v13#1690) | CJK punctuation width |
| core | `3c159ac03` | fix(gantt,gitgraph,treeview,railroad): decode entity codes in drawn text (#779) | HTML entity decoding |
| core | `864c09e4b` | feat(core): decode punctuation entity names, export decodeEntities, keep unknown #name; as written (#778) | Entity name handling |
| core | `0f51732ce` | fix(core): a CJK-block emoji keeps its U+FE0F when a label wraps (D901, mermaid-v13#1690) | Emoji sequence preservation |
| core | `1c44b13f6` | feat(core): one Arimo-first font stack in every theme, sans table read from Arimo (D895, D897) | Shared font stack/metrics |
| core | `05e91ead6` | fix(core): end labels clear of every edge's labels (#152 review) | Label collision handling |
| core | `17ab1f6c6` | fix(core): end markers as obstacles for edge-end labels (#201) | Arrowheads as label obstacles |
| core | `152559393` | fix: D850 title fallback to max-clearance position (#9127) | Title fallback placement |

