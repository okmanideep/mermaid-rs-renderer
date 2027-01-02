use serde::{Deserialize, Serialize};

const MERMAID_GIT_COLORS: [&str; 8] = [
    "hsl(240, 100%, 46.2745098039%)",
    "hsl(60, 100%, 43.5294117647%)",
    "hsl(80, 100%, 46.2745098039%)",
    "hsl(210, 100%, 46.2745098039%)",
    "hsl(180, 100%, 46.2745098039%)",
    "hsl(150, 100%, 46.2745098039%)",
    "hsl(300, 100%, 46.2745098039%)",
    "hsl(0, 100%, 46.2745098039%)",
];

const MERMAID_GIT_INV_COLORS: [&str; 8] = [
    "hsl(60, 100%, 3.7254901961%)",
    "rgb(0, 0, 160.5)",
    "rgb(48.8333333334, 0, 146.5000000001)",
    "rgb(146.5000000001, 73.2500000001, 0)",
    "rgb(146.5000000001, 0, 0)",
    "rgb(146.5000000001, 0, 73.2500000001)",
    "rgb(0, 146.5000000001, 0)",
    "rgb(0, 146.5000000001, 146.5000000001)",
];

const MERMAID_GIT_BRANCH_LABEL_COLORS: [&str; 8] = [
    "#ffffff", "black", "black", "#ffffff", "black", "black", "black", "black",
];

const MERMAID_GIT_COMMIT_LABEL_COLOR: &str = "#000021";
const MERMAID_GIT_COMMIT_LABEL_BG: &str = "#ffffde";
const MERMAID_GIT_TAG_LABEL_COLOR: &str = "#131300";
const MERMAID_GIT_TAG_LABEL_BG: &str = "#ECECFF";
const MERMAID_GIT_TAG_LABEL_BORDER: &str = "hsl(240, 60%, 86.2745098039%)";
const MERMAID_TEXT_COLOR: &str = "#333";

/// Palette slots of the scale palettes (`cScale`, `cScaleInv`, …): mermaid-js's
/// `THEME_COLOR_LIMIT`.
pub const PALETTE_SLOTS: usize = 12;
/// Slots of the git palettes (`git`, `gitInv`, `gitBranchLabel`).
pub const GIT_SLOTS: usize = 8;
/// WCAG 2 AA contrast for body text; `ink_for` keeps the theme's ink only when it reaches it.
pub const AA_TEXT_CONTRAST: f32 = 4.5;

/// `default`/`modern`: `borderColorArray`, Tailwind-400, one per subgraph slot
/// (mermaid-js `TAILWIND_400`, fuchsia..rose).
const TAILWIND_400: [&str; 12] = [
    "#e879f9", "#2dd4bf", "#fb923c", "#22d3ee", "#4ade80", "#a78bfa", "#f87171", "#facc15",
    "#818cf8", "#a3e635", "#38bdf8", "#fb7185",
];
/// `bkgColorArray`, Tailwind-50 in the same hue order (mermaid-js `TAILWIND_50`).
const TAILWIND_50: [&str; 12] = [
    "#fdf4ff", "#f0fdfa", "#fff7ed", "#ecfeff", "#f0fdf4", "#f5f3ff", "#fef2f2", "#fefce8",
    "#eef2ff", "#f7fee7", "#f0f9ff", "#fff1f2",
];
/// `cScale0`–`cScale11`: the fixed Tailwind-300 set (purple in slot 3, not cyan).
const TAILWIND_300: [&str; 12] = [
    "#f4a8ff", "#46ecd5", "#ffb86a", "#dab2ff", "#7bf1a8", "#c4b4ff", "#ffa2a2", "#ffdf20",
    "#a3b3ff", "#bbf451", "#74d4ff", "#ffa1ad",
];
/// `git0`–`git7` of the redux/indigo family (mermaid-js `NEO_GIT`).
const NEO_GIT: [&str; 8] = [
    "#7373f8", "#9b9bbf", "#f9f986", "#73b5f8", "#73f8f8", "#73f8b5", "#f873f8", "#f87373",
];
/// `plotColorArray` of the `base` theme (mermaid-js `BASE_PLOT`).
const BASE_PLOT: [&str; 10] = [
    "#FFF4DD", "#FFD8B1", "#FFA07A", "#ECEFF1", "#D6DBDF", "#C3E0A8", "#FFB6A4", "#FFD74D",
    "#738FA7", "#FFFFF0",
];
/// `cScale` of the classic theme (mermaid-js `classic.ts`).
const CLASSIC_C_SCALE: [&str; 12] = [
    "#8686ff", "#ffff78", "#d7ff86", "#c286ff", "#ff86ff", "#ff86c2", "#ff8686", "#ffc286",
    "#c2ff86", "#86ffc2", "#86ffff", "#86c2ff",
];
/// `cScaleInv` of the classic theme.
const CLASSIC_C_SCALE_INV: [&str; 12] = [
    "#ffffb9", "#ababff", "#d0b9ff", "#dcffb9", "#b9ffb9", "#b9ffdc", "#b9ffff", "#b9dcff",
    "#dcb9ff", "#ffb9dc", "#ffb9b9", "#ffdcb9",
];
/// `plotColorArray` of the classic theme.
const CLASSIC_PLOT: [&str; 10] = [
    "#ECECFF", "#8493A6", "#FFC3A0", "#DCDDE1", "#B8E994", "#D1A36F", "#C3CDE6", "#FFB6C1",
    "#496078", "#F8F3E3",
];
/// `cScale` of the mermaid `dark` theme (its fixed dark palette).
const DARK_C_SCALE: [&str; 12] = [
    "#0b0000", "#4d1037", "#3f5258", "#4f2f1b", "#6e0a0a", "#3b0048", "#995a01", "#154706",
    "#161722", "#00296f", "#01629c", "#010029",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub font_family: String,
    pub font_size: f32,
    /// Default text weight. SVG `text` elements inherit this from the root.
    pub font_weight: u16,
    pub primary_color: String,
    pub primary_text_color: String,
    pub primary_border_color: String,
    pub line_color: String,
    pub secondary_color: String,
    pub tertiary_color: String,
    pub edge_label_background: String,
    pub cluster_background: String,
    pub cluster_border: String,
    pub background: String,
    pub sequence_actor_fill: String,
    pub sequence_actor_border: String,
    pub sequence_actor_line: String,
    pub sequence_note_fill: String,
    pub sequence_note_border: String,
    pub sequence_activation_fill: String,
    pub sequence_activation_border: String,
    pub text_color: String,
    /// `git0`–`git7`: the 8-slot git palette. Empty: derived from the base colours.
    pub git_colors: Vec<String>,
    /// `gitInv0`–`gitInv7`. Empty: derived as the inverse of `git_colors`.
    pub git_inv_colors: Vec<String>,
    /// `gitBranchLabel0`–`gitBranchLabel7`. Empty: derived as contrast ink.
    pub git_branch_label_colors: Vec<String>,
    pub git_commit_label_color: String,
    pub git_commit_label_background: String,
    pub git_tag_label_color: String,
    pub git_tag_label_background: String,
    pub git_tag_label_border: String,
    /// Authored pie-slice overrides (`pie1`–`pie12`). Empty: the series palette.
    pub pie_colors: Vec<String>,
    pub pie_title_text_size: f32,
    pub pie_title_text_color: String,
    pub pie_section_text_size: f32,
    pub pie_section_text_color: String,
    pub pie_legend_text_size: f32,
    pub pie_legend_text_color: String,
    pub pie_stroke_color: String,
    pub pie_stroke_width: f32,
    pub pie_outer_stroke_width: f32,
    pub pie_outer_stroke_color: String,
    pub pie_opacity: f32,
    /// Per-slot slice outlines (`pieStroke<n>`, the `indigo` family's strong colour).
    /// Empty: slices are outlined in `background`, as before.
    pub pie_stroke_colors: Vec<String>,
    /// Percent of the slot colour mixed into `background` for a slice fill; 100
    /// draws the slot colour as given (mermaid-js `mix(background, <slot>, <weight>%)`).
    pub pie_fill_mix: f32,
    /// `borderColorArray`: the 12-slot outline palette (Tailwind-400 in the
    /// `default`/`modern` themes). Empty: the theme assigns no per-item colours.
    pub border_color_array: Vec<String>,
    /// `bkgColorArray`: the 12-slot pale fill palette (Tailwind-50).
    pub bkg_color_array: Vec<String>,
    /// `cScale0`–`cScale11`. Empty: derived from the base colours (`hueSources`).
    pub c_scale: Vec<String>,
    /// `cScaleInv0`–`cScaleInv11`. Empty: the inverse of `cScale`.
    pub c_scale_inv: Vec<String>,
    /// `cScaleLabel0`–`cScaleLabel11`. Empty: contrast ink per `cScale` slot.
    pub c_scale_label: Vec<String>,
    /// `seriesColorArray`: pie/series colours, then their tints. Empty: derived
    /// from the base colours (mermaid-js `BASE_SERIES`).
    pub series_color_array: Vec<String>,
    /// `plotColorArray`: chart series colours. Empty: mermaid-js `BASE_PLOT`.
    pub plot_color_array: Vec<String>,
    /// Corner radius for standard (non-pill) flowchart node rectangles.
    pub node_corner_radius: f32,
    /// Default border width for flowchart node shapes. Mermaid `style` /
    /// `classDef` `stroke-width` still wins when present.
    pub node_stroke_width: f32,
    /// Whether the SVG emitter adds the soft drop-shadow filter to node shapes.
    pub node_shadow: bool,
    pub node_shadow_color: String,
    pub node_shadow_opacity: f32,
    pub node_shadow_blur: f32,
    pub node_shadow_offset_y: f32,
    /// Default flowchart connector width. `linkStyle` `stroke-width` wins.
    pub edge_stroke_width: f32,
    /// Default sequence-message connector width.
    pub sequence_stroke_width: f32,
    /// Radius used to smooth sharp polyline bends in flowchart edges.
    pub edge_corner_radius: f32,
    /// Corner radius of the floating pill drawn behind edge labels.
    pub edge_label_corner_radius: f32,
    /// Border color of the floating pill behind edge labels.
    pub edge_label_stroke_color: String,
    /// Corner radius for subgraph (cluster) backgrounds.
    pub subgraph_corner_radius: f32,
    /// Optional dashed border style for subgraphs. Empty means solid.
    pub subgraph_dasharray: String,
    /// Muted color for subgraph headers.
    pub subgraph_label_color: String,
    /// When false, subgraph headers are left-aligned instead of centered.
    pub subgraph_label_centered: bool,
    /// Horizontal inset of left-aligned subgraph headers.
    pub subgraph_label_padding_x: f32,
}

