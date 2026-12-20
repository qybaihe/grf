//! Built-in theme presets, two-color derivation (`Theme::from_bg_fg`), WCAG 2.x
//! contrast verification, semantic node-role palettes, Mermaid `themeVariables`
//! compatibility, and `grf`-extended style configuration (`hand-drawn`, `roughness`,
//! `lineHeight`, `padding`).

use crate::ast::NodeShape;
use crate::render::parse_dash;
use crate::scene::Color;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeRole {
    Default,
    Terminal,
    Decision,
    Datastore,
    Subroutine,
}

impl NodeRole {
    pub fn for_shape(shape: NodeShape) -> Self {
        match shape {
            NodeShape::Diamond => Self::Decision,
            NodeShape::Cylinder => Self::Datastore,
            NodeShape::Subroutine => Self::Subroutine,
            NodeShape::Stadium | NodeShape::Circle | NodeShape::DoubleCircle => Self::Terminal,
            _ => Self::Default,
        }
    }

    pub fn from_class(cls: &str) -> Option<Self> {
        match cls.trim().to_ascii_lowercase().as_str() {
            "start" | "end" | "terminal" | "terminator" => Some(Self::Terminal),
            "decision" | "condition" | "branch" => Some(Self::Decision),
            "database" | "db" | "datastore" | "storage" => Some(Self::Datastore),
            "subroutine" | "subprocess" => Some(Self::Subroutine),
            "process" | "default" => Some(Self::Default),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeFamily {
    EditorialMinimal,
    DeveloperIde,
    MaterialSketch,
    Cjk,
}

impl ThemeFamily {
    pub const ALL: [Self; 4] = [
        Self::EditorialMinimal,
        Self::DeveloperIde,
        Self::MaterialSketch,
        Self::Cjk,
    ];

    pub fn title_en(self) -> &'static str {
        match self {
            Self::EditorialMinimal => "Editorial & Minimal",
            Self::DeveloperIde => "Developer IDE",
            Self::MaterialSketch => "Material & Sketch",
            Self::Cjk => "CJK / Chinese",
        }
    }

    pub fn title_zh(self) -> &'static str {
        match self {
            Self::EditorialMinimal => "编辑部与极简",
            Self::DeveloperIde => "开发者 IDE 双色派生",
            Self::MaterialSketch => "材质与手绘",
            Self::Cjk => "中文专属",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleColors {
    pub fill: Color,
    pub stroke: Color,
    pub text: Color,
}

impl RoleColors {
    pub const fn new(fill: Color, stroke: Color, text: Color) -> Self {
        Self { fill, stroke, text }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeRoles {
    pub default: RoleColors,
    pub terminal: RoleColors,
    pub decision: RoleColors,
    pub datastore: RoleColors,
    pub subroutine: RoleColors,
}

impl NodeRoles {
    pub const fn uniform(c: RoleColors) -> Self {
        Self {
            default: c,
            terminal: c,
            decision: c,
            datastore: c,
            subroutine: c,
        }
    }

    pub fn get(&self, role: NodeRole) -> RoleColors {
        match role {
            NodeRole::Default => self.default,
            NodeRole::Terminal => self.terminal,
            NodeRole::Decision => self.decision,
            NodeRole::Datastore => self.datastore,
            NodeRole::Subroutine => self.subroutine,
        }
    }

    pub fn iter(&self) -> [RoleColors; 5] {
        [
            self.default,
            self.terminal,
            self.decision,
            self.datastore,
            self.subroutine,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowStyle {
    Filled,
    Open,
    Sketch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchFill {
    Solid,
    Hachure,
    Zigzag,
}

impl SketchFill {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "solid" | "marker" | "pastel" => Some(Self::Solid),
            "hachure" | "hatch" => Some(Self::Hachure),
            "zigzag" | "zig-zag" => Some(Self::Zigzag),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SketchConfig {
    pub seed: u64,
    pub roughness: f64,
    pub bowing: f64,
    pub overshoot: f64,
    pub fill_style: SketchFill,
    pub double_stroke: bool,
}

impl Default for SketchConfig {
    fn default() -> Self {
        Self {
            seed: 42,
            roughness: 1.1,
            bowing: 0.85,
            overshoot: 2.0,
            fill_style: SketchFill::Solid,
            double_stroke: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThemeStyle {
    Crisp,
    HandDrawn(SketchConfig),
}

impl ThemeStyle {
    pub fn is_hand_drawn(self) -> bool {
        matches!(self, Self::HandDrawn(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridStyle {
    pub spacing: f64,
    pub major_every: usize,
    pub minor_color: Color,
    pub major_color: Color,
}

/// Optional overrides for two-color derivation (`Theme::from_bg_fg`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThemeDerivation {
    pub accent: Option<Color>,
    pub line: Option<Color>,
    pub muted: Option<Color>,
    pub surface: Option<Color>,
    pub border: Option<Color>,
}

/// WCAG 2.x contrast summary for a theme's key text and stroke pairs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastReport {
    /// Minimum primary node text vs node fill across all semantic roles.
    pub node_text: f64,
    /// Edge-label text vs canvas background.
    pub edge_text: f64,
    /// Cluster title text vs cluster fill composited over canvas.
    pub cluster_text: f64,
    /// Minimum node border vs node fill and canvas across all roles.
    pub node_border: f64,
    /// Connector stroke vs canvas background.
    pub connector: f64,
}

impl ContrastReport {
    /// True when text clears WCAG AA (4.5:1) and strokes clear UI 3:1.
    pub fn passes_wcag(&self) -> bool {
        self.node_text >= 4.5
            && self.edge_text >= 4.5
            && self.cluster_text >= 4.5
            && self.node_border >= 3.0
            && self.connector >= 3.0
    }
}

#[inline]
fn srgb_to_linear(v: u8) -> f64 {
    let c = v as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f64) -> u8 {
    let v = if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.max(0.0).powf(1.0 / 2.4) - 0.055
    };
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Alpha-composites `fg` over opaque `bg` in sRGB space.
pub fn composite_over(fg: Color, bg: Color) -> Color {
    if fg.a == 255 {
        return fg;
    }
    if fg.a == 0 {
        return bg;
    }
    let a = fg.a as f64 / 255.0;
    let inv = 1.0 - a;
    Color::rgb(
        (fg.r as f64 * a + bg.r as f64 * inv).round() as u8,
        (fg.g as f64 * a + bg.g as f64 * inv).round() as u8,
        (fg.b as f64 * a + bg.b as f64 * inv).round() as u8,
    )
}

/// WCAG 2.x relative luminance of an opaque color.
pub fn relative_luminance(c: Color) -> f64 {
    0.2126 * srgb_to_linear(c.r) + 0.7152 * srgb_to_linear(c.g) + 0.0722 * srgb_to_linear(c.b)
}

/// WCAG 2.x contrast ratio `(L1 + 0.05) / (L2 + 0.05)` in `[1.0, 21.0]`.
/// Semi-transparent `fg` is composited over `bg` first.
pub fn contrast_ratio(fg: Color, bg: Color) -> f64 {
    let fg = composite_over(fg, bg);
    let bg = composite_over(bg, Color::rgb(255, 255, 255));
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

/// Mixes `fg_weight` of `fg` into `bg` in gamma-encoded sRGB space
/// (equivalent to CSS `color-mix(in srgb, fg X%, bg)`).
pub fn mix_srgb(bg: Color, fg: Color, fg_weight: f64) -> Color {
    let t = fg_weight.clamp(0.0, 1.0);
    let u = 1.0 - t;
    Color::rgba(
        (bg.r as f64 * u + fg.r as f64 * t).round() as u8,
        (bg.g as f64 * u + fg.g as f64 * t).round() as u8,
        (bg.b as f64 * u + fg.b as f64 * t).round() as u8,
        (bg.a as f64 * u + fg.a as f64 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
    )
}

/// Mixes `fg_weight` of `fg` into `bg` in linear-light sRGB space.
pub fn mix_linear(bg: Color, fg: Color, fg_weight: f64) -> Color {
    let t = fg_weight.clamp(0.0, 1.0);
    let u = 1.0 - t;
    Color::rgba(
        linear_to_srgb(srgb_to_linear(bg.r) * u + srgb_to_linear(fg.r) * t),
        linear_to_srgb(srgb_to_linear(bg.g) * u + srgb_to_linear(fg.g) * t),
        linear_to_srgb(srgb_to_linear(bg.b) * u + srgb_to_linear(fg.b) * t),
        (bg.a as f64 * u + fg.a as f64 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
    )
}

/// Finds the smallest `fg -> bg` mix weight `>= min_weight` that clears `min_ratio`
/// against `against`, keeping the two-color hue intact. Falls back toward black/white
/// only if even pure `fg` cannot reach `min_ratio`.
fn derive_with_contrast(
    bg: Color,
    fg: Color,
    min_weight: f64,
    against: Color,
    min_ratio: f64,
) -> Color {
    let base = mix_srgb(bg, fg, min_weight);
    if contrast_ratio(base, against) >= min_ratio {
        return base;
    }
    if contrast_ratio(fg, against) >= min_ratio {
        let mut lo = min_weight.clamp(0.0, 1.0);
        let mut hi = 1.0f64;
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            if contrast_ratio(mix_srgb(bg, fg, mid), against) >= min_ratio {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        return mix_srgb(bg, fg, hi);
    }
    let extreme = if relative_luminance(composite_over(against, Color::rgb(255, 255, 255))) > 0.18 {
        Color::rgb(0, 0, 0)
    } else {
        Color::rgb(255, 255, 255)
    };
    let mut lo = 0.0f64;
    let mut hi = 1.0f64;
    for _ in 0..14 {
        let mid = (lo + hi) * 0.5;
        if contrast_ratio(mix_srgb(fg, extreme, mid), against) >= min_ratio {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix_srgb(fg, extreme, hi)
}

/// Lifts an explicit color along `color -> anchor` until it clears `min_ratio` against `against`.
fn lift_contrast(color: Color, anchor: Color, against: Color, min_ratio: f64) -> Color {
    derive_with_contrast(color, anchor, 0.0, against, min_ratio)
}

/// Suggests the closest hue-preserving darker/lighter adjustment of `color` that
/// clears `min_ratio` against `against` (with a small safety margin).
pub fn suggest_contrast_color(color: Color, against: Color, min_ratio: f64) -> Color {
    derive_with_contrast(color, color, 0.0, against, min_ratio + 0.05)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub family: ThemeFamily,
    pub description_en: &'static str,
    pub description_zh: &'static str,
    pub background: Color,
    pub roles: NodeRoles,
    pub node_stroke_width: f64,
    pub cluster_fill: Color,
    pub cluster_stroke: Color,
    pub cluster_text: Color,
    pub cluster_stroke_width: f64,
    pub cluster_dash: Option<Vec<f64>>,
    pub cluster_radius: f64,
    pub cluster_title_halo: bool,
    pub cluster_header_left: bool,
    pub cluster_dots: Option<Color>,
    pub outer_frame: Option<Color>,
    pub edge_stroke: Color,
    pub edge_text: Color,
    pub edge_stroke_width: f64,
    pub edge_dash: Option<Vec<f64>>,
    pub arrowhead: ArrowStyle,
    pub arrow_color: Option<Color>,
    pub muted_text: Color,
    pub label_background: Color,
    pub label_border: Option<Color>,
    pub label_padding: f64,
    pub label_radius: f64,
    pub font_size: f64,
    pub line_height: f64,
    pub padding: f64,
    pub corner_radius: f64,
    pub font_family: String,
    pub style: ThemeStyle,
    pub grid: Option<GridStyle>,
}

impl Default for Theme {
    #[inline(never)]
    fn default() -> Self {
        let ink = Color::rgb(19, 19, 19);
        Self {
            name: "default",
            aliases: &["mermaid", "classic"],
            family: ThemeFamily::EditorialMinimal,
            description_en:
                "Classic Mermaid-compatible lavender palette (byte-identical legacy output)",
            description_zh: "经典 Mermaid 兼容薰衣草配色（完全向后兼容）",
            background: Color::rgb(255, 255, 255),
            roles: NodeRoles::uniform(RoleColors::new(
                Color::rgb(236, 236, 255),
                Color::rgb(147, 112, 219),
                ink,
            )),
            node_stroke_width: 1.3,
            cluster_fill: Color::rgb(255, 255, 222),
            cluster_stroke: Color::rgb(170, 170, 51),
            cluster_text: Color::rgb(51, 51, 51),
            cluster_stroke_width: 1.2,
            cluster_dash: Some(vec![5.0, 4.0]),
            cluster_radius: 6.0,
            cluster_title_halo: false,
            cluster_header_left: false,
            cluster_dots: None,
            outer_frame: None,
            edge_stroke: Color::rgb(51, 51, 51),
            edge_text: ink,
            edge_stroke_width: 1.6,
            edge_dash: None,
            arrowhead: ArrowStyle::Filled,
            arrow_color: None,
            muted_text: Color::rgb(85, 85, 85),
            label_background: Color::rgba(255, 255, 255, 242),
            label_border: None,
            label_padding: 0.0,
            label_radius: 3.0,
            font_size: 16.0,
            line_height: 1.3,
            padding: 12.0,
            corner_radius: 0.0,
            font_family: "Liberation Sans, Noto Sans SC, Helvetica Neue, Arial, sans-serif"
                .to_string(),
            style: ThemeStyle::Crisp,
            grid: None,
        }
    }
}

const fn rgb(hex: u32) -> Color {
    Color::rgb(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

const fn rgba(hex: u32, a: u8) -> Color {
    Color::rgba(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
        a,
    )
}

impl Theme {
    pub fn is_dark(&self) -> bool {
        relative_luminance(self.background) < 0.18
    }

    pub fn mode_badge(&self) -> &'static str {
        if self.is_dark() {
            "dark"
        } else {
            "light"
        }
    }

    pub fn node_colors(&self, role: NodeRole) -> RoleColors {
        self.roles.get(role)
    }

    pub fn node_fill(&self) -> Color {
        self.roles.default.fill
    }

    pub fn node_stroke(&self) -> Color {
        self.roles.default.stroke
    }

    pub fn node_text(&self) -> Color {
        self.roles.default.text
    }

    /// Computes WCAG 2.x contrast ratios for every text and stroke role in this theme.
    pub fn contrast_report(&self) -> ContrastReport {
        let bg = self.background;
        let mut node_text = f64::INFINITY;
        let mut node_border = f64::INFINITY;
        for r in self.roles.iter() {
            node_text = node_text.min(contrast_ratio(r.text, r.fill));
            node_border = node_border
                .min(contrast_ratio(r.stroke, r.fill))
                .min(contrast_ratio(r.stroke, bg));
        }
        let cluster_bg = composite_over(self.cluster_fill, bg);
        let edge_against = if self.label_background.a == 0 {
            bg
        } else {
            composite_over(self.label_background, bg)
        };
        ContrastReport {
            node_text,
            edge_text: contrast_ratio(self.edge_text, bg)
                .min(contrast_ratio(self.edge_text, edge_against)),
            cluster_text: contrast_ratio(self.cluster_text, cluster_bg),
            node_border,
            connector: contrast_ratio(self.edge_stroke, bg),
        }
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        if let ThemeStyle::HandDrawn(cfg) = &mut self.style {
            cfg.seed = seed;
        } else {
            self.style = ThemeStyle::HandDrawn(SketchConfig {
                seed,
                ..SketchConfig::default()
            });
        }
        self
    }

    /// Derives a harmonious, WCAG-checked theme from two base colors (`bg` + `fg`)
    /// and optional `accent`, `line`, `muted`, `surface`, `border` overrides, modeled
    /// on `beautiful-mermaid`'s `color-mix` formula:
    /// - primary text: `fg` 100%; muted text: `fg` 60% into `bg`; edge-label text: `fg` 45% into `bg`
    /// - connectors: `line` or `fg` 50% into `bg`; arrowheads: `accent` or `fg` 85% into `bg`
    /// - node fill: `surface` or `fg` 4% into `bg`; cluster fill: `fg` 5% into `bg`
    /// - subtle strokes: `fg` 12% into `bg`; node border: `border` or `fg` 24% into `bg`
    ///
    /// When a derived ratio would fall below WCAG AA (4.5:1 text / 3.0:1 strokes), the
    /// mix weight is minimally raised along the same `fg -> bg` hue line so custom palettes
    /// remain legible without introducing foreign hues.
    #[inline(never)]
    pub fn from_bg_fg(bg: Color, fg: Color, opts: ThemeDerivation) -> Self {
        let bg = composite_over(bg, Color::rgb(255, 255, 255));
        let fg = composite_over(fg, bg);
        let raw_fill = opts
            .surface
            .map(|c| composite_over(c, bg))
            .unwrap_or_else(|| mix_srgb(bg, fg, 0.04));
        let node_fill = lift_contrast(raw_fill, bg, fg, 4.6);
        let cluster_fill = mix_srgb(bg, fg, 0.05);
        let subtle_stroke = mix_srgb(bg, fg, 0.12);
        let label_bg = composite_over(subtle_stroke, bg);

        // Cap role-fill tints so primary `fg` text always clears WCAG AA on every role fill.
        let cap_fill = |base: Color, tint: Color, weight: f64| -> Color {
            let cand = mix_srgb(base, tint, weight);
            if contrast_ratio(fg, cand) >= 4.6 || weight <= 0.0 {
                return cand;
            }
            let mut lo = 0.0f64;
            let mut hi = weight;
            for _ in 0..12 {
                let mid = (lo + hi) * 0.5;
                if contrast_ratio(fg, mix_srgb(base, tint, mid)) >= 4.6 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            mix_srgb(base, tint, lo)
        };
        let elevated_weight = if opts.surface.is_some() { 0.04 } else { 0.08 };
        let elevated_fill = cap_fill(node_fill, fg, elevated_weight);
        let accent = opts.accent.unwrap_or(fg);
        let accent_tint = if opts.accent.is_some() { 0.09 } else { 0.06 };
        let decision_fill = cap_fill(node_fill, accent, accent_tint);

        let raw_border = opts.border.unwrap_or_else(|| mix_srgb(bg, fg, 0.24));
        let mut node_border = raw_border;
        for surface in [node_fill, elevated_fill, decision_fill, bg] {
            node_border = lift_contrast(node_border, fg, surface, 3.05);
        }
        let muted = opts
            .muted
            .map(|c| lift_contrast(composite_over(c, bg), fg, cluster_fill, 4.55))
            .unwrap_or_else(|| derive_with_contrast(bg, fg, 0.60, cluster_fill, 4.55));
        let edge_label_text = derive_with_contrast(bg, fg, 0.45, label_bg, 4.55);
        let raw_line = opts.line.unwrap_or_else(|| mix_srgb(bg, fg, 0.50));
        let connectors = lift_contrast(raw_line, fg, bg, 3.05);
        let arrow_color = opts
            .accent
            .map(|c| lift_contrast(c, fg, bg, 3.05))
            .unwrap_or_else(|| derive_with_contrast(bg, fg, 0.85, bg, 3.05));
        let decision_stroke = if opts.accent.is_some() {
            let s = lift_contrast(accent, fg, decision_fill, 3.05);
            lift_contrast(s, fg, bg, 3.05)
        } else {
            node_border
        };

        Self {
            name: "custom",
            aliases: &[],
            family: ThemeFamily::DeveloperIde,
            description_en: "Two-color derived palette (bg + fg)",
            description_zh: "双色派生主题（背景色 + 前景墨色）",
            background: bg,
            roles: NodeRoles {
                default: RoleColors::new(node_fill, node_border, fg),
                terminal: RoleColors::new(elevated_fill, node_border, fg),
                decision: RoleColors::new(decision_fill, decision_stroke, fg),
                datastore: RoleColors::new(node_fill, node_border, fg),
                subroutine: RoleColors::new(elevated_fill, node_border, fg),
            },
            node_stroke_width: 1.25,
            cluster_fill,
            cluster_stroke: subtle_stroke,
            cluster_text: muted,
            cluster_stroke_width: 1.15,
            cluster_dash: None,
            cluster_radius: 12.0,
            cluster_title_halo: true,
            cluster_header_left: true,
            cluster_dots: None,
            outer_frame: None,
            edge_stroke: connectors,
            edge_text: edge_label_text,
            edge_stroke_width: 1.45,
            edge_dash: None,
            arrowhead: ArrowStyle::Open,
            arrow_color: Some(arrow_color),
            muted_text: muted,
            label_background: Color::rgba(label_bg.r, label_bg.g, label_bg.b, 244),
            label_border: Some(subtle_stroke),
            label_padding: 1.5,
            label_radius: 11.0,
            font_size: 15.5,
            line_height: 1.38,
            padding: 13.5,
            corner_radius: 6.0,
            style: ThemeStyle::Crisp,
            ..Theme::default()
        }
    }

    /// Applies a JSON object (either direct theme keys, `{"theme": ..., "themeVariables": {...}}`,
    /// or `{"extends": "<preset>", ...}`) on top of this theme.
    pub fn apply_json(&mut self, val: &Value) {
        let mut vars = Vec::new();
        if let Some(tv) = val.get("themeVariables") {
            collect_scalar_vars(tv, &mut vars);
        }
        if let Some(ext) = val.get("grf") {
            collect_scalar_vars(ext, &mut vars);
        }
        collect_scalar_vars(val, &mut vars);
        self.apply_vars(&vars);
    }

    /// Maps standard Mermaid `themeVariables` plus `grf`-extended scalar key/value pairs.
    /// Supplying `fg` (or `bg` + `fg`) triggers two-color derivation before individual
    /// overrides are applied.
    #[inline(never)]
    pub fn apply_vars(&mut self, vars: &[(String, String)]) {
        let get_color = |names: &[&str]| -> Option<Color> {
            names.iter().find_map(|n| {
                vars.iter()
                    .find(|(k, _)| k == n)
                    .and_then(|(_, v)| Color::parse(v.trim()))
            })
        };
        let fg_override = get_color(&["fg"]);
        let derive_requested = fg_override.is_some()
            || vars
                .iter()
                .any(|(k, v)| k == "derive" && (v == "true" || v == "1"));
        if derive_requested {
            let bg = get_color(&["bg", "background"]).unwrap_or(self.background);
            let fg = fg_override
                .or_else(|| get_color(&["primaryTextColor"]))
                .unwrap_or(self.node_text());
            let opts = ThemeDerivation {
                accent: get_color(&["accent", "accentColor"]),
                line: get_color(&["line", "lineColor"]),
                muted: get_color(&["muted", "mutedText"]),
                surface: get_color(&["surface", "primaryColor"]),
                border: get_color(&["border", "primaryBorderColor"]),
            };
            let mut derived = Self::from_bg_fg(bg, fg, opts);
            derived.name = self.name;
            derived.family = self.family;
            if self.style.is_hand_drawn() {
                derived.style = self.style;
            }
            *self = derived;
        }

        let mut explicit_bg = false;
        for (k, raw) in vars {
            let v = raw.trim();
            let num = || v.trim_end_matches("px").trim().parse::<f64>().ok();
            let col = || Color::parse(v);
            match k.as_str() {
                "background" | "bg" => {
                    if let Some(c) = col() {
                        self.background = c;
                        explicit_bg = true;
                    }
                }
                "primaryColor" | "mainBkg" => {
                    if let Some(c) = col() {
                        self.roles.default.fill = c;
                    }
                }
                "primaryBorderColor" | "nodeBorder" => {
                    if let Some(c) = col() {
                        self.roles.default.stroke = c;
                    }
                }
                "primaryTextColor" | "nodeTextColor" | "fg" => {
                    if let Some(c) = col() {
                        self.roles.default.text = c;
                        self.roles.terminal.text = c;
                        self.roles.decision.text = c;
                        self.roles.datastore.text = c;
                        self.roles.subroutine.text = c;
                    }
                }
                "secondaryColor" => {
                    if let Some(c) = col() {
                        self.roles.terminal.fill = c;
                        self.roles.subroutine.fill = c;
                    }
                }
                "secondaryBorderColor" => {
                    if let Some(c) = col() {
                        self.roles.terminal.stroke = c;
                        self.roles.subroutine.stroke = c;
                    }
                }
                "tertiaryColor" => {
                    if let Some(c) = col() {
                        self.roles.datastore.fill = c;
                    }
                }
                "tertiaryBorderColor" => {
                    if let Some(c) = col() {
                        self.roles.datastore.stroke = c;
                    }
                }
                "decisionColor" => {
                    if let Some(c) = col() {
                        self.roles.decision.fill = c;
                    }
                }
                "terminalColor" => {
                    if let Some(c) = col() {
                        self.roles.terminal.fill = c;
                    }
                }
                "accent" | "accentColor" => {
                    if let Some(c) = col() {
                        self.arrow_color = Some(c);
                    }
                }
                "lineColor" => {
                    if let Some(c) = col() {
                        self.edge_stroke = c;
                    }
                }
                "textColor" => {
                    if let Some(c) = col() {
                        self.edge_text = c;
                    }
                }
                "muted" | "mutedText" => {
                    if let Some(c) = col() {
                        self.muted_text = c;
                        self.cluster_text = c;
                    }
                }
                "clusterBkg" => {
                    if let Some(c) = col() {
                        self.cluster_fill = c;
                    }
                }
                "clusterBorder" => {
                    if let Some(c) = col() {
                        self.cluster_stroke = c;
                    }
                }
                "titleColor" => {
                    if let Some(c) = col() {
                        self.cluster_text = c;
                    }
                }
                "edgeLabelBackground" => {
                    if let Some(c) = col() {
                        self.label_background = c;
                    }
                }
                "labelBorderColor" => {
                    if let Some(c) = col() {
                        self.label_border = Some(c);
                    }
                }
                "fontFamily" if !v.is_empty() => self.font_family = v.to_string(),
                "fontSize" => {
                    if let Some(fs) = num() {
                        if (6.0..=72.0).contains(&fs) {
                            self.font_size = fs;
                        }
                    }
                }
                "lineHeight" => {
                    if let Some(lh) = num() {
                        if (1.0..=3.0).contains(&lh) {
                            self.line_height = lh;
                        }
                    }
                }
                "padding" | "nodePadding" => {
                    if let Some(p) = num() {
                        if (2.0..=64.0).contains(&p) {
                            self.padding = p;
                        }
                    }
                }
                "cornerRadius" | "clusterRadius" | "labelRadius" => {
                    if let Some(r) = num() {
                        let r = r.clamp(0.0, 40.0);
                        match k.as_str() {
                            "cornerRadius" => self.corner_radius = r,
                            "clusterRadius" => self.cluster_radius = r,
                            _ => self.label_radius = r.min(24.0),
                        }
                    }
                }
                "edgeStrokeWidth" => {
                    if let Some(w) = num() {
                        if (0.5..=8.0).contains(&w) {
                            self.edge_stroke_width = w;
                        }
                    }
                }
                "nodeStrokeWidth" => {
                    if let Some(w) = num() {
                        if (0.5..=8.0).contains(&w) {
                            self.node_stroke_width = w;
                        }
                    }
                }
                "clusterHeaderLeft" => self.cluster_header_left = matches!(v, "true" | "1"),
                "clusterDash" => {
                    self.cluster_dash = if v == "none" {
                        None
                    } else {
                        Some(parse_dash(v))
                    };
                }
                "edgeDash" => self.edge_dash = Some(parse_dash(v)),
                "arrowhead" | "arrowStyle" => match v.to_ascii_lowercase().as_str() {
                    "filled" | "triangle" => self.arrowhead = ArrowStyle::Filled,
                    "open" | "chevron" | "vee" => self.arrowhead = ArrowStyle::Open,
                    "sketch" | "hand-drawn" => self.arrowhead = ArrowStyle::Sketch,
                    _ => {}
                },
                _ => {}
            }
        }
        if explicit_bg && self.label_background.a == 242 {
            let bg = self.background;
            self.label_background = Color::rgba(bg.r, bg.g, bg.b, 242);
        }

        let mut sketch = match self.style {
            ThemeStyle::HandDrawn(cfg) => Some(cfg),
            ThemeStyle::Crisp => None,
        };
        for (k, raw) in vars {
            let v = raw.trim();
            let num = || v.parse::<f64>().ok();
            match k.as_str() {
                "style" | "renderStyle" => match v.to_ascii_lowercase().as_str() {
                    "hand-drawn" | "handdrawn" | "sketch" | "rough" => {
                        sketch = Some(sketch.unwrap_or_default());
                        if self.name == "default" {
                            self.arrowhead = ArrowStyle::Sketch;
                        }
                    }
                    "crisp" | "clean" | "vector" => sketch = None,
                    _ => {}
                },
                "handDrawn" => match v {
                    "true" | "1" => sketch = Some(sketch.unwrap_or_default()),
                    "false" | "0" => sketch = None,
                    _ => {}
                },
                "roughness" => {
                    if let Some(r) = num() {
                        sketch.get_or_insert_with(SketchConfig::default).roughness =
                            r.clamp(0.0, 4.0);
                    }
                }
                "bowing" => {
                    if let Some(b) = num() {
                        sketch.get_or_insert_with(SketchConfig::default).bowing = b.clamp(0.0, 4.0);
                    }
                }
                "overshoot" => {
                    if let Some(o) = num() {
                        sketch.get_or_insert_with(SketchConfig::default).overshoot =
                            o.clamp(0.0, 8.0);
                    }
                }
                "seed" => {
                    if let Ok(s) = v.parse::<u64>() {
                        sketch.get_or_insert_with(SketchConfig::default).seed = s;
                    }
                }
                "fillStyle" => {
                    if let Some(fs) = SketchFill::parse(v) {
                        sketch.get_or_insert_with(SketchConfig::default).fill_style = fs;
                    }
                }
                "doubleStroke" => {
                    if let Some(cfg) = &mut sketch {
                        match v {
                            "true" | "1" => cfg.double_stroke = true,
                            "false" | "0" => cfg.double_stroke = false,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        self.style = match sketch {
            Some(cfg) => ThemeStyle::HandDrawn(cfg),
            None => ThemeStyle::Crisp,
        };
    }
}

/// Extracts scalar entries (string, number, boolean) from a JSON object into `out`,
/// replacing earlier occurrences of the same key.
pub fn collect_scalar_vars(val: &Value, out: &mut Vec<(String, String)>) {
    let Some(obj) = val.as_object() else {
        return;
    };
    for (k, v) in obj {
        let s = match v {
            Value::String(s) => s.clone(),
            Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
            Value::Number(n) => match n.as_f64() {
                Some(f) => crate::geom::fmt_fixed(f, 4),
                None => continue,
            },
            _ => continue,
        };
        if let Some(existing) = out.iter_mut().find(|(ek, _)| ek == k) {
            existing.1 = s;
        } else {
            out.push((k.clone(), s));
        }
    }
}

struct PresetSpec {
    name: &'static str,
    aliases: &'static [&'static str],
    family: ThemeFamily,
    en: &'static str,
    zh: &'static str,
    bg: u32,
    fg: u32,
    accent: u32,
    line: Option<u32>,
    surface: Option<u32>,
}

impl PresetSpec {
    const fn line(mut self, line: u32) -> Self {
        self.line = Some(line);
        self
    }

    const fn surface(mut self, surface: u32) -> Self {
        self.surface = Some(surface);
        self
    }
}

const fn ide(
    name: &'static str,
    aliases: &'static [&'static str],
    en: &'static str,
    zh: &'static str,
    bg: u32,
    fg: u32,
    accent: u32,
) -> PresetSpec {
    PresetSpec {
        name,
        aliases,
        family: ThemeFamily::DeveloperIde,
        en,
        zh,
        bg,
        fg,
        accent,
        line: None,
        surface: None,
    }
}

const IDE_PRESETS: &[PresetSpec] = &[
    ide(
        "github-light",
        &["gh-light"],
        "GitHub Light two-color derivation with Primer blue accent",
        "GitHub 浅色双色派生，Primer 蓝点缀",
        0xffffff,
        0x1f2328,
        0x0969da,
    ),
    ide(
        "github-dark",
        &["dark", "midnight", "gh-dark"],
        "GitHub Dark (#0d1117) two-color derivation with Primer blue accent",
        "GitHub Dark 深色双色派生，高对比石板边框与蓝色点缀",
        0x0d1117,
        0xe6edf3,
        0x4493f8,
    ),
    ide(
        "tokyo-night",
        &["tokyonight", "tn"],
        "Tokyo Night deep indigo editor palette derived from #1a1b26 + #a9b1d6",
        "Tokyo Night 深靛蓝编辑器配色（#1a1b26 + #a9b1d6 派生）",
        0x1a1b26,
        0xa9b1d6,
        0x7aa2f7,
    )
    .line(0x3d59a1)
    .surface(0x24283b),
    ide(
        "tokyo-night-storm",
        &["tokyo-storm", "tn-storm"],
        "Tokyo Night Storm softer slate-indigo surface variant",
        "Tokyo Night Storm 柔和石板靛蓝变体",
        0x24283b,
        0xa9b1d6,
        0x7aa2f7,
    )
    .line(0x3d59a1)
    .surface(0x292e42),
    ide(
        "catppuccin-mocha",
        &["catppuccin", "mocha", "ctp-mocha"],
        "Catppuccin Mocha warm dark pastel palette with mauve accent",
        "Catppuccin Mocha 暖调深色粉彩配色，莫夫紫点缀",
        0x1e1e2e,
        0xcdd6f4,
        0xcba6f7,
    )
    .surface(0x313244),
    ide(
        "catppuccin-latte",
        &["latte", "ctp-latte"],
        "Catppuccin Latte soft light pastel palette with mauve accent",
        "Catppuccin Latte 柔和浅色奶咖配色，莫夫紫点缀",
        0xeff1f5,
        0x4c4f69,
        0x8839ef,
    )
    .surface(0xffffff),
    ide(
        "nord",
        &["nordic"],
        "Nord arctic bluish-slate palette with frost cyan accent",
        "Nord 北极冷灰蓝配色，冰青点缀",
        0x2e3440,
        0xd8dee9,
        0x88c0d0,
    )
    .surface(0x3b4252),
    ide(
        "dracula",
        &[],
        "Dracula classic dark editor palette with violet accent",
        "Dracula 经典暗色编辑器配色，紫罗兰点缀",
        0x282a36,
        0xf8f8f2,
        0xbd93f9,
    )
    .surface(0x343746),
    ide(
        "solarized-light",
        &["solarized"],
        "Solarized Light precision warm paper palette with blue accent",
        "Solarized Light 暖米色护眼浅色配色，经典蓝点缀",
        0xfdf6e3,
        0x586e75,
        0x268bd2,
    )
    .surface(0xeee8d5),
    ide(
        "solarized-dark",
        &[],
        "Solarized Dark deep teal-slate palette with blue accent",
        "Solarized Dark 深青灰护眼暗色配色，经典蓝点缀",
        0x002b36,
        0x93a1a1,
        0x268bd2,
    )
    .surface(0x073642),
];

fn from_ide_spec(spec: &PresetSpec) -> Theme {
    let mut t = Theme::from_bg_fg(
        rgb(spec.bg),
        rgb(spec.fg),
        ThemeDerivation {
            accent: Some(rgb(spec.accent)),
            line: spec.line.map(rgb),
            muted: None,
            surface: spec.surface.map(rgb),
            border: None,
        },
    );
    t.name = spec.name;
    t.aliases = spec.aliases;
    t.family = spec.family;
    t.description_en = spec.en;
    t.description_zh = spec.zh;
    t
}

fn editorial_theme() -> Theme {
    let paper = rgb(0xf5f5f5);
    let secondary = rgb(0xececec);
    let ink = rgb(0x2d3142);
    let muted = rgb(0x4f5d75);
    let accent = rgb(0xbf4520);
    let accent_fill = mix_srgb(paper, accent, 0.08);
    let accent_text = rgb(0x8f2f12);
    Theme {
        name: "editorial",
        aliases: &["swiss"],
        family: ThemeFamily::EditorialMinimal,
        description_en: "Swiss editorial paper & ink, hairline borders, zero shadows, single burnt-tangerine accent",
        description_zh: "瑞士编辑部纸墨风：细发丝描边、零阴影、焦橙单点强调色法则",
        background: paper,
        roles: NodeRoles {
            default: RoleColors::new(paper, mix_srgb(paper, ink, 0.56), ink),
            terminal: RoleColors::new(secondary, mix_srgb(secondary, ink, 0.58), ink),
            decision: RoleColors::new(accent_fill, accent, accent_text),
            datastore: RoleColors::new(secondary, mix_srgb(secondary, ink, 0.58), ink),
            subroutine: RoleColors::new(paper, mix_srgb(paper, ink, 0.56), ink),
        },
        node_stroke_width: 1.05,
        cluster_fill: secondary,
        cluster_stroke: mix_srgb(secondary, ink, 0.30),
        cluster_text: muted,
        cluster_stroke_width: 1.0,
        cluster_dash: None,
        cluster_radius: 12.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: muted,
        edge_text: ink,
        edge_stroke_width: 1.25,
        arrowhead: ArrowStyle::Open,
        arrow_color: Some(muted),
        muted_text: muted,
        label_background: rgba(0xf5f5f5, 246),
        label_border: Some(mix_srgb(paper, ink, 0.18)),
        label_padding: 1.5,
        label_radius: 9.0,
        font_size: 15.5,
        line_height: 1.42,
        padding: 15.0,
        corner_radius: 2.0,
        ..Theme::default()
    }
}

fn zinc_light_theme() -> Theme {
    Theme {
        name: "zinc-light",
        aliases: &["minimal", "notion", "linear", "base"],
        family: ThemeFamily::EditorialMinimal,
        description_en: "Refined neutral zinc light (Notion/Linear) with WCAG-tuned crisp borders & blue decisions",
        description_zh: "精致中性锌灰浅色（Notion / Linear 风），WCAG 达标细描边与淡蓝决策节点",
        background: rgb(0xfafafa),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xffffff), rgb(0x8a8a94), rgb(0x18181b)),
            terminal: RoleColors::new(rgb(0xf4f4f5), rgb(0x83838e), rgb(0x18181b)),
            decision: RoleColors::new(rgb(0xeff6ff), rgb(0x3b82f6), rgb(0x1d4ed8)),
            datastore: RoleColors::new(rgb(0xf8fafc), rgb(0x78859a), rgb(0x1e293b)),
            subroutine: RoleColors::new(rgb(0xfafaf9), rgb(0x87807a), rgb(0x1c1917)),
        },
        node_stroke_width: 1.2,
        cluster_fill: rgba(0xf4f4f5, 185),
        cluster_stroke: rgb(0xd4d4d8),
        cluster_text: rgb(0x52525b),
        cluster_stroke_width: 1.15,
        cluster_dash: None,
        cluster_radius: 12.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x71717a),
        edge_text: rgb(0x3f3f46),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        muted_text: rgb(0x52525b),
        label_background: rgba(0xffffff, 246),
        label_border: Some(rgb(0xe4e4e7)),
        label_padding: 1.5,
        label_radius: 11.0,
        font_size: 15.5,
        line_height: 1.36,
        padding: 13.5,
        corner_radius: 7.0,
        ..Theme::default()
    }
}

fn zinc_dark_theme() -> Theme {
    let mut t = Theme::from_bg_fg(
        rgb(0x18181b),
        rgb(0xfafafa),
        ThemeDerivation {
            accent: Some(rgb(0x60a5fa)),
            line: Some(rgb(0xa1a1aa)),
            muted: Some(rgb(0xa1a1aa)),
            surface: Some(rgb(0x232327)),
            border: Some(rgb(0x63636d)),
        },
    );
    t.name = "zinc-dark";
    t.aliases = &["notion-dark", "linear-dark"];
    t.family = ThemeFamily::EditorialMinimal;
    t.description_en = "Refined neutral zinc dark (#18181b) matching zinc-light";
    t.description_zh = "精致中性锌灰暗色（#18181b），与 zinc-light 配套";
    t
}

fn graphite_theme() -> Theme {
    let paper = rgb(0xffffff);
    let ink = rgb(0x1a1a1a);
    let muted = rgb(0x555555);
    Theme {
        name: "graphite",
        aliases: &["mono-print", "neutral"],
        family: ThemeFamily::EditorialMinimal,
        description_en: "Pure grayscale monochrome, print & paper friendly, zero chromatic hues",
        description_zh: "纯灰度石墨单色风：零彩色色相，打印与论文友好",
        background: paper,
        roles: NodeRoles {
            default: RoleColors::new(paper, rgb(0x6e6e6e), ink),
            terminal: RoleColors::new(rgb(0xe6e6e6), rgb(0x4a4a4a), ink),
            decision: RoleColors::new(rgb(0xf0f0f0), rgb(0x2b2b2b), ink),
            datastore: RoleColors::new(rgb(0xebebeb), rgb(0x595959), ink),
            subroutine: RoleColors::new(rgb(0xf5f5f5), rgb(0x5c5c5c), ink),
        },
        node_stroke_width: 1.25,
        cluster_fill: rgba(0xf2f2f2, 200),
        cluster_stroke: rgb(0x9a9a9a),
        cluster_text: muted,
        cluster_stroke_width: 1.1,
        cluster_dash: None,
        cluster_radius: 10.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x4a4a4a),
        edge_text: rgb(0x2b2b2b),
        edge_stroke_width: 1.4,
        arrowhead: ArrowStyle::Filled,
        muted_text: muted,
        label_background: rgba(0xffffff, 246),
        label_border: Some(rgb(0xbdbdbd)),
        label_padding: 1.5,
        label_radius: 10.0,
        line_height: 1.38,
        padding: 13.5,
        corner_radius: 0.0,
        ..Theme::default()
    }
}

fn enterprise_theme() -> Theme {
    Theme {
        name: "enterprise",
        aliases: &["colorful", "redux-color", "semantic", "forest"],
        family: ThemeFamily::EditorialMinimal,
        description_en:
            "Colorblind-safe semantic pastel palette per node role for architecture diagrams",
        description_zh: "色盲友好语义化 pastel 配色：按角色区分流程、决策、存储与起止，适合架构图",
        background: rgb(0xfcfcfd),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xe8f1fb), rgb(0x3374b5), rgb(0x1e3a5f)),
            terminal: RoleColors::new(rgb(0xe6e4f7), rgb(0x5b5ea0), rgb(0x2c2a5e)),
            decision: RoleColors::new(rgb(0xfdf0d5), rgb(0xa87417), rgb(0x6b4708)),
            datastore: RoleColors::new(rgb(0xdff2e6), rgb(0x34825d), rgb(0x174a32)),
            subroutine: RoleColors::new(rgb(0xf3e8f6), rgb(0x8c5da0), rgb(0x4a235a)),
        },
        node_stroke_width: 1.35,
        cluster_fill: rgba(0xf1f5f9, 190),
        cluster_stroke: rgb(0x94a3b8),
        cluster_text: rgb(0x334155),
        cluster_stroke_width: 1.2,
        cluster_dash: None,
        cluster_radius: 12.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x475569),
        edge_text: rgb(0x334155),
        edge_stroke_width: 1.55,
        arrowhead: ArrowStyle::Filled,
        muted_text: rgb(0x475569),
        label_background: rgba(0xffffff, 246),
        label_border: Some(rgb(0xe2e8f0)),
        label_padding: 1.5,
        label_radius: 11.0,
        line_height: 1.38,
        padding: 13.5,
        corner_radius: 5.0,
        ..Theme::default()
    }
}

fn sketch_theme() -> Theme {
    let ink = rgb(0x1e1e1e);
    Theme {
        name: "sketch",
        aliases: &["hand-drawn", "handdrawn", "excalidraw", "rough"],
        family: ThemeFamily::MaterialSketch,
        description_en:
            "Excalidraw-style deterministic hand-drawn ink & pastel marker fills on warm paper",
        description_zh: "Excalidraw 风格确定性手绘笔触，暖白纸面配柔和马克笔淡彩填充",
        background: rgb(0xfffdf8),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xe7f0fe), ink, ink),
            terminal: RoleColors::new(rgb(0xd3f9d8), ink, ink),
            decision: RoleColors::new(rgb(0xfff3bf), ink, ink),
            datastore: RoleColors::new(rgb(0xe5dbff), ink, ink),
            subroutine: RoleColors::new(rgb(0xffe8cc), ink, ink),
        },
        node_stroke_width: 1.55,
        cluster_fill: rgba(0xf2efe6, 175),
        cluster_stroke: rgb(0x868e96),
        cluster_text: rgb(0x495057),
        cluster_stroke_width: 1.3,
        cluster_dash: None,
        cluster_radius: 10.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x343a40),
        edge_text: ink,
        edge_stroke_width: 1.65,
        arrowhead: ArrowStyle::Sketch,
        muted_text: rgb(0x495057),
        label_background: rgba(0xfffdf8, 245),
        label_border: Some(rgb(0xadb5bd)),
        label_padding: 1.5,
        label_radius: 10.0,
        line_height: 1.38,
        padding: 14.0,
        corner_radius: 3.0,
        style: ThemeStyle::HandDrawn(SketchConfig::default()),
        ..Theme::default()
    }
}

fn sketch_dark_theme() -> Theme {
    let chalk = rgb(0xf1f3f5);
    Theme {
        name: "sketch-dark",
        aliases: &["chalkboard", "blackboard"],
        family: ThemeFamily::MaterialSketch,
        description_en: "Hand-drawn chalk-white strokes & soft chalk pastel accents on dark slate",
        description_zh: "深灰黑板手绘风：粉笔白双笔触与柔和粉笔彩色描边",
        background: rgb(0x1e2028),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0x252b38), rgb(0xdbe4f0), chalk),
            terminal: RoleColors::new(rgb(0x21362e), rgb(0x8ce99a), chalk),
            decision: RoleColors::new(rgb(0x383220), rgb(0xffd43b), chalk),
            datastore: RoleColors::new(rgb(0x2c273d), rgb(0xd0bfff), chalk),
            subroutine: RoleColors::new(rgb(0x3b2b28), rgb(0xffc9c9), chalk),
        },
        node_stroke_width: 1.6,
        cluster_fill: rgba(0x2a2e39, 170),
        cluster_stroke: rgb(0x9098a8),
        cluster_text: rgb(0xd0d6e0),
        cluster_stroke_width: 1.3,
        cluster_dash: None,
        cluster_radius: 10.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0xe2e6ee),
        edge_text: rgb(0xf1f3f5),
        edge_stroke_width: 1.65,
        arrowhead: ArrowStyle::Sketch,
        arrow_color: Some(chalk),
        muted_text: rgb(0xb4bcc9),
        label_background: rgba(0x1e2028, 244),
        label_border: Some(rgb(0x5c6470)),
        label_padding: 1.5,
        label_radius: 10.0,
        line_height: 1.38,
        padding: 14.0,
        corner_radius: 3.0,
        style: ThemeStyle::HandDrawn(SketchConfig {
            seed: 42,
            roughness: 1.05,
            bowing: 0.85,
            overshoot: 2.0,
            fill_style: SketchFill::Solid,
            double_stroke: true,
        }),
        ..Theme::default()
    }
}

fn blueprint_theme() -> Theme {
    Theme {
        name: "blueprint",
        aliases: &["engineering", "schematic"],
        family: ThemeFamily::MaterialSketch,
        description_en:
            "Engineering architecture schematic on deep navy with a subtle cyan drafting grid",
        description_zh: "工程蓝图架构风：深藏青画布配细腻青色制图网格，清晰青白技术线条",
        background: rgb(0x0f2a43),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0x143c60), rgb(0x7dd3fc), rgb(0xf0f9ff)),
            terminal: RoleColors::new(rgb(0x134349), rgb(0x5eead4), rgb(0xecfdf5)),
            decision: RoleColors::new(rgb(0x28324a), rgb(0xfbbf24), rgb(0xfef3c7)),
            datastore: RoleColors::new(rgb(0x1b365d), rgb(0x93c5fd), rgb(0xeff6ff)),
            subroutine: RoleColors::new(rgb(0x293053), rgb(0xa5b4fc), rgb(0xeef2ff)),
        },
        node_stroke_width: 1.35,
        cluster_fill: rgba(0x0c2339, 165),
        cluster_stroke: rgb(0x3b82a6),
        cluster_text: rgb(0xbae6fd),
        cluster_stroke_width: 1.2,
        cluster_dash: Some(vec![8.0, 4.0, 2.0, 4.0]),
        cluster_radius: 6.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0xa5d8f3),
        edge_text: rgb(0xe0f2fe),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        muted_text: rgb(0x93c5fd),
        label_background: rgba(0x0f2a43, 242),
        label_border: Some(rgb(0x2b5b84)),
        label_padding: 1.5,
        label_radius: 6.0,
        font_size: 15.0,
        line_height: 1.36,
        padding: 13.5,
        corner_radius: 2.0,
        grid: Some(GridStyle {
            spacing: 20.0,
            major_every: 5,
            minor_color: rgba(0x7dd3fc, 18),
            major_color: rgba(0x7dd3fc, 36),
        }),
        ..Theme::default()
    }
}

fn terminal_theme() -> Theme {
    let bg = rgb(0x0a0a0a);
    let surface = rgb(0x141414);
    let ink = rgb(0xf5f5f5);
    let muted = rgb(0x9a9a9a);
    let phosphor = rgb(0xff5a36);
    let border = rgb(0x6b6b6b);
    Theme {
        name: "terminal",
        aliases: &["cli", "tty", "d2-terminal"],
        family: ThemeFamily::MaterialSketch,
        description_en: "D2/CLI terminal skin: zero radius, dotted cluster fill, double outer frame, phosphor accent",
        description_zh: "D2 终端风：零圆角、容器点阵填充、双层外框与磷光橙单点强调",
        background: bg,
        roles: NodeRoles {
            default: RoleColors::new(surface, border, ink),
            terminal: RoleColors::new(surface, muted, ink),
            decision: RoleColors::new(rgb(0x1e1310), phosphor, ink),
            datastore: RoleColors::new(surface, border, ink),
            subroutine: RoleColors::new(surface, border, ink),
        },
        node_stroke_width: 1.25,
        cluster_fill: bg,
        cluster_stroke: rgb(0x7a7a7a),
        cluster_text: muted,
        cluster_stroke_width: 1.15,
        cluster_dash: Some(vec![2.0, 3.0]),
        cluster_radius: 0.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        cluster_dots: Some(rgb(0x2e2e2e)),
        outer_frame: Some(rgb(0x5c5c5c)),
        edge_stroke: muted,
        edge_text: ink,
        edge_stroke_width: 1.35,
        arrowhead: ArrowStyle::Open,
        arrow_color: Some(phosphor),
        muted_text: muted,
        label_background: rgba(0x0a0a0a, 248),
        label_border: Some(rgb(0x3a3a3a)),
        label_padding: 1.5,
        label_radius: 0.0,
        font_size: 15.0,
        line_height: 1.38,
        padding: 13.5,
        corner_radius: 0.0,
        font_family: "JetBrains Mono, SFMono-Regular, Menlo, Consolas, Liberation Sans, monospace"
            .to_string(),
        ..Theme::default()
    }
}

fn cjk_editorial_theme() -> Theme {
    Theme {
        name: "cjk-editorial",
        aliases: &["zh-clean", "chinese-editorial", "feishu", "lark"],
        family: ThemeFamily::Cjk,
        description_en: "Modern Chinese doc aesthetic with 1.52x line height, generous padding, refined slate ink",
        description_zh: "现代中文文档风（飞书/Notion 风）：1.52 倍行高与宽裕内边距，中英混排舒展清晰",
        background: rgb(0xfdfdfb),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xffffff), rgb(0x7a8ba3), rgb(0x1f2937)),
            terminal: RoleColors::new(rgb(0xeef4ff), rgb(0x5b7fd4), rgb(0x1d4ed8)),
            decision: RoleColors::new(rgb(0xfef6e7), rgb(0xb0751e), rgb(0x8a5310)),
            datastore: RoleColors::new(rgb(0xecf7f2), rgb(0x3d866b), rgb(0x1f6b52)),
            subroutine: RoleColors::new(rgb(0xf4f2fc), rgb(0x7d6fbe), rgb(0x4c3d8f)),
        },
        node_stroke_width: 1.25,
        cluster_fill: rgba(0xf5f6f8, 200),
        cluster_stroke: rgb(0xd5dbe3),
        cluster_text: rgb(0x475569),
        cluster_stroke_width: 1.15,
        cluster_dash: None,
        cluster_radius: 12.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x64748b),
        edge_text: rgb(0x374151),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        muted_text: rgb(0x475569),
        label_background: rgba(0xffffff, 247),
        label_border: Some(rgb(0xe2e8f0)),
        label_padding: 1.5,
        label_radius: 11.0,
        line_height: 1.52,
        padding: 17.0,
        corner_radius: 8.0,
        font_family:
            "PingFang SC, Hiragino Sans GB, Noto Sans SC, Microsoft YaHei, Liberation Sans, sans-serif".to_string(),
        ..Theme::default()
    }
}

fn cjk_ink_theme() -> Theme {
    Theme {
        name: "cjk-ink",
        aliases: &["shuimo", "ink-wash", "ink", "rice-paper", "xuanzhi"],
        family: ThemeFamily::Cjk,
        description_en: "Chinese ink & rice-paper style with brush strokes and cinnabar seal-red accents (pairs with Kai fonts)",
        description_zh: "水墨宣纸风：温润宣纸底色、写意水墨笔触与朱砂印章红点缀，搭配楷体字体更佳",
        background: rgb(0xfaf6ee),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xfdfaf3), rgb(0x2b2a26), rgb(0x262420)),
            terminal: RoleColors::new(rgb(0xf6e6e1), rgb(0xb83b2e), rgb(0x8f241b)),
            decision: RoleColors::new(rgb(0xf7ebe4), rgb(0xb83b2e), rgb(0x7a1f16)),
            datastore: RoleColors::new(rgb(0xeef0e8), rgb(0x4f6252), rgb(0x2c3a2e)),
            subroutine: RoleColors::new(rgb(0xf1ede3), rgb(0x5c564a), rgb(0x2b2a26)),
        },
        node_stroke_width: 1.55,
        cluster_fill: rgba(0xf1eadb, 145),
        cluster_stroke: rgb(0xa89c85),
        cluster_text: rgb(0x575044),
        cluster_stroke_width: 1.25,
        cluster_dash: None,
        cluster_radius: 10.0,
        cluster_title_halo: true,
        cluster_header_left: true,
        edge_stroke: rgb(0x3d3a33),
        edge_text: rgb(0x2b2a26),
        edge_stroke_width: 1.5,
        arrowhead: ArrowStyle::Sketch,
        muted_text: rgb(0x575044),
        label_background: rgba(0xfaf6ee, 242),
        label_border: Some(rgb(0xc9bfa9)),
        label_padding: 1.5,
        label_radius: 10.0,
        line_height: 1.58,
        padding: 18.0,
        corner_radius: 3.0,
        font_family:
            "Kaiti SC, STKaiti, LXGW WenKai, KaiTi, Songti SC, Noto Serif SC, Liberation Sans, serif".to_string(),
        style: ThemeStyle::HandDrawn(SketchConfig {
            seed: 2026,
            roughness: 0.88,
            bowing: 0.75,
            overshoot: 1.5,
            fill_style: SketchFill::Solid,
            double_stroke: true,
        }),
        ..Theme::default()
    }
}

