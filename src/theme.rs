//! Built-in theme presets, semantic node-role palettes, Mermaid `themeVariables`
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

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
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
    pub edge_stroke: Color,
    pub edge_text: Color,
    pub edge_stroke_width: f64,
    pub edge_dash: Option<Vec<f64>>,
    pub arrowhead: ArrowStyle,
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
    fn default() -> Self {
        let ink = Color::rgb(19, 19, 19);
        Self {
            name: "default",
            aliases: &["mermaid"],
            description_en: "Refined Mermaid-compatible lavender palette (backward compatible)",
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
            edge_stroke: Color::rgb(51, 51, 51),
            edge_text: ink,
            edge_stroke_width: 1.6,
            edge_dash: None,
            arrowhead: ArrowStyle::Filled,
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
    pub fn apply_vars(&mut self, vars: &[(String, String)]) {
        let mut explicit_bg = false;
        for (k, raw) in vars {
            let v = raw.trim();
            let num = || v.trim_end_matches("px").trim().parse::<f64>().ok();
            let col = || Color::parse(v);
            match k.as_str() {
                "background" => {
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
                "primaryTextColor" | "nodeTextColor" => {
                    if let Some(c) = col() {
                        self.roles.default.text = c;
                        self.roles.terminal.text = c;
                        self.roles.decision.text = c;
                        self.roles.datastore.text = c;
                        self.roles.subroutine.text = c;
                        self.edge_text = c;
                        self.cluster_text = c;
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
                "cornerRadius" => {
                    if let Some(r) = num() {
                        if (0.0..=40.0).contains(&r) {
                            self.corner_radius = r;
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
                "clusterDash" => self.cluster_dash = Some(parse_dash(v)),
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

fn sketch_theme() -> Theme {
    let ink = rgb(0x1e1e1e);
    Theme {
        name: "sketch",
        aliases: &["hand-drawn", "handdrawn", "excalidraw", "rough"],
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
        cluster_dash: Some(vec![6.0, 4.0]),
        cluster_radius: 8.0,
        edge_stroke: rgb(0x343a40),
        edge_text: ink,
        edge_stroke_width: 1.65,
        arrowhead: ArrowStyle::Sketch,
        label_background: rgba(0xfffdf8, 245),
        label_border: None,
        label_padding: 3.0,
        label_radius: 4.0,
        line_height: 1.38,
        padding: 14.0,
        corner_radius: 3.0,
        style: ThemeStyle::HandDrawn(SketchConfig::default()),
        ..Theme::default()
    }
}

fn minimal_theme() -> Theme {
    Theme {
        name: "minimal",
        aliases: &["notion", "linear", "neutral", "base"],
        description_en: "Notion/Linear-inspired neutral off-white canvas, crisp zinc borders, subtle blue decisions",
        description_zh: "Notion / Linear 极简中性风：米白画布、干净浅灰描边、克制淡蓝决策节点",
        background: rgb(0xfafafa),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xffffff), rgb(0xd4d4d8), rgb(0x18181b)),
            terminal: RoleColors::new(rgb(0xf4f4f5), rgb(0xa1a1aa), rgb(0x18181b)),
            decision: RoleColors::new(rgb(0xeff6ff), rgb(0x60a5fa), rgb(0x1d4ed8)),
            datastore: RoleColors::new(rgb(0xf8fafc), rgb(0x94a3b8), rgb(0x334155)),
            subroutine: RoleColors::new(rgb(0xfafaf9), rgb(0xa8a29e), rgb(0x292524)),
        },
        node_stroke_width: 1.25,
        cluster_fill: rgba(0xf4f4f5, 185),
        cluster_stroke: rgb(0xe4e4e7),
        cluster_text: rgb(0x52525b),
        cluster_stroke_width: 1.15,
        cluster_dash: Some(vec![4.0, 4.0]),
        cluster_radius: 10.0,
        edge_stroke: rgb(0x71717a),
        edge_text: rgb(0x3f3f46),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        label_background: rgba(0xfafafa, 246),
        label_border: Some(rgb(0xe4e4e7)),
        label_padding: 2.5,
        label_radius: 4.0,
        font_size: 15.5,
        line_height: 1.36,
        padding: 13.5,
        corner_radius: 7.0,
        ..Theme::default()
    }
}

fn dark_theme() -> Theme {
    Theme {
        name: "dark",
        aliases: &["midnight", "github-dark"],
        description_en: "GitHub-dark canvas with high-contrast slate borders, muted indigo/teal fills, readable halos",
        description_zh: "GitHub Dark 深色画布，高对比石板灰描边、柔和靛蓝/青碧填充，边标签清晰可读",
        background: rgb(0x0d1117),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0x1c2230), rgb(0x536580), rgb(0xe6edf3)),
            terminal: RoleColors::new(rgb(0x23233d), rgb(0x7c74e0), rgb(0xe6e8ff)),
            decision: RoleColors::new(rgb(0x19323b), rgb(0x3bbdb8), rgb(0xd8f5f3)),
            datastore: RoleColors::new(rgb(0x1b2d27), rgb(0x4dab88), rgb(0xdcf5ea)),
            subroutine: RoleColors::new(rgb(0x2a2536), rgb(0x9481c4), rgb(0xede9fe)),
        },
        node_stroke_width: 1.35,
        cluster_fill: rgba(0x161b22, 190),
        cluster_stroke: rgb(0x30363d),
        cluster_text: rgb(0x9da7b3),
        cluster_stroke_width: 1.2,
        cluster_dash: Some(vec![6.0, 4.0]),
        cluster_radius: 9.0,
        edge_stroke: rgb(0x919dab),
        edge_text: rgb(0xc9d1d9),
        edge_stroke_width: 1.5,
        arrowhead: ArrowStyle::Open,
        label_background: rgba(0x0d1117, 244),
        label_border: Some(rgb(0x30363d)),
        label_padding: 3.0,
        label_radius: 4.0,
        font_size: 15.5,
        line_height: 1.38,
        padding: 13.5,
        corner_radius: 6.0,
        ..Theme::default()
    }
}

fn blueprint_theme() -> Theme {
    Theme {
        name: "blueprint",
        aliases: &["engineering", "schematic"],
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
        cluster_radius: 3.0,
        edge_stroke: rgb(0xa5d8f3),
        edge_text: rgb(0xe0f2fe),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        label_background: rgba(0x0f2a43, 242),
        label_border: Some(rgb(0x2b5b84)),
        label_padding: 2.5,
        label_radius: 2.0,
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

fn enterprise_theme() -> Theme {
    Theme {
        name: "enterprise",
        aliases: &["colorful", "semantic", "forest"],
        description_en:
            "Colorblind-safe semantic pastel palette per node role, ideal for architecture diagrams",
        description_zh:
            "色盲友好语义化 pastel 配色：按节点角色区分流程、决策、存储与起止，适合架构图",
        background: rgb(0xfcfcfd),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xe8f1fb), rgb(0x3b82c4), rgb(0x1e3a5f)),
            terminal: RoleColors::new(rgb(0xe6e4f7), rgb(0x6366a8), rgb(0x2c2a5e)),
            decision: RoleColors::new(rgb(0xfdf0d5), rgb(0xd99a26), rgb(0x6b4708)),
            datastore: RoleColors::new(rgb(0xdff2e6), rgb(0x3d9970), rgb(0x174a32)),
            subroutine: RoleColors::new(rgb(0xf3e8f6), rgb(0x9b6baf), rgb(0x4a235a)),
        },
        node_stroke_width: 1.4,
        cluster_fill: rgba(0xf1f5f9, 190),
        cluster_stroke: rgb(0x94a3b8),
        cluster_text: rgb(0x334155),
        cluster_stroke_width: 1.2,
        cluster_dash: Some(vec![5.0, 4.0]),
        cluster_radius: 8.0,
        edge_stroke: rgb(0x475569),
        edge_text: rgb(0x334155),
        edge_stroke_width: 1.55,
        arrowhead: ArrowStyle::Filled,
        label_background: rgba(0xffffff, 246),
        label_border: Some(rgb(0xe2e8f0)),
        label_padding: 2.5,
        label_radius: 4.0,
        line_height: 1.38,
        padding: 13.5,
        corner_radius: 5.0,
        ..Theme::default()
    }
}

fn cjk_editorial_theme() -> Theme {
    Theme {
        name: "cjk-editorial",
        aliases: &["zh-clean", "feishu", "lark", "editorial"],
        description_en: "Modern Chinese doc aesthetic with 1.52x line height, generous padding, refined slate ink",
        description_zh: "现代中文文档风（飞书/Notion 风）：1.52 倍行高与宽裕内边距，中英混排舒展清晰",
        background: rgb(0xfdfdfb),
        roles: NodeRoles {
            default: RoleColors::new(rgb(0xffffff), rgb(0x94a3b8), rgb(0x1f2937)),
            terminal: RoleColors::new(rgb(0xeef4ff), rgb(0x6488d8), rgb(0x1d4ed8)),
            decision: RoleColors::new(rgb(0xfef6e7), rgb(0xd9963b), rgb(0x8a5310)),
            datastore: RoleColors::new(rgb(0xecf7f2), rgb(0x4da184), rgb(0x1f6b52)),
            subroutine: RoleColors::new(rgb(0xf4f2fc), rgb(0x8b7ec8), rgb(0x4c3d8f)),
        },
        node_stroke_width: 1.25,
        cluster_fill: rgba(0xf5f6f8, 200),
        cluster_stroke: rgb(0xd5dbe3),
        cluster_text: rgb(0x475569),
        cluster_stroke_width: 1.15,
        cluster_dash: Some(vec![5.0, 4.0]),
        cluster_radius: 10.0,
        edge_stroke: rgb(0x64748b),
        edge_text: rgb(0x374151),
        edge_stroke_width: 1.45,
        arrowhead: ArrowStyle::Open,
        label_background: rgba(0xfdfdfb, 247),
        label_border: Some(rgb(0xe5e7eb)),
        label_padding: 3.0,
        label_radius: 5.0,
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
        aliases: &["shuimo", "ink", "rice-paper", "xuanzhi"],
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
        cluster_dash: Some(vec![6.0, 4.0]),
        cluster_radius: 6.0,
        edge_stroke: rgb(0x3d3a33),
        edge_text: rgb(0x2b2a26),
        edge_stroke_width: 1.5,
        arrowhead: ArrowStyle::Sketch,
        label_background: rgba(0xfaf6ee, 238),
        label_border: None,
        label_padding: 3.0,
        label_radius: 4.0,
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

/// Returns all eight built-in theme presets in display order.
pub fn builtin_themes() -> Vec<Theme> {
    let mut list = vec![
        Theme::default(),
        sketch_theme(),
        minimal_theme(),
        dark_theme(),
        blueprint_theme(),
        enterprise_theme(),
        cjk_editorial_theme(),
        cjk_ink_theme(),
    ];
    for t in &mut list[1..] {
        t.cluster_title_halo = true;
    }
    list
}

/// Looks up a built-in theme by canonical name or alias (case-insensitive).
pub fn get_theme(name: &str) -> Option<Theme> {
    let key = name.trim().to_ascii_lowercase();
    let mut found = builtin_themes()
        .into_iter()
        .find(|t| t.name == key || t.aliases.contains(&key.as_str()));
    if let Some(t) = &mut found {
        if t.name != "default" {
            t.cluster_title_halo = true;
        }
    }
    found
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
    let mut theme = if let Some(t) = base_override {
        t.clone()
    } else if let Some(name) = file_base {
        get_theme(name).ok_or_else(|| format!("unknown base theme `{name}` in theme file"))?
    } else {
        Theme::default()
    };
    theme.apply_json(&val);
    Ok(theme)
}