impl Theme {
    /// Reset the styling knobs introduced for the default aesthetic to the
    /// renderer's historical values. Used by the classic presets so adding new
    /// defaults never changes their appearance.
    fn with_legacy_flowchart_style(mut self, edge_label_stroke_color: &str) -> Self {
        self.font_weight = 400;
        self.node_corner_radius = 3.0;
        self.node_stroke_width = 1.0;
        self.node_shadow = false;
        self.edge_stroke_width = 2.0;
        self.sequence_stroke_width = 1.5;
        self.edge_corner_radius = 10.0;
        self.edge_label_corner_radius = 2.0;
        self.edge_label_stroke_color = edge_label_stroke_color.to_string();
        self.subgraph_corner_radius = 10.0;
        self.subgraph_dasharray.clear();
        self.subgraph_label_color = self.primary_text_color.clone();
        self.subgraph_label_centered = true;
        self.subgraph_label_padding_x = 12.0;
        self
    }
}

impl Theme {
    pub fn mermaid_default() -> Self {
        let primary_color = "#ECECFF".to_string();
        let secondary_color = "#FFFFDE".to_string();
        // mermaid-js theme-default.js: tertiaryColor = adjust(primaryColor, { h: -160 })
        let tertiary_color = adjust_color(&primary_color, -160.0, 0.0, 0.0);
        // mermaid-js `classic.ts`: the theme's own series list, from its base colours.
        let series_color_array = classic_series(&primary_color, &secondary_color, &tertiary_color);
        Self {
            font_family: "'trebuchet ms', verdana, arial, \"DejaVu Sans\", \"Liberation Sans\", sans-serif, \"Noto Color Emoji\", \"Apple Color Emoji\", \"Segoe UI Emoji\"".to_string(),
            font_size: 16.0,
            primary_color,
            primary_text_color: "#333333".to_string(),
            primary_border_color: "#7B88A8".to_string(),
            line_color: "#2F3B4D".to_string(),
            secondary_color,
            tertiary_color,
            edge_label_background: "rgba(248,250,252, 0.92)".to_string(),
            cluster_background: "#FFFFDE".to_string(),
            cluster_border: "#AAAA33".to_string(),
            background: "#FFFFFF".to_string(),
            sequence_actor_fill: "#EAEAEA".to_string(),
            sequence_actor_border: "#666666".to_string(),
            sequence_actor_line: "#999999".to_string(),
            sequence_note_fill: "#FFF5AD".to_string(),
            sequence_note_border: "#AAAA33".to_string(),
            sequence_activation_fill: "#F4F4F4".to_string(),
            sequence_activation_border: "#666666".to_string(),
            text_color: MERMAID_TEXT_COLOR.to_string(),
            git_colors: strings(&MERMAID_GIT_COLORS),
            git_inv_colors: strings(&MERMAID_GIT_INV_COLORS),
            git_branch_label_colors: strings(&MERMAID_GIT_BRANCH_LABEL_COLORS),
            git_commit_label_color: MERMAID_GIT_COMMIT_LABEL_COLOR.to_string(),
            git_commit_label_background: MERMAID_GIT_COMMIT_LABEL_BG.to_string(),
            git_tag_label_color: MERMAID_GIT_TAG_LABEL_COLOR.to_string(),
            git_tag_label_background: MERMAID_GIT_TAG_LABEL_BG.to_string(),
            git_tag_label_border: MERMAID_GIT_TAG_LABEL_BORDER.to_string(),
            pie_colors: Vec::new(),
            // mermaid-js `classic.ts`: fixed `cScale`/`cScaleInv`, label ink in
            // slots 0 and 3 inverted, and no per-subgraph colour palette.
            border_color_array: Vec::new(),
            bkg_color_array: Vec::new(),
            c_scale: strings(&CLASSIC_C_SCALE),
            c_scale_inv: strings(&CLASSIC_C_SCALE_INV),
            c_scale_label: (0..PALETTE_SLOTS)
                .map(|i| {
                    if i == 0 || i == 3 { "#ffffff" } else { "#000000" }.to_string()
                })
                .collect(),
            series_color_array,
            plot_color_array: strings(&CLASSIC_PLOT),
            pie_stroke_colors: Vec::new(),
            pie_fill_mix: 100.0,
            pie_title_text_size: 25.0,
            pie_title_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_stroke_color: "#000000".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 2.0,
            pie_outer_stroke_color: "#000000".to_string(),
            pie_opacity: 0.7,
            ..Theme::default()
        }
        .with_legacy_flowchart_style("#7B88A8")
    }
}

impl Default for Theme {
    /// Default theme: crisp white nodes, slate borders/text, monospace
    /// typography, soft shadows, rounded connectors, and floating edge-label
    /// pills. Used by `Config`, `RenderOptions`, and the `default` preset.
    fn default() -> Self {
        let primary_color = "#FFFFFF".to_string();
        let secondary_color = "#F1F5F9".to_string();
        let tertiary_color = "#F8FAFC".to_string();
        // The item colours follow mermaid-js's `default` (the `indigo` family):
        // Tailwind-400 outlines, Tailwind-50 fills and the Tailwind-300 scale.
        // (The old flat slate list lived here; the series palette replaces it.)
        Self {
            // `.SF NS Mono` is macOS's system monospace and ships a real
            // Medium face, unlike Menlo/Andale Mono. Without it, weight 500
            // resolves to Regular on macOS and the increase is invisible.
            font_family: "\"JetBrains Mono\", \".SF NS Mono\", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace".to_string(),
            font_size: 14.0,
            font_weight: 500,
            primary_color,
            primary_text_color: "#1E293B".to_string(),
            primary_border_color: "#CBD5E1".to_string(),
            line_color: "#64748B".to_string(),
            secondary_color,
            tertiary_color,
            edge_label_background: "#FFFFFF".to_string(),
            cluster_background: "#F8FAFC".to_string(),
            cluster_border: "#E2E8F0".to_string(),
            background: "#FFFFFF".to_string(),
            sequence_actor_fill: "#F8FAFC".to_string(),
            sequence_actor_border: "#CBD5E1".to_string(),
            sequence_actor_line: "#94A3B8".to_string(),
            sequence_note_fill: "#F8FAFC".to_string(),
            sequence_note_border: "#E2E8F0".to_string(),
            sequence_activation_fill: "#F1F5F9".to_string(),
            sequence_activation_border: "#CBD5E1".to_string(),
            text_color: "#1E293B".to_string(),
            git_commit_label_color: MERMAID_GIT_COMMIT_LABEL_COLOR.to_string(),
            git_commit_label_background: MERMAID_GIT_COMMIT_LABEL_BG.to_string(),
            git_tag_label_color: MERMAID_GIT_TAG_LABEL_COLOR.to_string(),
            git_tag_label_background: MERMAID_GIT_TAG_LABEL_BG.to_string(),
            git_tag_label_border: MERMAID_GIT_TAG_LABEL_BORDER.to_string(),
            pie_colors: Vec::new(),
            pie_title_text_size: 25.0,
            pie_title_text_color: "#1E293B".to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: "#1E293B".to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: "#1E293B".to_string(),
            pie_stroke_color: "#CBD5E1".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 1.5,
            pie_outer_stroke_color: "#E2E8F0".to_string(),
            pie_opacity: 1.0,
            pie_stroke_colors: indigo_pie_strokes(),
            pie_fill_mix: 50.0,
            node_corner_radius: 10.0,
            node_stroke_width: 1.5,
            node_shadow: true,
            node_shadow_color: "#0F172A".to_string(),
            node_shadow_opacity: 0.11,
            node_shadow_blur: 7.0,
            node_shadow_offset_y: 3.0,
            edge_stroke_width: 2.5,
            sequence_stroke_width: 2.5,
            edge_corner_radius: 10.0,
            edge_label_corner_radius: 12.0,
            edge_label_stroke_color: "#E2E8F0".to_string(),
            subgraph_corner_radius: 12.0,
            subgraph_dasharray: "4 3".to_string(),
            subgraph_label_color: "#64748B".to_string(),
            subgraph_label_centered: false,
            subgraph_label_padding_x: 14.0,
            // mermaid-js `default`/`redux-color`: the indigo family's item palettes.
            border_color_array: strings(&TAILWIND_400),
            bkg_color_array: strings(&TAILWIND_50),
            c_scale: strings(&TAILWIND_300),
            c_scale_inv: Vec::new(),
            c_scale_label: Vec::new(),
            series_color_array: indigo_series(),
            plot_color_array: indigo_plot(),
            git_colors: strings(&NEO_GIT),
            git_inv_colors: Vec::new(),
            git_branch_label_colors: Vec::new(),
        }
    }
}