/// Returns all built-in theme presets grouped by [`ThemeFamily`] in display order.
pub fn builtin_themes() -> Vec<Theme> {
    let mut list = Vec::with_capacity(6 + IDE_PRESETS.len() + 4 + 2);
    list.push(Theme::default());
    list.push(editorial_theme());
    list.push(zinc_light_theme());
    list.push(zinc_dark_theme());
    list.push(graphite_theme());
    list.push(enterprise_theme());
    for spec in IDE_PRESETS {
        list.push(from_ide_spec(spec));
    }
    list.push(sketch_theme());
    list.push(sketch_dark_theme());
    list.push(blueprint_theme());
    list.push(terminal_theme());
    list.push(cjk_editorial_theme());
    list.push(cjk_ink_theme());
    list
}

/// Looks up a built-in theme by canonical name or alias (case-insensitive).
pub fn get_theme(name: &str) -> Option<Theme> {
    let key = name.trim().to_ascii_lowercase();
    builtin_themes()
        .into_iter()
        .find(|t| t.name == key || t.aliases.contains(&key.as_str()))
}

/// Resolves the effective theme for a diagram: base preset from `%%{init: {"theme": ...}}%%`
/// (falling back to `default`), with the diagram's `themeVariables` applied, then any
/// caller-supplied `override_theme`.
pub fn resolve_theme(
    init_theme: Option<&str>,
    init_vars: &[(String, String)],
    override_theme: Option<&Theme>,
) -> Theme {
    let mut base = if let Some(t) = override_theme {
        t.clone()
    } else if let Some(name) = init_theme {
        get_theme(name).unwrap_or_default()
    } else {
        Theme::default()
    };
    if !init_vars.is_empty() {
        base.apply_vars(init_vars);
    }
    base
}

