use crate::ast::{ArrowHead, NodeShape};
use crate::geom::{Point, Rect};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn parse(input: &str) -> Option<Self> {
        let s = input.trim().to_ascii_lowercase();
        if s == "none" || s == "transparent" {
            return Some(Self::rgba(0, 0, 0, 0));
        }
        if let Some(hex) = s.strip_prefix('#') {
            return match hex.len() {
                3 => {
                    let r = u8::from_str_radix(&hex[0..1], 16).ok()?;
                    let g = u8::from_str_radix(&hex[1..2], 16).ok()?;
                    let b = u8::from_str_radix(&hex[2..3], 16).ok()?;
                    Some(Self::rgb(r * 17, g * 17, b * 17))
                }
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    Some(Self::rgb(r, g, b))
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                    Some(Self::rgba(r, g, b, a))
                }
                _ => None,
            };
        }
        if let Some(inner) = s.strip_prefix("rgba(").and_then(|x| x.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() == 4 {
                let r = parts[0].parse().ok()?;
                let g = parts[1].parse().ok()?;
                let b = parts[2].parse().ok()?;
                let a_f: f64 = crate::geom::parse_decimal(parts[3])?;
                return Some(Self::rgba(
                    r,
                    g,
                    b,
                    (a_f.clamp(0.0, 1.0) * 255.0).round() as u8,
                ));
            }
        }
        if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                let r = parts[0].parse().ok()?;
                let g = parts[1].parse().ok()?;
                let b = parts[2].parse().ok()?;
                return Some(Self::rgb(r, g, b));
            }
        }
        named_color(&s)
    }

    pub fn to_css(self) -> String {
        if self.a == 0 {
            "none".to_string()
        } else if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!(
                "rgba({},{},{},{})",
                self.r,
                self.g,
                self.b,
                crate::geom::fmt_fixed(self.a as f64 / 255.0, 3)
            )
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_css())
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::rgb(255, 255, 255)
    }
}

fn named_color(s: &str) -> Option<Color> {
    let c = match s {
        "black" => Color::rgb(0, 0, 0),
        "white" => Color::rgb(255, 255, 255),
        "red" => Color::rgb(220, 38, 38),
        "green" => Color::rgb(22, 163, 74),
        "blue" => Color::rgb(37, 99, 235),
        "yellow" => Color::rgb(250, 204, 21),
        "orange" => Color::rgb(234, 88, 12),
        "purple" => Color::rgb(147, 51, 234),
        "pink" => Color::rgb(236, 72, 153),
        "gray" | "grey" => Color::rgb(107, 114, 128),
        "lightgray" | "lightgrey" => Color::rgb(211, 211, 211),
        "darkgray" | "darkgrey" => Color::rgb(75, 85, 99),
        "lightblue" => Color::rgb(173, 216, 230),
        "lightgreen" => Color::rgb(144, 238, 144),
        "lightyellow" => Color::rgb(255, 255, 224),
        "cyan" | "aqua" => Color::rgb(6, 182, 212),
        "magenta" | "fuchsia" => Color::rgb(217, 70, 239),
        "teal" => Color::rgb(20, 184, 166),
        "navy" => Color::rgb(30, 58, 138),
        "gold" => Color::rgb(234, 179, 8),
        "coral" => Color::rgb(255, 127, 80),
        "salmon" => Color::rgb(250, 128, 114),
        "khaki" => Color::rgb(240, 230, 140),
        "lavender" => Color::rgb(230, 230, 250),
        "ivory" => Color::rgb(255, 255, 240),
        "beige" => Color::rgb(245, 245, 220),
        "brown" => Color::rgb(165, 42, 42),
        "crimson" => Color::rgb(220, 20, 60),
        "indigo" => Color::rgb(79, 70, 229),
        "violet" => Color::rgb(238, 130, 238),
        "tomato" => Color::rgb(255, 99, 71),
        "steelblue" => Color::rgb(70, 130, 180),
        "skyblue" => Color::rgb(135, 206, 235),
        "seagreen" => Color::rgb(46, 139, 87),
        "olive" => Color::rgb(128, 128, 0),
        _ => return None,
    };
    Some(c)
}

pub use crate::theme::{ArrowStyle, GridStyle, SketchConfig, Theme, ThemeStyle};

#[derive(Debug, Clone)]
pub struct StrokeStyle {
    pub color: Color,
    pub width: f64,
    pub dash: Option<Vec<f64>>,
}

#[derive(Debug, Clone)]
pub enum PathCmd {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),
    CubicTo(Point, Point, Point),
    Close,
}

#[derive(Debug, Clone)]
pub enum DrawGeometry {
    Rect { rect: Rect, rx: f64 },
    Polygon(Vec<Point>),
    Ellipse { center: Point, rx: f64, ry: f64 },
    Path(Vec<PathCmd>),
}

#[derive(Debug, Clone)]
pub struct ShapePrimitive {
    pub id: Option<String>,
    pub geometry: DrawGeometry,
    pub fill: Option<Color>,
    pub stroke: Option<StrokeStyle>,
}