impl Theme {
    pub fn modern() -> Self {
        let primary_color = "#F8FAFC".to_string();
        let secondary_color = "#E2E8F0".to_string();
        let tertiary_color = "#FFFFFF".to_string();
        Self {
            font_family: "Inter, ui-sans-serif, system-ui, -apple-system, \"Segoe UI\", \"DejaVu Sans\", \"Liberation Sans\", sans-serif, \"Noto Color Emoji\", \"Apple Color Emoji\", \"Segoe UI Emoji\""
                .to_string(),
            font_size: 14.0,
            primary_color,
            primary_text_color: "#0F172A".to_string(),
            primary_border_color: "#94A3B8".to_string(),
            line_color: "#64748B".to_string(),
            secondary_color,
            tertiary_color,
            edge_label_background: "#FFFFFF".to_string(),
            cluster_background: "#F1F5F9".to_string(),
            cluster_border: "#CBD5E1".to_string(),
            background: "#FFFFFF".to_string(),
            sequence_actor_fill: "#F8FAFC".to_string(),
            sequence_actor_border: "#94A3B8".to_string(),
            sequence_actor_line: "#64748B".to_string(),
            sequence_note_fill: "#FFF7ED".to_string(),
            sequence_note_border: "#FDBA74".to_string(),
            sequence_activation_fill: "#E2E8F0".to_string(),
            sequence_activation_border: "#94A3B8".to_string(),
            text_color: "#0F172A".to_string(),
            git_colors: strings(&NEO_GIT),
            git_inv_colors: Vec::new(),
            git_branch_label_colors: Vec::new(),
            git_commit_label_color: MERMAID_GIT_COMMIT_LABEL_COLOR.to_string(),
            git_commit_label_background: MERMAID_GIT_COMMIT_LABEL_BG.to_string(),
            git_tag_label_color: MERMAID_GIT_TAG_LABEL_COLOR.to_string(),
            git_tag_label_background: MERMAID_GIT_TAG_LABEL_BG.to_string(),
            git_tag_label_border: MERMAID_GIT_TAG_LABEL_BORDER.to_string(),
            pie_colors: Vec::new(),
            pie_title_text_size: 25.0,
            pie_title_text_color: "#0F172A".to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: "#0F172A".to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: "#0F172A".to_string(),
            pie_stroke_color: "#334155".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 1.5,
            pie_outer_stroke_color: "#E2E8F0".to_string(),
            pie_opacity: 1.0,
            pie_stroke_colors: indigo_pie_strokes(),
            pie_fill_mix: 50.0,
            // `modern` is mermaid-js's `default` theme here too: the indigo
            // family's Tailwind palettes (inherited from `Theme::default`).
            border_color_array: strings(&TAILWIND_400),
            bkg_color_array: strings(&TAILWIND_50),
            c_scale: strings(&TAILWIND_300),
            c_scale_inv: Vec::new(),
            c_scale_label: Vec::new(),
            series_color_array: indigo_series(),
            plot_color_array: indigo_plot(),
            ..Theme::default()
        }
        .with_legacy_flowchart_style("#94A3B8")
    }

    /// Mermaid `dark` theme, ported from mermaid-js `theme-dark.js`.
    /// Base colors: background #333, primaryColor #1f2020, with derived
    /// values precomputed (khroma lighten/invert/adjust equivalents).
    pub fn dark() -> Self {
        let primary_color = "#1f2020".to_string();
        // lighten(primary, 16)
        let secondary_color = "#474949".to_string();
        // adjust(primary, { h: -160 })
        let tertiary_color = "#201f1f".to_string();
        // theme-dark.js overrides cScale1..12 with a fixed dark palette and
        // maps pie1..pie12 straight onto it.
        let c_scale = strings(&DARK_C_SCALE);
        let git_colors = strings(&[
            // git0 = lighten(secondary, 20); git1..7 = lighten(cScale2.., 10-20)
            "#797d7d", "#a12273", "#6a8993", "#9b5c35", "#cc1212", "#65007b", "#cc7801", "#31a50e",
        ]);
        let git_inv_colors = strings(&[
            "#868282", "#5edd8c", "#95766c", "#64a3ca", "#33eded", "#9aff84", "#3387fe", "#ce5af1",
        ]);
        Self {
            font_family: "'trebuchet ms', verdana, arial, \"DejaVu Sans\", \"Liberation Sans\", sans-serif, \"Noto Color Emoji\", \"Apple Color Emoji\", \"Segoe UI Emoji\"".to_string(),
            font_size: 16.0,
            primary_color,
            // invert(primaryColor)
            primary_text_color: "#e0dfdf".to_string(),
            // invert(background)
            primary_border_color: "#cccccc".to_string(),
            // mainContrastColor
            line_color: "lightgrey".to_string(),
            secondary_color: secondary_color.clone(),
            tertiary_color,
            // lighten(labelBackground #181818, 25)
            edge_label_background: "#585858".to_string(),
            cluster_background: "#302f3d".to_string(),
            // border2 = rgba(255,255,255,0.25)
            cluster_border: "rgba(255, 255, 255, 0.25)".to_string(),
            background: "#333333".to_string(),
            sequence_actor_fill: "#1f2020".to_string(),
            sequence_actor_border: "#cccccc".to_string(),
            sequence_actor_line: "#cccccc".to_string(),
            // noteBkgColor = secondBkg
            sequence_note_fill: secondary_color.clone(),
            // mkBorder(secondaryColor, dark)
            sequence_note_border: "#626262".to_string(),
            sequence_activation_fill: secondary_color,
            sequence_activation_border: "#cccccc".to_string(),
            text_color: "#ccc".to_string(),
            git_colors,
            git_inv_colors,
            git_branch_label_colors: strings(&[
                "#2c2c2c", "lightgrey", "lightgrey", "#2c2c2c", "lightgrey", "lightgrey",
                "lightgrey", "lightgrey",
            ]),
            // invert(secondaryColor)
            git_commit_label_color: "#b8b6b6".to_string(),
            git_commit_label_background: "#474949".to_string(),
            // tagLabelColor = primaryTextColor, background = primaryColor
            git_tag_label_color: "#e0dfdf".to_string(),
            git_tag_label_background: "#1f2020".to_string(),
            git_tag_label_border: "#cccccc".to_string(),
            pie_colors: Vec::new(),
            // mermaid-js `dark`: the fixed dark scale, no per-subgraph palette.
            border_color_array: Vec::new(),
            bkg_color_array: Vec::new(),
            c_scale,
            c_scale_inv: Vec::new(),
            c_scale_label: Vec::new(),
            series_color_array: strings(&DARK_C_SCALE),
            plot_color_array: strings(&CLASSIC_PLOT),
            pie_stroke_colors: Vec::new(),
            pie_fill_mix: 100.0,
            pie_title_text_size: 25.0,
            pie_title_text_color: "lightgrey".to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: "#ccc".to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: "lightgrey".to_string(),
            pie_stroke_color: "#000000".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 2.0,
            pie_outer_stroke_color: "#000000".to_string(),
            pie_opacity: 0.7,
            ..Theme::default()
        }
        .with_legacy_flowchart_style("#cccccc")
    }

    /// Mermaid `forest` theme, ported from mermaid-js `theme-forest.js`.
    /// Base colors: primaryColor #cde498, secondaryColor #cdffb2.
    pub fn forest() -> Self {
        let primary_color = "#cde498".to_string();
        let secondary_color = "#cdffb2".to_string();
        // lighten(primary, 10)
        let tertiary_color = "#e1efc0".to_string();
        // theme-forest.js pie1..pie12 derivation (adjust h/l on base colors).
        let pie_colors = strings(&[
            "#cde498", "#cdffb2", "#e1efc0", "#8cb42f", "#6aff19", "#33b52e", "#70d990", "#d99070",
            "#98cde4", "#1a6330", "#63301a", "#1a4d63",
        ]);
        // git0..7 = darken(adjusted primary/secondary/tertiary, 25)
        let git_colors = strings(&[
            "#9bc834", "#7aff33", "#b1d55a", "#c8ab34", "#c86134", "#c83452", "#34c861", "#349bc8",
        ]);
        let git_inv_colors = strings(&[
            "#6437cb", "#8500cc", "#4e2aa5", "#3754cb", "#379ecb", "#37cbad", "#cb379e", "#cb6437",
        ]);
        Self {
            font_family: "'trebuchet ms', verdana, arial, \"DejaVu Sans\", \"Liberation Sans\", sans-serif, \"Noto Color Emoji\", \"Apple Color Emoji\", \"Segoe UI Emoji\"".to_string(),
            font_size: 16.0,
            primary_color: primary_color.clone(),
            // invert(primaryColor)
            primary_text_color: "#321b67".to_string(),
            // border1
            primary_border_color: "#13540c".to_string(),
            line_color: "green".to_string(),
            secondary_color,
            tertiary_color,
            edge_label_background: "#e8e8e8".to_string(),
            // clusterBkg = secondBkg
            cluster_background: "#cdffb2".to_string(),
            // border2
            cluster_border: "#6eaa49".to_string(),
            background: "#ffffff".to_string(),
            sequence_actor_fill: primary_color,
            // darken(mainBkg, 20)
            sequence_actor_border: "#a6cf47".to_string(),
            sequence_actor_line: "#a6cf47".to_string(),
            sequence_note_fill: "#fff5ad".to_string(),
            sequence_note_border: "#6eaa49".to_string(),
            sequence_activation_fill: "#f4f4f4".to_string(),
            sequence_activation_border: "#666666".to_string(),
            text_color: MERMAID_TEXT_COLOR.to_string(),
            git_colors,
            git_inv_colors,
            git_branch_label_colors: strings(&[
                "black", "black", "black", "black", "black", "black", "black", "black",
            ]),
            // invert(secondaryColor)
            git_commit_label_color: "#32004d".to_string(),
            git_commit_label_background: "#cdffb2".to_string(),
            // invert(primaryColor), primaryColor, mkBorder(primary)
            git_tag_label_color: "#321b67".to_string(),
            git_tag_label_background: "#cde498".to_string(),
            git_tag_label_border: "#abb594".to_string(),
            pie_colors: Vec::new(),
            // The forest scale is its own pie palette; no per-subgraph palette.
            border_color_array: Vec::new(),
            bkg_color_array: Vec::new(),
            c_scale: pie_colors.clone(),
            c_scale_inv: Vec::new(),
            c_scale_label: Vec::new(),
            series_color_array: pie_colors,
            plot_color_array: strings(&CLASSIC_PLOT),
            pie_stroke_colors: Vec::new(),
            pie_fill_mix: 100.0,
            pie_title_text_size: 25.0,
            pie_title_text_color: "black".to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: "black".to_string(),
            pie_stroke_color: "#000000".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 2.0,
            pie_outer_stroke_color: "#000000".to_string(),
            pie_opacity: 0.7,
            ..Theme::default()
        }
        .with_legacy_flowchart_style("#13540c")
    }