/// Parses a custom `--theme-file` JSON document. Supports:
/// - `{"bg": "#1a1b26", "fg": "#a9b1d6", "accent": "#7aa2f7"}` (two-color derivation)
/// - `{"extends": "sketch", "roughness": 1.5, "primaryColor": "#fef3c7"}`
/// - `{"theme": "dark", "themeVariables": {"background": "#000"}}`
/// - flat theme variable objects (applied on top of `base_override` or `default`).
pub fn parse_theme_file(json: &str, base_override: Option<&Theme>) -> Result<Theme, String> {
    let val: Value = serde_json::from_str(json).map_err(|e| format!("invalid theme JSON: {e}"))?;
    if !val.is_object() {
        return Err("theme JSON must be an object".to_string());
    }
    let file_base = val
        .get("extends")
        .or_else(|| val.get("base"))
        .or_else(|| val.get("theme"))
        .and_then(Value::as_str);
    let mut vars = Vec::new();
    if let Some(tv) = val.get("themeVariables") {
        collect_scalar_vars(tv, &mut vars);
    }
    if let Some(ext) = val.get("grf") {
        collect_scalar_vars(ext, &mut vars);
    }
    collect_scalar_vars(&val, &mut vars);
    let has_two_color = vars.iter().any(|(k, _)| k == "fg")
        && vars.iter().any(|(k, _)| k == "bg" || k == "background");
    let mut theme = if let Some(t) = base_override {
        t.clone()
    } else if let Some(name) = file_base {
        get_theme(name).ok_or_else(|| format!("unknown base theme `{name}` in theme file"))?
    } else if has_two_color {
        Theme::from_bg_fg(
            Color::rgb(255, 255, 255),
            Color::rgb(0, 0, 0),
            ThemeDerivation::default(),
        )
    } else {
        Theme::default()
    };
    theme.apply_vars(&vars);
    Ok(theme)
}