#[derive(Debug, Clone)]
pub struct PositionedLine {
    pub text: String,
    pub x: f64,
    pub baseline_y: f64,
    pub width: f64,
}

#[derive(Debug, Clone)]
pub struct TextPrimitive {
    pub id: Option<String>,
    pub lines: Vec<PositionedLine>,
    pub font_size: f64,
    pub color: Color,
    pub bounds: Rect,
    pub background: Option<Color>,
    pub label_pad_x: f64,
    pub label_pad_y: f64,
    pub label_radius: f64,
    pub label_border: Option<StrokeStyle>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveMode {
    Linear,
    Rounded,
    Smooth,
    Step,
}

#[derive(Debug, Clone)]
pub enum MarkerKind {
    Triangle {
        points: Vec<Point>,
        fill: Color,
    },
    Circle {
        center: Point,
        radius: f64,
        fill: Color,
        stroke: StrokeStyle,
    },
    Cross {
        a1: Point,
        a2: Point,
        b1: Point,
        b2: Point,
        stroke: StrokeStyle,
    },
}

#[derive(Debug, Clone)]
pub struct EdgePrimitive {
    pub id: usize,
    pub from: String,
    pub to: String,
    pub points: Vec<Point>,
    pub curve: CurveMode,
    pub stroke: StrokeStyle,
    pub start_marker: Option<MarkerKind>,
    pub end_marker: Option<MarkerKind>,
    pub invisible: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub width: f64,
    pub height: f64,
    pub background: Color,
    pub font_family: String,
    pub grid: Option<GridStyle>,
    pub sketch: Option<SketchConfig>,
    pub cluster_dots: Option<Color>,
    pub outer_frame: Option<Color>,
    /// Cluster rectangles back-to-front (outer clusters first).
    pub clusters: Vec<ShapePrimitive>,
    pub edges: Vec<EdgePrimitive>,
    pub nodes: Vec<ShapePrimitive>,
    pub texts: Vec<TextPrimitive>,
}

pub fn curve_mode_from_str(s: &str) -> CurveMode {
    match s.trim().to_ascii_lowercase().as_str() {
        "linear" => CurveMode::Linear,
        "basis" | "cardinal" | "catmullrom" | "smooth" | "natural" | "monotonex" | "monotoney" => {
            CurveMode::Smooth
        }
        "step" | "stepbefore" | "stepafter" => CurveMode::Step,
        _ => CurveMode::Rounded,
    }
}

pub fn build_edge_marker(
    head: ArrowHead,
    tip: Point,
    tangent: Point,
    stroke: &StrokeStyle,
    fill_bg: Color,
) -> (Option<MarkerKind>, f64) {
    build_edge_marker_styled(head, tip, tangent, stroke, fill_bg, ArrowStyle::Filled)
}

pub fn build_edge_marker_styled(
    head: ArrowHead,
    tip: Point,
    tangent: Point,
    stroke: &StrokeStyle,
    fill_bg: Color,
    arrow_style: ArrowStyle,
) -> (Option<MarkerKind>, f64) {
    let tx = tangent.x;
    let ty = tangent.y;
    let nx = -ty;
    let ny = tx;
    match head {
        ArrowHead::None => (None, 0.0),
        ArrowHead::Arrow if arrow_style != ArrowStyle::Filled => {
            let len = 9.5f64.max(stroke.width * 3.6);
            let half = 4.4f64.max(stroke.width * 1.75);
            let base = Point::new(tip.x - tx * len, tip.y - ty * len);
            let left = Point::new(base.x + nx * half, base.y + ny * half);
            let right = Point::new(base.x - nx * half, base.y - ny * half);
            (
                Some(MarkerKind::Cross {
                    a1: left,
                    a2: tip,
                    b1: tip,
                    b2: right,
                    stroke: StrokeStyle {
                        color: stroke.color,
                        width: stroke.width.max(1.35),
                        dash: None,
                    },
                }),
                2.0,
            )
        }
        ArrowHead::Arrow => {
            let len = 9.0f64.max(stroke.width * 3.0);
            let half = 4.2f64.max(stroke.width * 1.5);
            let base = Point::new(tip.x - tx * len, tip.y - ty * len);
            let p1 = Point::new(base.x + nx * half, base.y + ny * half);
            let p2 = Point::new(base.x - nx * half, base.y - ny * half);
            (
                Some(MarkerKind::Triangle {
                    points: vec![tip, p1, p2],
                    fill: stroke.color,
                }),
                1.5,
            )
        }
        ArrowHead::Circle => {
            let r = 4.0f64.max(stroke.width * 1.4);
            let center = Point::new(tip.x - tx * r, tip.y - ty * r);
            (
                Some(MarkerKind::Circle {
                    center,
                    radius: r,
                    fill: fill_bg,
                    stroke: StrokeStyle {
                        color: stroke.color,
                        width: stroke.width.max(1.2),
                        dash: None,
                    },
                }),
                2.0 * r,
            )
        }
        ArrowHead::Cross => {
            let half = 4.5f64;
            let c = Point::new(tip.x - tx * half, tip.y - ty * half);
            let diag = std::f64::consts::FRAC_1_SQRT_2;
            let d1x = (tx * diag + nx * diag) * half;
            let d1y = (ty * diag + ny * diag) * half;
            let d2x = (tx * diag - nx * diag) * half;
            let d2y = (ty * diag - ny * diag) * half;
            (
                Some(MarkerKind::Cross {
                    a1: Point::new(c.x - d1x, c.y - d1y),
                    a2: Point::new(c.x + d1x, c.y + d1y),
                    b1: Point::new(c.x - d2x, c.y - d2y),
                    b2: Point::new(c.x + d2x, c.y + d2y),
                    stroke: StrokeStyle {
                        color: stroke.color,
                        width: stroke.width.max(1.4),
                        dash: None,
                    },
                }),
                2.0 * half,
            )
        }
    }
}

pub fn shape_geometry(shape: NodeShape, rect: &Rect) -> Vec<DrawGeometry> {
    shape_geometry_with_radius(shape, rect, 0.0)
}

pub fn shape_geometry_with_radius(
    shape: NodeShape,
    rect: &Rect,
    corner_radius: f64,
) -> Vec<DrawGeometry> {
    let c = rect.center();
    let l = rect.x;
    let r = rect.right();
    let t = rect.y;
    let b = rect.bottom();
    let w = rect.width;
    let h = rect.height;
    match shape {
        NodeShape::Rect => vec![DrawGeometry::Rect {
            rect: *rect,
            rx: corner_radius.max(0.0),
        }],
        NodeShape::Round => vec![DrawGeometry::Rect {
            rect: *rect,
            rx: (h * 0.18).min(10.0).max(corner_radius),
        }],
        NodeShape::Stadium => vec![DrawGeometry::Rect {
            rect: *rect,
            rx: h * 0.5,
        }],
        NodeShape::Subroutine => {
            let bar = 8.0;
            vec![
                DrawGeometry::Rect {
                    rect: *rect,
                    rx: 0.0,
                },
                DrawGeometry::Path(vec![
                    PathCmd::MoveTo(Point::new(l + bar, t)),
                    PathCmd::LineTo(Point::new(l + bar, b)),
                    PathCmd::MoveTo(Point::new(r - bar, t)),
                    PathCmd::LineTo(Point::new(r - bar, b)),
                ]),
            ]
        }
        NodeShape::Circle => vec![DrawGeometry::Ellipse {
            center: c,
            rx: w * 0.5,
            ry: h * 0.5,
        }],
        NodeShape::DoubleCircle => vec![
            DrawGeometry::Ellipse {
                center: c,
                rx: w * 0.5,
                ry: h * 0.5,
            },
            DrawGeometry::Ellipse {
                center: c,
                rx: (w * 0.5 - 6.0).max(2.0),
                ry: (h * 0.5 - 6.0).max(2.0),
            },
        ],
        NodeShape::Cylinder => {
            let rx = w * 0.5;
            let ry = (h * 0.14).max(7.0);
            let k = 0.55228475;
            let top_cy = t + ry;
            let bot_cy = b - ry;
            let mut cmds = vec![
                PathCmd::MoveTo(Point::new(l, top_cy)),
                PathCmd::LineTo(Point::new(l, bot_cy)),
                // Bottom half ellipse (left -> right through bottom).
                PathCmd::CubicTo(
                    Point::new(l, bot_cy + ry * k),
                    Point::new(c.x - rx * k, b),
                    Point::new(c.x, b),
                ),
                PathCmd::CubicTo(
                    Point::new(c.x + rx * k, b),
                    Point::new(r, bot_cy + ry * k),
                    Point::new(r, bot_cy),
                ),
                PathCmd::LineTo(Point::new(r, top_cy)),
                // Top half ellipse (right -> left through top).
                PathCmd::CubicTo(
                    Point::new(r, top_cy - ry * k),
                    Point::new(c.x + rx * k, t),
                    Point::new(c.x, t),
                ),
                PathCmd::CubicTo(
                    Point::new(c.x - rx * k, t),
                    Point::new(l, top_cy - ry * k),
                    Point::new(l, top_cy),
                ),
                PathCmd::Close,
            ];
            let _ = &mut cmds;
            let body = DrawGeometry::Path(cmds);
            // Separate top full ellipse stroke so the cylinder lid is visible.
            let lid = DrawGeometry::Path(vec![
                PathCmd::MoveTo(Point::new(l, top_cy)),
                PathCmd::CubicTo(
                    Point::new(l, top_cy + ry * k),
                    Point::new(c.x - rx * k, top_cy + ry),
                    Point::new(c.x, top_cy + ry),
                ),
                PathCmd::CubicTo(
                    Point::new(c.x + rx * k, top_cy + ry),
                    Point::new(r, top_cy + ry * k),
                    Point::new(r, top_cy),
                ),
            ]);
            vec![body, lid]
        }
        _ => vec![DrawGeometry::Polygon(crate::shape::shape_polygon(
            shape, rect,
        ))],
    }
}