    /// Mermaid `neutral` theme, ported from mermaid-js `theme-neutral.js`.
    /// Greyscale palette suited for black-and-white printing.
    pub fn neutral() -> Self {
        let primary_color = "#eeeeee".to_string();
        // lighten(contrast #707070, 55)
        let secondary_color = "#fcfcfc".to_string();
        // adjust(primary, { h: -160 }) — grey, hue shift is a no-op
        let tertiary_color = "#eeeeee".to_string();
        // theme-neutral.js maps pie1..pie11 onto its fixed grey cScale1..11
        // and wraps pie12 back to cScale0 (#555).
        let pie_colors = strings(&[
            "#f4f4f4", "#555555", "#bbbbbb", "#777777", "#999999", "#dddddd", "#ffffff", "#dddddd",
            "#bbbbbb", "#999999", "#777777", "#555555",
        ]);
        // git0 = darken(pie1, 25), git1..7 = pie2..8
        let git_colors = strings(&[
            "#b4b4b4", "#555555", "#bbbbbb", "#777777", "#999999", "#dddddd", "#ffffff", "#dddddd",
        ]);
        let git_inv_colors = strings(&[
            "#4b4b4b", "#aaaaaa", "#444444", "#888888", "#666666", "#222222", "#000000", "#222222",
        ]);
        Self {
            font_family: "'trebuchet ms', verdana, arial, \"DejaVu Sans\", \"Liberation Sans\", sans-serif, \"Noto Color Emoji\", \"Apple Color Emoji\", \"Segoe UI Emoji\"".to_string(),
            font_size: 16.0,
            primary_color: primary_color.clone(),
            // invert(primaryColor)
            primary_text_color: "#111111".to_string(),
            // mkBorder(primaryColor)
            primary_border_color: "#d4d4d4".to_string(),
            line_color: "#666666".to_string(),
            secondary_color: secondary_color.clone(),
            tertiary_color,
            edge_label_background: "white".to_string(),
            // clusterBkg = secondBkg = lighten(contrast, 55)
            cluster_background: "#fcfcfc".to_string(),
            // border2 = contrast
            cluster_border: "#707070".to_string(),
            background: "#ffffff".to_string(),
            sequence_actor_fill: primary_color,
            // lighten(border1 #999, 23)
            sequence_actor_border: "#d4d4d4".to_string(),
            sequence_actor_line: "#d4d4d4".to_string(),
            // note = #ffa in the source, but sequence notes render as #666/#fff
            sequence_note_fill: "#666666".to_string(),
            sequence_note_border: "#999999".to_string(),
            sequence_activation_fill: "#f4f4f4".to_string(),
            sequence_activation_border: "#666666".to_string(),
            text_color: MERMAID_TEXT_COLOR.to_string(),
            git_colors,
            git_inv_colors,
            git_branch_label_colors: strings(&[
                "black", "white", "black", "white", "black", "black", "black", "black",
            ]),
            // invert(secondaryColor)
            git_commit_label_color: "#030303".to_string(),
            git_commit_label_background: "#fcfcfc".to_string(),
            git_tag_label_color: "#111111".to_string(),
            git_tag_label_background: "#eeeeee".to_string(),
            git_tag_label_border: "#d4d4d4".to_string(),
            pie_colors: Vec::new(),
            // The neutral grey scale is its pie palette; no per-subgraph palette.
            border_color_array: Vec::new(),
            bkg_color_array: Vec::new(),
            c_scale: pie_colors.clone(),
            c_scale_inv: Vec::new(),
            c_scale_label: Vec::new(),
            series_color_array: pie_colors,
            plot_color_array: strings(&CLASSIC_PLOT),
            pie_stroke_colors: Vec::new(),
            pie_fill_mix: 100.0,
            pie_title_text_size: 25.0,
            // taskTextDarkColor = text = #333
            pie_title_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_section_text_size: 17.0,
            pie_section_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_legend_text_size: 17.0,
            pie_legend_text_color: MERMAID_TEXT_COLOR.to_string(),
            pie_stroke_color: "#000000".to_string(),
            pie_stroke_width: 2.0,
            pie_outer_stroke_width: 2.0,
            pie_outer_stroke_color: "#000000".to_string(),
            pie_opacity: 0.7,
            ..Theme::default()
        }
        .with_legacy_flowchart_style("#d4d4d4")
    }

    /// Resolve a named built-in theme preset. Accepted names match the
    /// mermaid `theme` values plus this renderer's own presets.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "default" => Some(Self::default()),
            "modern" => Some(Self::modern()),
            "base" | "mermaid" => Some(Self::mermaid_default()),
            "dark" => Some(Self::dark()),
            "forest" => Some(Self::forest()),
            "neutral" => Some(Self::neutral()),
            _ => None,
        }
    }
}

/// Derive the 12-color pie palette the same way mermaid-js `theme-default.js`
/// derives `pie1..pie12` from the base colors. Unlike the previous
/// implementation this never yields duplicate slice colors when the tertiary
/// color equals the primary color (issue #69: "Dogs" and "Rats" rendered with
/// the same fill).
/// One palette slot's paints: mermaid-js's `color-<n>` (`paletteSlots`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotPaint {
    /// The slot index the item landed in (`order % borderColorArray.len()`).
    pub slot: usize,
    /// `color-N`: the slot id mermaid-js writes as `data-color-id`.
    pub color_id: String,
    pub fill: String,
    pub stroke: String,
    /// Contrast-aware ink for text painted on `fill`.
    pub ink: String,
}

/// One `cScale` slot: its fill, its `cScalePeer` (10% darker, the treemap section
/// outline), its inverse and its label ink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleSlot {
    pub slot: usize,
    pub color_id: String,
    pub fill: String,
    pub peer: String,
    pub inv: String,
    pub ink: String,
}

/// v12's hue steps from the primary colour for slots 3–11 (mermaid-js `HUE_STEPS`).
const HUE_STEPS: [f32; 9] = [30.0, 60.0, 90.0, 120.0, 150.0, 210.0, 270.0, 300.0, 330.0];

/// mermaid-js `hueSources`: the primary, secondary and tertiary colours, then the
/// primary turned by each hue step; slot 8 (210°) is also lightened by 100%, which
/// keeps its hue.
fn hue_sources(primary: &str, secondary: &str, tertiary: &str) -> Vec<String> {
    let mut out = vec![
        primary.to_string(),
        secondary.to_string(),
        tertiary.to_string(),
    ];
    for step in HUE_STEPS {
        let turned = shift_hsl(primary, step, 0.0).unwrap_or_else(|| primary.to_string());
        if step == 210.0 {
            out.push(shift_hsl(&turned, 0.0, 100.0).unwrap_or(turned));
        } else {
            out.push(turned);
        }
    }
    out
}

/// mermaid-js `gitSources`: the primary, secondary and tertiary colours, then the
/// primary turned by −30, −60, −90, 60 and 120 degrees.
fn git_sources(primary: &str, secondary: &str, tertiary: &str) -> Vec<String> {
    let mut out = vec![
        primary.to_string(),
        secondary.to_string(),
        tertiary.to_string(),
    ];
    for step in [-30.0, -60.0, -90.0, 60.0, 120.0] {
        out.push(shift_hsl(primary, step, 0.0).unwrap_or_else(|| primary.to_string()));
    }
    out
}

/// mermaid-js `BASE_SERIES`: the twelve series colours (the three base colours, their
/// darkened variants and hue turns) and then the eight shared tints.
fn base_series(primary: &str, secondary: &str, tertiary: &str) -> Vec<String> {
    let turn = |c: &str, dh: f32, dl: f32| shift_hsl(c, dh, dl).unwrap_or_else(|| c.to_string());
    vec![
        primary.to_string(),
        secondary.to_string(),
        tertiary.to_string(),
        turn(primary, 0.0, -10.0),
        turn(secondary, 0.0, -10.0),
        turn(tertiary, 0.0, -10.0),
        turn(&turn(primary, 60.0, 0.0), 0.0, -10.0),
        turn(&turn(primary, -60.0, 0.0), 0.0, -10.0),
        turn(primary, 120.0, 0.0),
        turn(&turn(primary, 60.0, 0.0), 0.0, -20.0),
        turn(&turn(primary, -60.0, 0.0), 0.0, -20.0),
        turn(&turn(primary, 120.0, 0.0), 0.0, -10.0),
        // SERIES_TINTS: the seed pair and their ±64° and 128° turns.
        primary.to_string(),
        secondary.to_string(),
        turn(primary, 64.0, 0.0),
        turn(secondary, 64.0, 0.0),
        turn(primary, -64.0, 0.0),
        turn(secondary, -64.0, 0.0),
        turn(primary, 128.0, 0.0),
        turn(secondary, 128.0, 0.0),
    ]
}

impl Theme {
    /// The theme's label ink (`scaleLabelColor` in mermaid-js: `primaryTextColor`).
    pub fn label_ink(&self) -> &str {
        &self.primary_text_color
    }

    /// Contrast-aware ink for text painted on `fill`: the theme's label ink while it
    /// reaches WCAG AA (4.5:1) on the fill, else black or white, whichever reads
    /// better (mermaid-js `contrast(fill, scaleLabelColor, #000000)`).
    pub fn ink_for(&self, fill: &str) -> String {
        self.ink_for_with(fill, self.label_ink())
    }

    /// [`Theme::ink_for`] with an explicit preferred ink.
    pub fn ink_for_with(&self, fill: &str, preferred: &str) -> String {
        if let Some(ratio) = contrast_ratio(preferred, fill)
            && ratio >= AA_TEXT_CONTRAST
        {
            return preferred.to_string();
        }
        best_mono_ink(fill).unwrap_or(preferred).to_string()
    }

    /// The `order`-th item's palette slot: `order % borderColorArray.len()`, the fill
    /// from `bkgColorArray` (`slotTint`: a tint of the outline on the page when the
    /// theme carries no pale fills). `None` when the theme has no per-item palette.
    pub fn slot_paint(&self, order: usize) -> Option<SlotPaint> {
        if self.border_color_array.is_empty() {
            return None;
        }
        let slot = order % self.border_color_array.len();
        let stroke = self.border_color_array[slot].clone();
        let fill = match self.bkg_color_array.len() {
            0 => tint_of(&self.background, &stroke, 0.16).unwrap_or_else(|| stroke.clone()),
            len => self.bkg_color_array[order % len].clone(),
        };
        let ink = self.ink_for(&fill);
        Some(SlotPaint {
            slot,
            color_id: format!("color-{slot}"),
            fill,
            stroke,
            ink,
        })
    }

    /// `borderColorArray`: the 12-slot outline palette (empty: no per-item colours).
    pub fn border_palette(&self) -> Vec<String> {
        self.border_color_array.clone()
    }

    /// `bkgColorArray`: the 12-slot pale fill palette.
    pub fn bkg_palette(&self) -> Vec<String> {
        self.bkg_color_array.clone()
    }

    /// `cScale`: as authored, else mermaid-js's `hueSources` darkened by 25 points of
    /// lightness (`darkenedScale`) over the theme's own base colours.
    pub fn c_scale_palette(&self) -> Vec<String> {
        if !self.c_scale.is_empty() {
            return self.c_scale.clone();
        }
        hue_sources(
            &self.primary_color,
            &self.secondary_color,
            &self.tertiary_color,
        )
        .iter()
        .map(|c| shift_hsl(c, 0.0, -25.0).unwrap_or_else(|| c.clone()))
        .collect()
    }

    /// `cScaleInv`: as authored, else the RGB inverse of `cScale`.
    pub fn c_scale_inv_palette(&self) -> Vec<String> {
        if !self.c_scale_inv.is_empty() {
            return self.c_scale_inv.clone();
        }
        self.c_scale_palette()
            .iter()
            .map(|c| invert_color(c).unwrap_or_else(|| c.clone()))
            .collect()
    }

    /// `cScaleLabel`: as authored, else contrast ink per `cScale` slot.
    pub fn c_scale_label_palette(&self) -> Vec<String> {
        if !self.c_scale_label.is_empty() {
            return self.c_scale_label.clone();
        }
        self.c_scale_palette()
            .iter()
            .map(|c| self.ink_for(c))
            .collect()
    }

    /// The `order`-th `cScale` slot and everything derived from it: `cScalePeer` (the
    /// slot darkened by 10 points, the treemap section outline), `cScaleInv` and the
    /// slot's label ink.
    pub fn scale_slot(&self, order: usize) -> ScaleSlot {
        let scale = self.c_scale_palette();
        let inv = self.c_scale_inv_palette();
        let label = self.c_scale_label_palette();
        let slot = order % scale.len();
        let fill = scale[slot].clone();
        let peer = shift_hsl(&fill, 0.0, -10.0).unwrap_or_else(|| fill.clone());
        let ink = match label.get(slot) {
            Some(ink) => ink.clone(),
            None => self.ink_for(&fill),
        };
        ScaleSlot {
            slot,
            color_id: format!("color-{slot}"),
            fill,
            peer,
            inv: inv
                .get(slot)
                .cloned()
                .unwrap_or_else(|| invert_color(&scale[slot]).unwrap_or_default()),
            ink,
        }
    }

    /// `seriesColorArray`: as authored, else mermaid-js `BASE_SERIES` over the base
    /// colours.
    pub fn series_palette(&self) -> Vec<String> {
        if !self.series_color_array.is_empty() {
            return self.series_color_array.clone();
        }
        base_series(
            &self.primary_color,
            &self.secondary_color,
            &self.tertiary_color,
        )
    }

    /// `plotColorArray`: as authored, else mermaid-js `BASE_PLOT`.
    pub fn plot_palette(&self) -> Vec<String> {
        if self.plot_color_array.is_empty() {
            strings(&BASE_PLOT)
        } else {
            self.plot_color_array.clone()
        }
    }

    /// `git0`–`git7`: as authored, else `gitSources` over the base colours darkened by
    /// 25 points of lightness.
    pub fn git_palette(&self) -> Vec<String> {
        if !self.git_colors.is_empty() {
            return self.git_colors.clone();
        }
        git_sources(
            &self.primary_color,
            &self.secondary_color,
            &self.tertiary_color,
        )
        .iter()
        .map(|c| shift_hsl(c, 0.0, -25.0).unwrap_or_else(|| c.clone()))
        .collect()
    }

    /// `gitInv0`–`gitInv7`: as authored, else the inverse of `git`.
    pub fn git_inv_palette(&self) -> Vec<String> {
        if !self.git_inv_colors.is_empty() {
            return self.git_inv_colors.clone();
        }
        self.git_palette()
            .iter()
            .map(|c| invert_color(c).unwrap_or_else(|| c.clone()))
            .collect()
    }

    /// `gitBranchLabel0`–`gitBranchLabel7`: as authored, else contrast ink per branch.
    pub fn git_branch_label_palette(&self) -> Vec<String> {
        if !self.git_branch_label_colors.is_empty() {
            return self.git_branch_label_colors.clone();
        }
        self.git_palette().iter().map(|c| self.ink_for(c)).collect()
    }

    /// The pie slice colours: an authored `pie<n>` where set, else the series palette
    /// (mermaid-js `pie<n> ||= seriesColorArray[n - 1]`).
    pub fn pie_palette(&self) -> Vec<String> {
        let series = self.series_palette();
        let len = series.len().max(self.pie_colors.len()).max(1);
        (0..len)
            .map(|i| match self.pie_colors.get(i) {
                Some(color) => color.clone(),
                None => series[i % series.len().max(1)].clone(),
            })
            .collect()
    }

    /// The fill and slice outline of the pie slice at `index`.
    ///
    /// The `indigo` family outlines each slot in its strong colour (`pieStroke<n>`,
    /// the border palette's slot) and mixes that colour into the page for the fill
    /// (`pie<n> = mix(background, <strong>, 50%)`); the other themes draw the series
    /// colour as given and keep the background-coloured slice stroke.
    pub fn pie_slice_paint(&self, index: usize) -> (String, Option<String>) {
        let authored = self.pie_colors.get(index);
        let strong = if self.pie_stroke_colors.is_empty() {
            None
        } else {
            Some(self.pie_stroke_colors[index % self.pie_stroke_colors.len()].clone())
        };
        let base = match (authored, strong.as_ref()) {
            (Some(color), _) => color.clone(),
            (None, Some(color)) => color.clone(),
            (None, None) => {
                let series = self.series_palette();
                series[index % series.len().max(1)].clone()
            }
        };
        let fill = if authored.is_none() && self.pie_fill_mix < 100.0 {
            // `mix(background, <strong>, 50%)`: half the strong colour in the page.
            tint_of(&self.background, &base, self.pie_fill_mix / 100.0).unwrap_or(base)
        } else {
            base
        };
        (fill, strong)
    }

    /// Materialise every palette the theme leaves derived, so the fields read back
    /// what the renderers use.
    pub fn derive_palettes(&mut self) {
        if self.c_scale.is_empty() {
            self.c_scale = self.c_scale_palette();
        }
        if self.c_scale_inv.is_empty() {
            self.c_scale_inv = self.c_scale_inv_palette();
        }
        if self.c_scale_label.is_empty() {
            self.c_scale_label = self.c_scale_label_palette();
        }
        if self.series_color_array.is_empty() {
            self.series_color_array = self.series_palette();
        }
        if self.plot_color_array.is_empty() {
            self.plot_color_array = self.plot_palette();
        }
        if self.git_colors.is_empty() {
            self.git_colors = self.git_palette();
        }
        if self.git_inv_colors.is_empty() {
            self.git_inv_colors = self.git_inv_palette();
        }
        if self.git_branch_label_colors.is_empty() {
            self.git_branch_label_colors = self.git_branch_label_palette();
        }
    }

    /// A theme described by its base colours alone: the palettes mermaid-js's `base`
    /// theme derives (`hueSources`/`darkenedScale` for `cScale`, `BASE_SERIES`, the
    /// `gitSources` palettes) are filled in from them.
    pub fn from_base_colors(primary: &str, secondary: &str, tertiary: &str) -> Self {
        let mut theme = Theme::default();
        theme.primary_color = primary.to_string();
        theme.secondary_color = secondary.to_string();
        theme.tertiary_color = tertiary.to_string();
        theme.border_color_array.clear();
        theme.bkg_color_array.clear();
        theme.c_scale.clear();
        theme.c_scale_inv.clear();
        theme.c_scale_label.clear();
        theme.series_color_array.clear();
        theme.plot_color_array.clear();
        theme.git_colors.clear();
        theme.git_inv_colors.clear();
        theme.git_branch_label_colors.clear();
        theme.pie_stroke_colors.clear();
        theme.pie_fill_mix = 100.0;
        theme.derive_palettes();
        theme
    }
}

/// Materialise a fixed colour list as palette entries.
fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|value| value.to_string()).collect()
}

/// `seriesColorArray` of the `indigo` family: `pie<i+1> ||= cScale<i>` then the
/// Tailwind-50 series tints (mermaid-js `redux-color`).
fn indigo_series() -> Vec<String> {
    let mut out = strings(&TAILWIND_300);
    out.extend(TAILWIND_50[..8].iter().map(|value| value.to_string()));
    out
}

/// `plotColorArray` of the `default` theme: a soft indigo, then the item colours from
/// their orange on (`borderColorArray[(i + 2) % 12]`).
fn indigo_plot() -> Vec<String> {
    let mut out = vec!["#c9cbf5".to_string()];
    for i in 0..PALETTE_SLOTS {
        out.push(TAILWIND_400[(i + 2) % PALETTE_SLOTS].to_string());
    }
    out
}

/// `pieStroke<n>` of the `indigo` family: the border palette's slot, except slot 3,
/// which takes Tailwind purple-400 so the slice keeps `cScale3`'s hue.
fn indigo_pie_strokes() -> Vec<String> {
    (0..PALETTE_SLOTS)
        .map(|i| {
            if i == 3 {
                "#c084fc".to_string()
            } else {
                TAILWIND_400[i].to_string()
            }
        })
        .collect()
}

/// `seriesColorArray` of the classic theme: the 12 pie colours plus the shared tints.
fn classic_series(primary: &str, secondary: &str, tertiary: &str) -> Vec<String> {
    let mut out: Vec<String> = default_pie_colors(primary, secondary, tertiary).to_vec();
    out.extend([
        primary.to_string(),
        secondary.to_string(),
        adjust_color(primary, 64.0, 0.0, 0.0),
        adjust_color(secondary, 64.0, 0.0, 0.0),
        adjust_color(primary, -64.0, 0.0, 0.0),
        adjust_color(secondary, -64.0, 0.0, 0.0),
        adjust_color(primary, 128.0, 0.0, 0.0),
        adjust_color(secondary, 128.0, 0.0, 0.0),
    ]);
    out
}

fn default_pie_colors(primary: &str, secondary: &str, tertiary: &str) -> [String; 12] {
    [
        primary.to_string(),
        secondary.to_string(),
        adjust_color(tertiary, 0.0, 0.0, -40.0),
        adjust_color(primary, 0.0, 0.0, -10.0),
        adjust_color(secondary, 0.0, 0.0, -30.0),
        adjust_color(tertiary, 0.0, 0.0, -20.0),
        adjust_color(primary, 60.0, 0.0, -20.0),
        adjust_color(primary, -60.0, 0.0, -40.0),
        adjust_color(primary, 120.0, 0.0, -40.0),
        adjust_color(primary, 60.0, 0.0, -40.0),
        adjust_color(primary, -90.0, 0.0, -40.0),
        adjust_color(primary, 120.0, 0.0, -30.0),
    ]
}

pub(crate) fn adjust_color(color: &str, delta_h: f32, delta_s: f32, delta_l: f32) -> String {
    let Some((h, s, l)) = parse_color_to_hsl(color) else {
        return color.to_string();
    };
    let mut h = h + delta_h;
    if h < 0.0 {
        h = (h % 360.0) + 360.0;
    } else if h >= 360.0 {
        h %= 360.0;
    }
    let s = (s + delta_s).clamp(0.0, 100.0);
    let l = (l + delta_l).clamp(0.0, 100.0);
    format!("hsl({:.10}, {:.10}%, {:.10}%)", h, s, l)
}

pub(crate) fn parse_color_to_hsl(color: &str) -> Option<(f32, f32, f32)> {
    let color = color.trim();
    if let Some(hsl) = parse_hsl(color) {
        return Some(hsl);
    }
    let rgb = parse_hex(color)?;
    Some(rgb_to_hsl(rgb.0, rgb.1, rgb.2))
}

// ---------------------------------------------------------------------------
// Colour maths
//
// Mirrors mermaid-js `packages/core/src/theme/color.ts`: the derivations that
// make a theme's palettes follow its base colours, plus the WCAG contrast that
// picks label ink. Channels are sRGB 0–255 and alpha 0–1, as there.
// ---------------------------------------------------------------------------

/// sRGB channels 0–255 and alpha 0–1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub fn opaque(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

/// A CSS colour as channels: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()`,
/// `hsl()`/`hsla()` and the named colours the built-in themes use.
///
/// `None` for anything else (`none`, an unknown name), so callers can fall back
/// exactly as they did before.
pub fn parse_color(value: &str) -> Option<Rgba> {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    if let Some(hex) = lower.strip_prefix('#') {
        let digits: String = if hex.len() == 3 || hex.len() == 4 {
            hex.chars().flat_map(|c| [c, c]).collect()
        } else if hex.len() == 6 || hex.len() == 8 {
            hex.to_string()
        } else {
            return None;
        };
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |i: usize| u8::from_str_radix(&digits[2 * i..2 * i + 2], 16).ok();
        let (r, g, b) = (channel(0)? as f32, channel(1)? as f32, channel(2)? as f32);
        let a = if digits.len() == 8 {
            channel(3)? as f32 / 255.0
        } else {
            1.0
        };
        return Some(Rgba { r, g, b, a });
    }
    if let Some(rgb) = named_color(&lower) {
        return Some(rgb);
    }
    let open = lower.find('(')?;
    let close = lower.rfind(')')?;
    let prefix = lower[..open].trim();
    let body = &lower[open + 1..close];
    // CSS Color 4 allows both `a, b, c` and `a b c / alpha`.
    let (main, alpha) = match body.split_once('/') {
        Some((main, alpha)) => (main, Some(alpha)),
        None => (body, None),
    };
    let mut parts: Vec<&str> = if main.contains(',') {
        main.split(',').map(str::trim).collect()
    } else {
        main.split_whitespace().collect()
    };
    if parts.len() == 4 && alpha.is_none() {
        let a = parts.pop().unwrap();
        parts.push("");
        return parse_color_channels(prefix, &parts[..3], Some(a));
    }
    if parts.len() != 3 {
        return None;
    }
    parse_color_channels(prefix, &parts, alpha.map(str::trim))
}

fn parse_color_channels(prefix: &str, parts: &[&str], alpha: Option<&str>) -> Option<Rgba> {
    let number = |raw: &str, percent_full: f32| -> Option<f32> {
        let raw = raw.trim();
        if let Some(pct) = raw.strip_suffix('%') {
            Some(pct.trim().parse::<f32>().ok()? / 100.0 * percent_full)
        } else {
            Some(raw.parse::<f32>().ok()?.clamp(0.0, percent_full))
        }
    };
    let a = match alpha {
        Some(raw) => number(raw, 1.0)?.clamp(0.0, 1.0),
        None => 1.0,
    };
    match prefix {
        "rgb" | "rgba" => Some(Rgba {
            r: number(parts[0], 255.0)?,
            g: number(parts[1], 255.0)?,
            b: number(parts[2], 255.0)?,
            a,
        }),
        "hsl" | "hsla" => {
            let h = parts[0]
                .trim()
                .trim_end_matches("deg")
                .parse::<f32>()
                .ok()?;
            let s = number(parts[1], 1.0)?;
            let l = number(parts[2], 1.0)?;
            let (r, g, b) = hsl_to_rgb(h, s * 100.0, l * 100.0);
            Some(Rgba { r, g, b, a })
        }
        _ => None,
    }
}

fn named_color(name: &str) -> Option<Rgba> {
    let channels: [f32; 3] = match name {
        "transparent" => {
            return Some(Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            });
        }
        "black" => [0.0, 0.0, 0.0],
        "white" => [255.0, 255.0, 255.0],
        "lightgrey" | "lightgray" => [211.0, 211.0, 211.0],
        "grey" | "gray" => [128.0, 128.0, 128.0],
        "green" => [0.0, 128.0, 0.0],
        "red" => [255.0, 0.0, 0.0],
        "blue" => [0.0, 0.0, 255.0],
        _ => return None,
    };
    Some(Rgba::opaque(channels[0], channels[1], channels[2]))
}

/// Six hex digits, or eight when the colour is not opaque.
pub fn format_color(color: Rgba) -> String {
    let byte = |v: f32| v.clamp(0.0, 255.0).round() as u8;
    let mut out = format!(
        "#{:02x}{:02x}{:02x}",
        byte(color.r),
        byte(color.g),
        byte(color.b)
    );
    if color.a < 1.0 {
        out.push_str(&format!("{:02x}", byte(color.a * 255.0)));
    }
    out
}

fn linear_channel(c: f32) -> f32 {
    let s = c / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG 2 relative luminance (alpha ignored).
pub fn luminance(color: &str) -> Option<f32> {
    let c = parse_color(color)?;
    Some(0.2126 * linear_channel(c.r) + 0.7152 * linear_channel(c.g) + 0.0722 * linear_channel(c.b))
}

/// WCAG 2 contrast ratio, 1–21.
pub fn contrast_ratio(a: &str, b: &str) -> Option<f32> {
    let la = luminance(a)?;
    let lb = luminance(b)?;
    Some((la.max(lb) + 0.05) / (la.min(lb) + 0.05))
}

/// `color-mix(in srgb, a p, b)` with `p` (0–1) the weight of `a`, premultiplied as
/// CSS Color 5 defines it.
pub fn mix_colors(a: &str, b: &str, p: f32) -> Option<String> {
    let a = parse_color(a)?;
    let b = parse_color(b)?;
    let p = p.clamp(0.0, 1.0);
    let q = 1.0 - p;
    let alpha = a.a * p + b.a * q;
    if alpha <= 0.0 {
        return Some("#00000000".to_string());
    }
    let mix = |x: f32, y: f32| (x * a.a * p + y * b.a * q) / alpha;
    Some(format_color(Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: alpha,
    }))
}

/// `weight` percent of `color` mixed into `base` (mermaid-js's `mix(base, color, weight%)`,
/// whose weight is the second colour's; `color-mix` in CSS weights the first).
pub fn tint_of(base: &str, color: &str, weight: f32) -> Option<String> {
    mix_colors(base, color, 1.0 - weight.clamp(0.0, 1.0))
}

/// HSL channels back to sRGB 0–255, as a browser converts `hsl()`.
fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let hue = if h < 0.0 { (h % 360.0) + 360.0 } else { h } / 30.0;
    let s = (s / 100.0).clamp(0.0, 1.0);
    let l = (l / 100.0).clamp(0.0, 1.0);
    let k = s * l.min(1.0 - l);
    let f = |n: f32| {
        let t = (n + hue) % 12.0;
        let v = (t - 3.0).min(9.0 - t).min(1.0).max(-1.0);
        (l - k * v) * 255.0
    };
    (f(0.0), f(8.0), f(4.0))
}

/// khroma's `adjust(c, { h, l })`: the hue turned by `dh` degrees (`%` keeps the
/// dividend's sign, as khroma's does), the lightness moved by `dl` points and
/// clamped to 0–100. Saturation is left alone (mermaid-js `shiftHsl`).
pub fn shift_hsl(color: &str, dh: f32, dl: f32) -> Option<String> {
    let (h, s, l) = parse_color_to_hsl(color)?;
    let h = if dh == 0.0 { h } else { (h + dh) % 360.0 };
    let l = (l + dl).clamp(0.0, 100.0);
    Some(format!("hsl({:.10}, {:.10}%, {:.10}%)", h, s, l))
}

/// `invert(c)`: each channel mirrored (`255 - c`).
pub fn invert_color(color: &str) -> Option<String> {
    let c = parse_color(color)?;
    Some(format_color(Rgba {
        r: 255.0 - c.r,
        g: 255.0 - c.g,
        b: 255.0 - c.b,
        a: c.a,
    }))
}

/// Black or white, whichever reads better on `fill`.
pub fn best_mono_ink(fill: &str) -> Option<&'static str> {
    let black = contrast_ratio("#000000", fill)?;
    let white = contrast_ratio("#FFFFFF", fill)?;
    Some(if white > black { "#FFFFFF" } else { "#000000" })
}

fn parse_hsl(value: &str) -> Option<(f32, f32, f32)> {
    let value = value.trim();
    let open = value.find('(')?;
    let close = value.rfind(')')?;
    let prefix = value[..open].trim().to_ascii_lowercase();
    if prefix != "hsl" && prefix != "hsla" {
        return None;
    }
    let inner = &value[open + 1..close];
    let parts: Vec<&str> = inner.split(',').collect();
    if parts.len() < 3 {
        return None;
    }
    let h = parts[0].trim().parse::<f32>().ok()?;
    let s = parts[1].trim().trim_end_matches('%').parse::<f32>().ok()?;
    let l = parts[2].trim().trim_end_matches('%').parse::<f32>().ok()?;
    Some((h, s, l))
}

fn parse_hex(value: &str) -> Option<(f32, f32, f32)> {
    let hex = value.strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let digits = match hex.len() {
        3 => {
            let mut expanded = String::new();
            for ch in hex.chars() {
                expanded.push(ch);
                expanded.push(ch);
            }
            expanded
        }
        6 => hex.to_string(),
        8 => hex[..6].to_string(),
        _ => return None,
    };
    let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some((r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g.max(b));
    let min = r.min(g.min(b));
    let mut h = 0.0;
    let l = (max + min) / 2.0;
    let d = max - min;
    let s = if d == 0.0 {
        0.0
    } else {
        d / (1.0 - (2.0 * l - 1.0).abs())
    };
    if d != 0.0 {
        if max == r {
            h = ((g - b) / d) % 6.0;
        } else if max == g {
            h = (b - r) / d + 2.0;
        } else {
            h = (r - g) / d + 4.0;
        }
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
    }
    (h, s * 100.0, l * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_rejects_multibyte_utf8() {
        // 3-byte char
        assert_eq!(parse_hex("#\u{1000}"), None);
        // 2-byte char inside a 6-byte string
        assert_eq!(parse_hex("#a\u{00FF}bcd"), None);
        // 2-byte char inside an 8-byte string
        assert_eq!(parse_hex("#abcde\u{0100}f"), None);
    }

    #[test]
    fn parse_hex_valid_colors() {
        assert_eq!(parse_hex("#fff"), Some((1.0, 1.0, 1.0)));
        assert_eq!(parse_hex("#ff0000"), Some((1.0, 0.0, 0.0)));
        assert_eq!(parse_hex("#00ff0080"), Some((0.0, 1.0, 0.0)));
    }

    #[test]
    fn theme_from_name_resolves_builtin_presets() {
        assert_eq!(Theme::from_name("dark").unwrap().background, "#333333");
        assert_eq!(Theme::from_name("forest").unwrap().primary_color, "#cde498");
        assert_eq!(
            Theme::from_name("neutral").unwrap().primary_color,
            "#eeeeee"
        );
        assert_eq!(
            Theme::from_name("default").unwrap().primary_color,
            "#FFFFFF"
        );
        assert_eq!(Theme::from_name("base").unwrap().primary_color, "#ECECFF");
        assert_eq!(
            Theme::from_name("mermaid").unwrap().primary_color,
            "#ECECFF"
        );
        assert_eq!(
            Theme::from_name("DARK").unwrap().background,
            "#333333",
            "names should be case-insensitive"
        );
        assert!(Theme::from_name("no-such-theme").is_none());
    }

    #[test]
    fn default_theme_uses_monospace_aesthetic() {
        let default = Theme::default();
        assert!(default.font_family.contains("JetBrains Mono"));
        assert_eq!(default.node_corner_radius, 10.0);
        assert!(default.node_shadow);
        assert_eq!(default.edge_label_corner_radius, 12.0);
        assert_eq!(default.edge_stroke_width, 2.5);
        assert_eq!(default.sequence_stroke_width, 2.5);
        assert_eq!(default.font_weight, 500);
        assert_eq!(default.subgraph_corner_radius, 12.0);
    }

    #[test]
    fn default_preset_keeps_classic_presets_unchanged() {
        for theme in [
            Theme::mermaid_default(),
            Theme::modern(),
            Theme::dark(),
            Theme::forest(),
            Theme::neutral(),
        ] {
            assert!(!theme.node_shadow, "classic themes keep the legacy look");
            assert_eq!(theme.font_weight, 400);
            assert_eq!(theme.node_stroke_width, 1.0);
            assert_eq!(theme.edge_stroke_width, 2.0);
            assert_eq!(theme.sequence_stroke_width, 1.5);
            assert_eq!(theme.edge_label_corner_radius, 2.0);
            assert!(theme.subgraph_label_centered);
        }
        assert_eq!(
            Theme::from_name("default")
                .expect("default should resolve")
                .node_corner_radius,
            10.0
        );
        // The legacy Mermaid preset keeps its own name.
        assert_eq!(
            Theme::from_name("base")
                .expect("base should resolve")
                .primary_color,
            "#ECECFF"
        );
    }

    #[test]
    fn color_parsing_covers_the_forms_the_themes_use() {
        assert_eq!(parse_color("#fff"), Some(Rgba::opaque(255.0, 255.0, 255.0)));
        assert_eq!(parse_color("#ff0000"), Some(Rgba::opaque(255.0, 0.0, 0.0)));
        assert_eq!(
            parse_color("rgb(0, 128, 255)"),
            Some(Rgba::opaque(0.0, 128.0, 255.0))
        );
        // Channels stay unrounded, as mermaid-js keeps them (half of 255 is 127.5).
        assert_eq!(
            parse_color("hsl(120, 100%, 25%)"),
            Some(Rgba::opaque(0.0, 127.5, 0.0))
        );
        assert_eq!(
            parse_color("white"),
            Some(Rgba::opaque(255.0, 255.0, 255.0))
        );
        assert_eq!(
            parse_color("lightgrey"),
            Some(Rgba::opaque(211.0, 211.0, 211.0))
        );
        assert_eq!(parse_color("transparent").map(|c| c.a), Some(0.0));
        // Anything only a browser can compute stays unknown, so callers fall back.
        assert_eq!(parse_color("none"), None);
        assert_eq!(parse_color("var(--x)"), None);
        assert_eq!(format_color(Rgba::opaque(255.0, 0.0, 128.0)), "#ff0080");
    }

    #[test]
    fn luminance_and_contrast_follow_wcag_2() {
        assert_eq!(luminance("#000000"), Some(0.0));
        assert!((luminance("#ffffff").unwrap() - 1.0).abs() < 1e-6);
        // Black on white is the maximum 21:1, a colour on itself is 1:1.
        let ratio = contrast_ratio("#000000", "#ffffff").unwrap();
        assert!((ratio - 21.0).abs() < 1e-3, "{ratio}");
        assert!((contrast_ratio("#123456", "#123456").unwrap() - 1.0).abs() < 1e-6);
        // Contrast is symmetric.
        let a = contrast_ratio("#e879f9", "#fdf4ff").unwrap();
        let b = contrast_ratio("#fdf4ff", "#e879f9").unwrap();
        assert!((a - b).abs() < 1e-6);
    }

    #[test]
    fn mix_colors_is_premultiplied_css_color_mix() {
        // Half of each: 127.5 rounds to 128 (`#808080`).
        assert_eq!(mix_colors("#ffffff", "#000000", 0.5).unwrap(), "#808080");
        // The weight is the first colour's.
        assert_eq!(mix_colors("#ffffff", "#000000", 1.0).unwrap(), "#ffffff");
        assert_eq!(mix_colors("#ffffff", "#000000", 0.0).unwrap(), "#000000");
        // Translucent colours composite premultiplied: half of nothing over white is
        // white at half alpha, not mid grey.
        assert_eq!(
            mix_colors("rgba(0, 0, 0, 0)", "#ffffff", 0.5).unwrap(),
            "#ffffff80"
        );
    }

    #[test]
    fn shift_hsl_wraps_the_hue_and_clamps_lightness() {
        // Hue wraps modulo 360 and keeps khroma's sign.
        assert_eq!(
            shift_hsl("#ff0000", 400.0, 0.0).unwrap(),
            "hsl(40.0000000000, 100.0000000000%, 50.0000000000%)"
        );
        assert_eq!(
            shift_hsl("#ff0000", -400.0, 0.0).unwrap(),
            "hsl(-40.0000000000, 100.0000000000%, 50.0000000000%)"
        );
        // A negative hue is the same colour as the positive turn it wraps to.
        assert_eq!(
            luminance(&shift_hsl("#ff0000", -40.0, 0.0).unwrap()),
            luminance(&shift_hsl("#ff0000", 320.0, 0.0).unwrap())
        );
        // Lightness clamps at 0 and 100 instead of wrapping.
        assert!(
            shift_hsl("#808080", 0.0, 80.0)
                .unwrap()
                .ends_with("100.0000000000%)")
        );
        assert!(
            shift_hsl("#808080", 0.0, -80.0)
                .unwrap()
                .ends_with("0.0000000000%)")
        );
        // `darken(p, 25)` is the lightness minus 25 points, saturation untouched.
        let (_, s0, l0) = parse_color_to_hsl("#e879f9").unwrap();
        let (_, s1, l1) = parse_color_to_hsl(&shift_hsl("#e879f9", 0.0, -25.0).unwrap()).unwrap();
        assert!((s0 - s1).abs() < 1e-3);
        assert!((l0 - l1 - 25.0).abs() < 1e-3);
    }

    #[test]
    fn ink_for_picks_contrast_ink() {
        let theme = Theme::default();
        // The theme's label ink reaches AA on a pale palette fill, so it is kept.
        assert_eq!(theme.ink_for("#fdf4ff"), "#1E293B");
        assert_eq!(theme.ink_for("#FFFFFF"), "#1E293B");
        // On a dark fill it reads below AA and the ink falls back to white.
        assert_eq!(theme.ink_for("#1E293B"), "#FFFFFF");
        assert_eq!(theme.ink_for("#000000"), "#FFFFFF");
        // Mid grey: white reads worse than black, and the theme ink misses AA.
        assert_eq!(theme.ink_for("#808080"), "#000000");
        // A colour the maths cannot read keeps the theme's ink.
        assert_eq!(theme.ink_for("none"), "#1E293B");
        // `ink_for_with` honours an explicit preferred ink the same way.
        assert_eq!(theme.ink_for_with("#000000", "#FFEE00"), "#FFEE00");
        assert_eq!(theme.ink_for_with("#FFFFFF", "#FFEE00"), "#000000");
    }

    #[test]
    fn slot_palettes_are_deterministic_and_wrap_at_twelve() {
        let theme = Theme::default();
        let first = theme
            .slot_paint(0)
            .expect("the default theme has a slot palette");
        assert_eq!(first.slot, 0);
        assert_eq!(first.color_id, "color-0");
        assert_eq!(first.fill, "#fdf4ff", "bkgColorArray[0]");
        assert_eq!(first.stroke, "#e879f9", "borderColorArray[0]");
        assert_eq!(first.ink, "#1E293B");
        // Deterministic: the same order always lands in the same slot.
        assert_eq!(theme.slot_paint(0).unwrap(), first);
        assert_eq!(Theme::default().slot_paint(0).unwrap(), first);

        let twelfth = theme.slot_paint(11).unwrap();
        assert_eq!(twelfth.slot, 11);
        assert_eq!(twelfth.color_id, "color-11");
        assert_eq!(twelfth.stroke, "#fb7185");
        // Twelve slots, then the palette wraps.
        assert_eq!(theme.slot_paint(12).unwrap(), first);
        assert_eq!(theme.slot_paint(13).unwrap().slot, 1);
        assert_eq!(theme.slot_paint(25).unwrap().slot, 1);
        assert_eq!(
            theme.slot_paint(25).unwrap().fill,
            theme.slot_paint(13).unwrap().fill
        );
    }

    #[test]
    fn classic_theme_has_no_per_item_palette() {
        let classic = Theme::mermaid_default();
        assert!(classic.border_palette().is_empty());
        assert!(
            classic.slot_paint(0).is_none(),
            "the classic theme paints no per-item colours"
        );
        // The scale palettes the other diagram types read are written out.
        assert_eq!(classic.c_scale_palette()[0], "#8686ff");
        assert_eq!(classic.c_scale_label_palette()[0], "#ffffff");
        assert_eq!(classic.c_scale_label_palette()[1], "#000000");
    }

    #[test]
    fn scale_slot_derives_its_peer_and_its_label_ink() {
        let theme = Theme::default();
        let slot = theme.scale_slot(0);
        assert_eq!(slot.fill, "#f4a8ff", "cScale[0] is Tailwind-300's fuchsia");
        assert_eq!(slot.ink, "#1E293B");
        assert_eq!(slot.inv, invert_color("#f4a8ff").unwrap());
        // `cScalePeer`: the slot darkened by 10 points of lightness.
        let (_, _, fill_l) = parse_color_to_hsl(&slot.fill).unwrap();
        let (_, _, peer_l) = parse_color_to_hsl(&slot.peer).unwrap();
        assert!((fill_l - peer_l - 10.0).abs() < 1e-3, "{fill_l} {peer_l}");
        // Twelve slots, then wrap.
        assert_eq!(theme.scale_slot(12).fill, "#f4a8ff");
        assert_eq!(theme.scale_slot(13).slot, 1);
    }

    #[test]
    fn palettes_derive_from_base_colours_when_a_theme_sets_none() {
        let theme = Theme::from_base_colors("#336699", "#99cc33", "#663399");
        assert_eq!(theme.c_scale_palette().len(), PALETTE_SLOTS);
        assert_eq!(theme.c_scale_inv_palette().len(), PALETTE_SLOTS);
        assert_eq!(theme.c_scale_label_palette().len(), PALETTE_SLOTS);
        assert_eq!(
            theme.series_palette().len(),
            20,
            "twelve colours and eight tints"
        );
        assert_eq!(theme.git_palette().len(), GIT_SLOTS);
        assert_eq!(theme.plot_palette().len(), 10);

        // `darkenedScale`: slot 0 is the primary darkened by 25 points.
        let (_, _, primary_l) = parse_color_to_hsl("#336699").unwrap();
        let (_, _, slot_l) = parse_color_to_hsl(&theme.c_scale_palette()[0]).unwrap();
        assert!((primary_l - slot_l - 25.0).abs() < 1e-3);
        // Slot 8 is `lightenHsl(adjustHue(primary, 210), 100%)`: near white.
        assert!(luminance(&theme.scale_slot(8).fill).unwrap() > 0.5);
        // `gitSources`: the primary darkened is the first branch colour.
        assert_eq!(
            theme.git_palette()[0],
            shift_hsl("#336699", 0.0, -25.0).unwrap()
        );
        // The palette follows the base colours rather than being fixed data.
        let other = Theme::from_base_colors("#ff0000", "#00ff00", "#0000ff");
        assert_ne!(other.c_scale_palette(), theme.c_scale_palette());
        assert_ne!(other.git_palette(), theme.git_palette());
    }

    #[test]
    fn pie_slices_take_the_series_slot_and_the_indigo_outline() {
        let theme = Theme::default();
        let (fill, stroke) = theme.pie_slice_paint(0);
        // `pie<n> = mix(background, <strong>, 50%)` with the slot's `pieStroke<n>`.
        assert_eq!(fill, mix_colors("#FFFFFF", "#e879f9", 0.5).unwrap());
        assert_eq!(stroke.as_deref(), Some("#e879f9"));
        // Slot 3 keeps the purple hue: `cScale3` is purple where `borderColorArray3`
        // is cyan.
        assert_eq!(
            theme.pie_slice_paint(3).1.as_deref(),
            Some("#c084fc"),
            "slot 3 takes Tailwind purple-400"
        );
        // The series palette is what an un-authored slot reads.
        assert_eq!(theme.pie_palette().len(), theme.series_palette().len());

        // The classic theme draws the series colour as given, with no slot outline.
        let classic = Theme::mermaid_default();
        let (fill, stroke) = classic.pie_slice_paint(0);
        assert_eq!(fill, "#ECECFF");
        assert!(stroke.is_none());
    }

    #[test]
    fn authored_pie_slots_win_over_the_series_palette() {
        let mut theme = Theme::default();
        theme.pie_colors = vec!["#102030".to_string()];
        assert_eq!(theme.pie_palette()[0], "#102030");
        // The other slices still come from the series palette.
        assert_eq!(theme.pie_palette()[1], theme.series_palette()[1]);
        let (fill, stroke) = theme.pie_slice_paint(0);
        assert_eq!(fill, "#102030", "an authored pie<n> is drawn as given");
        assert_eq!(
            stroke.as_deref(),
            Some("#e879f9"),
            "its slot still outlines it"
        );
    }

    #[test]
    fn git_palette_and_branch_ink_follow_the_theme() {
        let theme = Theme::default();
        // The indigo family's `git0`..`git7`.
        assert_eq!(theme.git_palette()[0], "#7373f8");
        assert_eq!(theme.git_palette().len(), GIT_SLOTS);
        // `gitInv` is the inverse of `git` when the theme does not write it.
        assert_eq!(theme.git_inv_palette()[0], invert_color("#7373f8").unwrap());
        // `gitBranchLabel` is contrast ink on the branch colour.
        for (color, ink) in theme
            .git_palette()
            .iter()
            .zip(theme.git_branch_label_palette())
        {
            let ratio = contrast_ratio(&ink, color).unwrap();
            assert!(ratio >= AA_TEXT_CONTRAST, "{ink} on {color} is {ratio}");
        }
    }

    #[test]
    fn builtin_theme_pie_palettes_have_no_adjacent_duplicates() {
        for theme in [
            Theme::mermaid_default(),
            Theme::modern(),
            Theme::dark(),
            Theme::forest(),
            Theme::neutral(),
        ] {
            let palette = theme.pie_palette();
            assert!(
                palette.len() >= 12,
                "the pie palette comes from the series palette: {palette:?}"
            );
            for pair in palette.windows(2) {
                assert_ne!(
                    pair[0], pair[1],
                    "adjacent pie palette entries should differ: {palette:?}"
                );
            }
            // The first three slices are the most common case; they must all
            // be distinct (issue #69).
            assert_ne!(palette[0], palette[2]);
            assert_ne!(palette[1], palette[2]);
        }
    }
}
