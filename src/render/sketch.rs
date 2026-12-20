//! Deterministic, pure-Rust hand-drawn ("sketch" / Excalidraw-like) geometry engine.
//!
//! All pseudo-randomness uses SplitMix64 seeded by `theme.seed` mixed with a stable
//! FNV-1a hash of the element identifier, guaranteeing byte-identical output across
//! repeated runs and between native and `wasm32-unknown-unknown` targets.
//!
//! Output is expressed in shared [`PathCmd`] vectors consumed identically by both the
//! SVG and tiny-skia PNG renderers.

use crate::geom::{Point, Rect};
use crate::scene::{Color, DrawGeometry, MarkerKind, PathCmd, StrokeStyle};
use crate::theme::{SketchConfig, SketchFill};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        mix64(self.0)
    }

    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }

    /// Uniform value in `[-1, 1)`.
    #[inline]
    pub fn signed(&mut self) -> f64 {
        self.next_f64() * 2.0 - 1.0
    }
}

#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// Stable 64-bit FNV-1a hash, independent of Rust's randomized `Hash` implementation.
pub fn stable_hash(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[inline]
pub fn element_seed(theme_seed: u64, key: &str, salt: u64) -> u64 {
    mix64(theme_seed ^ stable_hash(key.as_bytes()) ^ mix64(salt.wrapping_add(0x517cc1b727220a95)))
}

#[derive(Debug, Clone)]
pub struct SketchStroke {
    pub cmds: Vec<PathCmd>,
    pub color: Color,
    pub width: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SketchShape {
    pub fill: Option<(Vec<PathCmd>, Color)>,
    pub hatch: Option<SketchStroke>,
    pub strokes: Vec<SketchStroke>,
}

#[inline]
fn with_alpha(c: Color, factor: f64) -> Color {
    Color::rgba(
        c.r,
        c.g,
        c.b,
        ((c.a as f64 * factor).round().clamp(0.0, 255.0)) as u8,
    )
}

/// Converts a polyline into a smooth C1-continuous chain of quadratic Beziers.
/// Interior tangents are computed from neighboring points so no sharp kinks appear.
fn smooth_spline_cmds(pts: &[Point], tension: f64) -> Vec<PathCmd> {
    if pts.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(pts.len() * 2);
    out.push(PathCmd::MoveTo(pts[0]));
    if pts.len() == 1 {
        return out;
    }
    if pts.len() == 2 {
        let mid = pts[0].lerp(pts[1], 0.5);
        out.push(PathCmd::QuadTo(mid, pts[1]));
        return out;
    }
    for i in 1..pts.len() - 1 {
        let prev = pts[i - 1];
        let cur = pts[i];
        let next = pts[i + 1];
        let dx = next.x - prev.x;
        let dy = next.y - prev.y;
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let ux = dx / len;
        let uy = dy / len;
        let d_prev = cur.dist(prev);
        let d_next = cur.dist(next);
        let c_in = Point::new(cur.x - ux * d_prev * tension, cur.y - uy * d_prev * tension);
        let c_out = Point::new(cur.x + ux * d_next * tension, cur.y + uy * d_next * tension);
        out.push(PathCmd::QuadTo(c_in, cur));
        if i + 2 == pts.len() {
            out.push(PathCmd::QuadTo(c_out, next));
        }
    }
    out
}

/// Generates a single hand-drawn stroke between `a` and `b`, with optional corner
/// overshoot at each end and low-frequency perpendicular wobble.
pub fn rough_segment_cmds(
    a: Point,
    b: Point,
    cfg: &SketchConfig,
    rng: &mut SplitMix64,
    over_a: f64,
    over_b: f64,
    wobble_scale: f64,
) -> Vec<PathCmd> {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-4 {
        return vec![PathCmd::MoveTo(a)];
    }
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let r = cfg.roughness * wobble_scale;

    let oa = if over_a > 0.0 {
        rng.next_f64() * over_a * r.min(1.8)
    } else {
        0.0
    };
    let ob = if over_b > 0.0 {
        rng.next_f64() * over_b * r.min(1.8)
    } else {
        0.0
    };
    let end_jitter = (r * 0.28).min(0.65);
    let p0 = Point::new(
        a.x - ux * oa + rng.signed() * end_jitter,
        a.y - uy * oa + rng.signed() * end_jitter,
    );
    let p1 = Point::new(
        b.x + ux * ob + rng.signed() * end_jitter,
        b.y + uy * ob + rng.signed() * end_jitter,
    );
    let eff_len = len + oa + ob;
    if eff_len < 5.0 || r < 0.02 {
        return vec![PathCmd::MoveTo(p0), PathCmd::LineTo(p1)];
    }

    let spans = if eff_len < 85.0 {
        1
    } else if eff_len < 210.0 {
        2
    } else {
        ((eff_len / 110.0).ceil() as usize).clamp(2, 5)
    };
    let bow = rng.signed() * cfg.bowing * r * 0.85;
    let mut pts = Vec::with_capacity(spans + 2);
    pts.push(p0);
    for i in 1..=spans {
        let base_t = i as f64 / (spans + 1) as f64;
        let t = (base_t + rng.signed() * 0.06 / spans as f64).clamp(0.12, 0.88);
        // Envelope keeps wobble gentle near endpoints so ports stay visually attached.
        let env = (PI * base_t).sin().max(0.35);
        let normal_off = (rng.signed() * r * 0.85 + bow) * env;
        let px = a.x + dx * t + nx * normal_off;
        let py = a.y + dy * t + ny * normal_off;
        pts.push(Point::new(px, py));
    }
    pts.push(p1);
    smooth_spline_cmds(&pts, 0.42)
}

/// Smooth closed spline through `pts` (used for rounded rects, stadiums, circles).
fn closed_smooth_cmds(pts: &[Point]) -> Vec<PathCmd> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let mid = |a: Point, b: Point| a.lerp(b, 0.5);
    let start = mid(pts[n - 1], pts[0]);
    let mut out = Vec::with_capacity(n + 2);
    out.push(PathCmd::MoveTo(start));
    for i in 0..n {
        let cur = pts[i];
        let next = pts[(i + 1) % n];
        out.push(PathCmd::QuadTo(cur, mid(cur, next)));
    }
    out.push(PathCmd::Close);
    out
}

fn perimeter_points(geom: &DrawGeometry) -> Vec<Point> {
    match geom {
        DrawGeometry::Rect { rect, rx } => {
            let l = rect.x;
            let r = rect.right();
            let t = rect.y;
            let b = rect.bottom();
            let rad = rx.max(0.0).min(rect.width * 0.5).min(rect.height * 0.5);
            if rad <= 0.5 {
                return vec![
                    Point::new(l, t),
                    Point::new(r, t),
                    Point::new(r, b),
                    Point::new(l, b),
                ];
            }
            let straight_len =
                (rect.width - 2.0 * rad).max(0.0) + (rect.height - 2.0 * rad).max(0.0);
            let arc_segs = if rad > rect.height * 0.42 { 7 } else { 4 };
            let corners = [
                (Point::new(r - rad, t + rad), -PI * 0.5),
                (Point::new(r - rad, b - rad), 0.0),
                (Point::new(l + rad, b - rad), PI * 0.5),
                (Point::new(l + rad, t + rad), PI),
            ];
            let side_subdiv = ((straight_len * 0.5) / 70.0).floor() as usize;
            let mut pts = Vec::with_capacity(4 * (arc_segs + 1 + side_subdiv));
            for (ci, (c, start)) in corners.iter().enumerate() {
                for i in 0..=arc_segs {
                    let th = start + (PI * 0.5) * (i as f64 / arc_segs as f64);
                    pts.push(Point::new(c.x + rad * th.cos(), c.y + rad * th.sin()));
                }
                let next_c = corners[(ci + 1) % 4].0;
                let next_start = corners[(ci + 1) % 4].1;
                let p_end_arc = pts.last().copied().unwrap();
                let p_next_arc = Point::new(
                    next_c.x + rad * next_start.cos(),
                    next_c.y + rad * next_start.sin(),
                );
                for s in 1..=side_subdiv {
                    pts.push(p_end_arc.lerp(p_next_arc, s as f64 / (side_subdiv + 1) as f64));
                }
            }
            pts
        }
        DrawGeometry::Polygon(pts) => pts.clone(),
        DrawGeometry::Ellipse { center, rx, ry } => {
            let n = (((rx + ry) * 0.35).ceil() as usize).clamp(18, 40);
            (0..n)
                .map(|i| {
                    let th = TAU * (i as f64 / n as f64);
                    Point::new(center.x + rx * th.cos(), center.y + ry * th.sin())
                })
                .collect()
        }
        DrawGeometry::Path(cmds) => flatten_cmds(cmds),
    }
}

pub fn flatten_cmds(cmds: &[PathCmd]) -> Vec<Point> {
    let mut out = Vec::new();
    let mut cur = Point::new(0.0, 0.0);
    let mut start = cur;
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(p) => {
                cur = p;
                start = p;
                out.push(p);
            }
            PathCmd::LineTo(p) => {
                let steps = ((cur.dist(p) / 28.0).ceil() as usize).clamp(1, 12);
                for s in 1..=steps {
                    out.push(cur.lerp(p, s as f64 / steps as f64));
                }
                cur = p;
            }
            PathCmd::QuadTo(c, p) => {
                let approx = cur.dist(c) + c.dist(p);
                let steps = ((approx / 10.0).ceil() as usize).clamp(4, 20);
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let u = 1.0 - t;
                    out.push(Point::new(
                        u * u * cur.x + 2.0 * u * t * c.x + t * t * p.x,
                        u * u * cur.y + 2.0 * u * t * c.y + t * t * p.y,
                    ));
                }
                cur = p;
            }
            PathCmd::CubicTo(c1, c2, p) => {
                let approx = cur.dist(c1) + c1.dist(c2) + c2.dist(p);
                let steps = ((approx / 10.0).ceil() as usize).clamp(6, 28);
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let u = 1.0 - t;
                    out.push(Point::new(
                        u * u * u * cur.x
                            + 3.0 * u * u * t * c1.x
                            + 3.0 * u * t * t * c2.x
                            + t * t * t * p.x,
                        u * u * u * cur.y
                            + 3.0 * u * u * t * c1.y
                            + 3.0 * u * t * t * c2.y
                            + t * t * t * p.y,
                    ));
                }
                cur = p;
            }
            PathCmd::Close => {
                if cur.dist(start) > 1e-4 {
                    out.push(start);
                }
                cur = start;
            }
        }
    }
    out
}

fn pass_strokes<F>(
    cfg: &SketchConfig,
    style: &StrokeStyle,
    seed: u64,
    is_dashed: bool,
    mut gen: F,
) -> Vec<SketchStroke>
where
    F: FnMut(&mut SplitMix64, f64, f64) -> Vec<PathCmd>,
{
    let passes = if cfg.double_stroke && cfg.roughness > 0.15 && !is_dashed {
        2
    } else {
        1
    };
    let mut out = Vec::with_capacity(passes);
    for pass in 0..passes {
        let mut rng = SplitMix64(mix64(seed ^ (pass as u64).wrapping_mul(0x9e3779b97f4a7c15)));
        let (wobble, width_mul, alpha_mul) = if pass == 0 {
            (1.0, 1.0, 1.0)
        } else {
            (1.25, 0.68, 0.52)
        };
        let cmds = gen(&mut rng, wobble, width_mul);
        if !cmds.is_empty() {
            out.push(SketchStroke {
                cmds,
                color: if pass == 0 {
                    style.color
                } else {
                    with_alpha(style.color, alpha_mul)
                },
                width: (style.width * width_mul).max(0.55),
            });
        }
    }
    out
}

fn sharp_polygon_strokes(
    pts: &[Point],
    cfg: &SketchConfig,
    style: &StrokeStyle,
    seed: u64,
    overshoot: f64,
) -> Vec<SketchStroke> {
    let is_dashed = style.dash.is_some();
    pass_strokes(cfg, style, seed, is_dashed, |rng, wobble, _| {
        let mut cmds = Vec::with_capacity(pts.len() * 5);
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let seg = rough_segment_cmds(a, b, cfg, rng, overshoot, overshoot, wobble);
            cmds.extend(seg);
        }
        cmds
    })
}

fn curved_loop_strokes(
    pts: &[Point],
    cfg: &SketchConfig,
    style: &StrokeStyle,
    seed: u64,
    is_ellipse: bool,
) -> Vec<SketchStroke> {
    let is_dashed = style.dash.is_some();
    pass_strokes(cfg, style, seed, is_dashed, |rng, wobble, _| {
        if pts.is_empty() {
            return Vec::new();
        }
        let amp = cfg.roughness * wobble * 0.55;
        let cx = pts.iter().map(|p| p.x).sum::<f64>() / pts.len() as f64;
        let cy = pts.iter().map(|p| p.y).sum::<f64>() / pts.len() as f64;
        let rot = if is_ellipse {
            rng.signed() * 0.08 * cfg.roughness
        } else {
            0.0
        };
        let mut jittered: Vec<Point> = pts
            .iter()
            .map(|p| {
                let dx = p.x - cx;
                let dy = p.y - cy;
                let rx = dx * rot.cos() - dy * rot.sin();
                let ry = dx * rot.sin() + dy * rot.cos();
                let scale = 1.0 + rng.signed() * 0.012 * amp;
                Point::new(
                    cx + rx * scale + rng.signed() * amp * 0.45,
                    cy + ry * scale + rng.signed() * amp * 0.45,
                )
            })
            .collect();
        if is_ellipse && jittered.len() > 3 {
            // Slight pen overlap at closure, characteristic of hand-drawn circles.
            jittered.push(jittered[0]);
            jittered.push(jittered[1].lerp(jittered[2], 0.35));
            return smooth_spline_cmds(&jittered, 0.42);
        }
        closed_smooth_cmds(&jittered)
    })
}

/// Generates optional hachure / zigzag fill strokes clipped to the shape's polygon.
pub fn hachure_stroke(
    poly: &[Point],
    cfg: &SketchConfig,
    seed: u64,
    color: Color,
    spacing: f64,
) -> Option<SketchStroke> {
    if poly.len() < 3 {
        return None;
    }
    let angle = -41.0f64.to_radians();
    let (ca, sa) = (angle.cos(), angle.sin());
    let rot: Vec<Point> = poly
        .iter()
        .map(|p| Point::new(p.x * ca - p.y * sa, p.x * sa + p.y * ca))
        .collect();
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    for p in &rot {
        y_min = y_min.min(p.y);
        y_max = y_max.max(p.y);
        x_min = x_min.min(p.x);
        x_max = x_max.max(p.x);
    }
    let inset = 3.0;
    if y_max - y_min < 8.0 || x_max - x_min < 8.0 {
        return None;
    }
    let mut rng = SplitMix64(mix64(seed ^ 0x68bc21eb));
    let step = spacing.max(4.5);
    let mut y = y_min + inset + rng.next_f64() * step;
    let zigzag = cfg.fill_style == SketchFill::Zigzag;
    let mut cmds = Vec::new();
    let mut prev_span: Option<(Point, Point)> = None;
    let mut xs = Vec::with_capacity(8);
    while y < y_max - inset {
        xs.clear();
        for i in 0..rot.len() {
            let a = rot[i];
            let b = rot[(i + 1) % rot.len()];
            if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                let t = (y - a.y) / (b.y - a.y);
                xs.push(a.x + (b.x - a.x) * t);
            }
        }
        for i in 1..xs.len() {
            let mut j = i;
            while j > 0 && xs[j] < xs[j - 1] {
                xs.swap(j, j - 1);
                j -= 1;
            }
        }
        let mut spans = Vec::new();
        for pair in xs.as_chunks::<2>().0 {
            let x0 = pair[0] + inset;
            let x1 = pair[1] - inset;
            if x1 - x0 > 2.5 {
                let back = |x: f64| Point::new(x * ca + y * sa, -x * sa + y * ca);
                spans.push((back(x0), back(x1)));
            }
        }
        let had_span = !spans.is_empty();
        for (p0, p1) in spans {
            if zigzag {
                if let Some((_, prev_end)) = prev_span {
                    cmds.extend(rough_segment_cmds(
                        prev_end, p0, cfg, &mut rng, 0.0, 0.0, 0.45,
                    ));
                } else {
                    cmds.push(PathCmd::MoveTo(p0));
                }
                let mut seg = rough_segment_cmds(p0, p1, cfg, &mut rng, 0.0, 0.0, 0.5);
                if let Some(first) = seg.first_mut() {
                    *first = PathCmd::LineTo(p0);
                }
                cmds.extend(seg);
                prev_span = Some((p0, p1));
            } else {
                cmds.extend(rough_segment_cmds(p0, p1, cfg, &mut rng, 0.0, 0.0, 0.5));
            }
        }
        if zigzag && !had_span {
            prev_span = None;
        }
        y += step + rng.signed() * step * 0.12;
    }
    if cmds.is_empty() {
        return None;
    }
    Some(SketchStroke {
        cmds,
        color: with_alpha(color, 0.22),
        width: 0.8,
    })
}

/// Converts any node/cluster [`DrawGeometry`] into a hand-drawn [`SketchShape`].
pub fn sketch_shape(
    key: &str,
    salt: u64,
    geom: &DrawGeometry,
    fill: Option<Color>,
    stroke: Option<&StrokeStyle>,
    cfg: &SketchConfig,
    is_cluster: bool,
) -> SketchShape {
    let seed = element_seed(cfg.seed, key, salt);
    let mut out = SketchShape::default();
    if let Some(c) = fill {
        if c.a > 0 {
            if cfg.fill_style == SketchFill::Solid || is_cluster {
                out.fill = Some((exact_fill_cmds(geom), c));
            } else {
                let poly = perimeter_points(geom);
                out.hatch =
                    hachure_stroke(&poly, cfg, seed, stroke.map(|s| s.color).unwrap_or(c), 8.0);
            }
        }
    }
    let Some(st) = stroke else {
        return out;
    };
    if st.color.a == 0 || st.width <= 0.0 {
        return out;
    }
    out.strokes = match geom {
        DrawGeometry::Rect { rect, rx } => {
            if *rx <= 1.0 {
                let pts = rect.corners();
                let over = if is_cluster { 0.0 } else { cfg.overshoot };
                sharp_polygon_strokes(&pts, cfg, st, seed, over)
            } else {
                let pts = perimeter_points(geom);
                curved_loop_strokes(&pts, cfg, st, seed, false)
            }
        }
        DrawGeometry::Polygon(pts) => {
            let over = if is_cluster { 0.0 } else { cfg.overshoot };
            sharp_polygon_strokes(pts, cfg, st, seed, over)
        }
        DrawGeometry::Ellipse { .. } => {
            let pts = perimeter_points(geom);
            curved_loop_strokes(&pts, cfg, st, seed, true)
        }
        DrawGeometry::Path(cmds) => sketch_open_path(key, salt ^ 0x22, cmds, st, cfg),
    };
    out
}

/// Exact (unjittered) fill path so pastel fills align cleanly inside sketchy outlines.
fn exact_fill_cmds(geom: &DrawGeometry) -> Vec<PathCmd> {
    match geom {
        DrawGeometry::Rect { rect, rx } => rounded_rect_cmds(rect, *rx),
        DrawGeometry::Polygon(pts) => {
            let mut out = Vec::with_capacity(pts.len() + 2);
            if let Some(&first) = pts.first() {
                out.push(PathCmd::MoveTo(first));
                for &p in &pts[1..] {
                    out.push(PathCmd::LineTo(p));
                }
                out.push(PathCmd::Close);
            }
            out
        }
        DrawGeometry::Ellipse { center, rx, ry } => ellipse_cmds(*center, *rx, *ry),
        DrawGeometry::Path(cmds) => cmds.clone(),
    }
}

#[inline(never)]
pub fn sketch_pill(
    key: &str,
    salt: u64,
    rect: Rect,
    rx: f64,
    bg: Color,
    border: &StrokeStyle,
    cfg: &SketchConfig,
) -> SketchShape {
    sketch_shape(
        key,
        0x500 + salt,
        &DrawGeometry::Rect { rect, rx },
        Some(bg),
        Some(border),
        &soft_pill_cfg(cfg),
        true,
    )
}

fn soft_pill_cfg(cfg: &SketchConfig) -> SketchConfig {
    SketchConfig {
        roughness: cfg.roughness * 0.45,
        bowing: cfg.bowing * 0.4,
        overshoot: 0.0,
        double_stroke: false,
        ..*cfg
    }
}

pub fn rounded_rect_cmds(rect: &Rect, rx: f64) -> Vec<PathCmd> {
    let r = rx.max(0.0).min(rect.width * 0.5).min(rect.height * 0.5);
    let l = rect.x;
    let t = rect.y;
    let rt = rect.right();
    let b = rect.bottom();
    if r <= 1e-4 {
        return vec![
            PathCmd::MoveTo(Point::new(l, t)),
            PathCmd::LineTo(Point::new(rt, t)),
            PathCmd::LineTo(Point::new(rt, b)),
            PathCmd::LineTo(Point::new(l, b)),
            PathCmd::Close,
        ];
    }
    vec![
        PathCmd::MoveTo(Point::new(l + r, t)),
        PathCmd::LineTo(Point::new(rt - r, t)),
        PathCmd::QuadTo(Point::new(rt, t), Point::new(rt, t + r)),
        PathCmd::LineTo(Point::new(rt, b - r)),
        PathCmd::QuadTo(Point::new(rt, b), Point::new(rt - r, b)),
        PathCmd::LineTo(Point::new(l + r, b)),
        PathCmd::QuadTo(Point::new(l, b), Point::new(l, b - r)),
        PathCmd::LineTo(Point::new(l, t + r)),
        PathCmd::QuadTo(Point::new(l, t), Point::new(l + r, t)),
        PathCmd::Close,
    ]
}

fn ellipse_cmds(c: Point, rx: f64, ry: f64) -> Vec<PathCmd> {
    let k = 0.55228475;
    vec![
        PathCmd::MoveTo(Point::new(c.x + rx, c.y)),
        PathCmd::CubicTo(
            Point::new(c.x + rx, c.y + ry * k),
            Point::new(c.x + rx * k, c.y + ry),
            Point::new(c.x, c.y + ry),
        ),
        PathCmd::CubicTo(
            Point::new(c.x - rx * k, c.y + ry),
            Point::new(c.x - rx, c.y + ry * k),
            Point::new(c.x - rx, c.y),
        ),
        PathCmd::CubicTo(
            Point::new(c.x - rx, c.y - ry * k),
            Point::new(c.x - rx * k, c.y - ry),
            Point::new(c.x, c.y - ry),
        ),
        PathCmd::CubicTo(
            Point::new(c.x + rx * k, c.y - ry),
            Point::new(c.x + rx, c.y - ry * k),
            Point::new(c.x + rx, c.y),
        ),
        PathCmd::Close,
    ]
}

/// Converts an open/closed command path (edges, subroutine bars, cylinder lids) into
/// sketchy strokes while keeping endpoints anchored within a tiny tolerance.
pub fn sketch_open_path(
    key: &str,
    salt: u64,
    cmds: &[PathCmd],
    style: &StrokeStyle,
    cfg: &SketchConfig,
) -> Vec<SketchStroke> {
    let seed = element_seed(cfg.seed, key, salt);
    // Split into subpaths so `MoveTo` segments (e.g. subroutine double-bars) remain separate.
    let mut subpaths: Vec<Vec<PathCmd>> = Vec::new();
    for cmd in cmds {
        if matches!(cmd, PathCmd::MoveTo(_)) || subpaths.is_empty() {
            subpaths.push(Vec::new());
        }
        subpaths.last_mut().unwrap().push(cmd.clone());
    }
    let is_dashed = style.dash.is_some();
    let mut out = Vec::new();
    for (si, sub) in subpaths.iter().enumerate() {
        let sub_seed = mix64(seed ^ (si as u64).wrapping_mul(0x85ebca6b));
        let mut strokes = pass_strokes(cfg, style, sub_seed, is_dashed, |rng, wobble, _| {
            if let [PathCmd::MoveTo(a), PathCmd::LineTo(b)] = sub.as_slice() {
                let (a, b) = (*a, *b);
                let over = cfg.overshoot * 0.6;
                return rough_segment_cmds(a, b, cfg, rng, over, over, wobble);
            }
            let pts = flatten_cmds(sub);
            if pts.len() < 2 {
                return Vec::new();
            }
            let r = cfg.roughness * wobble;
            let amp = (r * 0.65).min(1.4);
            let n = pts.len();
            let mut jittered = Vec::with_capacity(n);
            for (i, &p) in pts.iter().enumerate() {
                let prev = pts[i.saturating_sub(1)];
                let next = pts[(i + 1).min(n - 1)];
                let dx = next.x - prev.x;
                let dy = next.y - prev.y;
                let l = (dx * dx + dy * dy).sqrt().max(1e-6);
                let nx = -dy / l;
                let ny = dx / l;
                let (j_perp, j_along) = if i == 0 || i + 1 == n {
                    (rng.signed() * r * 0.16, rng.signed() * r * 0.16)
                } else {
                    (rng.signed() * amp, rng.signed() * amp * 0.25)
                };
                jittered.push(Point::new(
                    p.x + nx * j_perp + (dx / l) * j_along,
                    p.y + ny * j_perp + (dy / l) * j_along,
                ));
            }
            smooth_spline_cmds(&jittered, 0.42)
        });
        out.append(&mut strokes);
    }
    out
}

/// Double-border outer frame commands (used by the `terminal` theme), inset 5px and 10px.
pub fn outer_frame_cmds(width: f64, height: f64) -> Vec<PathCmd> {
    let mut out = Vec::with_capacity(10);
    if width < 32.0 || height < 32.0 {
        return out;
    }
    for inset in [5.0, 10.0] {
        out.push(PathCmd::MoveTo(Point::new(inset, inset)));
        out.push(PathCmd::LineTo(Point::new(width - inset, inset)));
        out.push(PathCmd::LineTo(Point::new(width - inset, height - inset)));
        out.push(PathCmd::LineTo(Point::new(inset, height - inset)));
        out.push(PathCmd::Close);
    }
    out
}

/// Dotted cluster fill commands (used by the `terminal` theme). Each dot is a
/// tiny round-capped segment so SVG and tiny-skia rasterize identical circles.
pub fn dot_grid_cmds(rect: &Rect, spacing: f64) -> Vec<PathCmd> {
    let mut out = Vec::new();
    let l = rect.x + 10.0;
    let r = rect.right() - 10.0;
    let t = rect.y + 10.0;
    let b = rect.bottom() - 10.0;
    if r <= l || b <= t {
        return out;
    }
    let step = spacing.max(6.0);
    let mut y = t;
    while y <= b {
        let mut x = l;
        while x <= r {
            out.push(PathCmd::MoveTo(Point::new(x, y)));
            out.push(PathCmd::LineTo(Point::new(x + 0.01, y)));
            x += step;
        }
        y += step;
    }
    out
}

/// Builds minor and major drafting-grid paths shared by SVG and PNG renderers.
pub fn grid_path_cmds(
    width: f64,
    height: f64,
    grid: &crate::theme::GridStyle,
) -> (Vec<PathCmd>, Vec<PathCmd>) {
    let mut minor = Vec::new();
    let mut major = Vec::new();
    let step = grid.spacing.max(4.0);
    let every = grid.major_every.max(1);
    let mut idx = 1usize;
    let mut x = step;
    while x < width - 0.5 {
        let dst = if idx.is_multiple_of(every) {
            &mut major
        } else {
            &mut minor
        };
        dst.push(PathCmd::MoveTo(Point::new(x, 0.0)));
        dst.push(PathCmd::LineTo(Point::new(x, height)));
        idx += 1;
        x = idx as f64 * step;
    }
    idx = 1;
    let mut y = step;
    while y < height - 0.5 {
        let dst = if idx.is_multiple_of(every) {
            &mut major
        } else {
            &mut minor
        };
        dst.push(PathCmd::MoveTo(Point::new(0.0, y)));
        dst.push(PathCmd::LineTo(Point::new(width, y)));
        idx += 1;
        y = idx as f64 * step;
    }
    (minor, major)
}

/// Converts an edge marker into hand-drawn strokes (and optional fill).
pub fn sketch_marker(
    key: &str,
    salt: u64,
    marker: &MarkerKind,
    cfg: &SketchConfig,
) -> (Option<(Vec<PathCmd>, Color)>, Vec<SketchStroke>) {
    let seed = element_seed(cfg.seed, key, salt);
    match marker {
        MarkerKind::Triangle { points, fill } => {
            if points.len() < 3 {
                return (None, Vec::new());
            }
            let tip = points[0];
            let p1 = points[1];
            let p2 = points[2];
            let st = StrokeStyle {
                color: *fill,
                width: 1.45,
                dash: None,
            };
            let strokes = pass_strokes(cfg, &st, seed, false, |rng, wobble, _| {
                let mut cmds = rough_segment_cmds(p1, tip, cfg, rng, 0.0, 0.5, wobble);
                cmds.extend(rough_segment_cmds(tip, p2, cfg, rng, 0.5, 0.0, wobble));
                cmds
            });
            (None, strokes)
        }
        MarkerKind::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let geom = DrawGeometry::Ellipse {
                center: *center,
                rx: *radius,
                ry: *radius,
            };
            let s = sketch_shape(
                key,
                salt ^ 0x78,
                &geom,
                Some(*fill),
                Some(stroke),
                cfg,
                false,
            );
            (s.fill, s.strokes)
        }
        MarkerKind::Cross {
            a1,
            a2,
            b1,
            b2,
            stroke,
        } => {
            let cmds = vec![
                PathCmd::MoveTo(*a1),
                PathCmd::LineTo(*a2),
                PathCmd::MoveTo(*b1),
                PathCmd::LineTo(*b2),
            ];
            let st = StrokeStyle {
                dash: None,
                ..stroke.clone()
            };
            (None, sketch_open_path(key, salt ^ 0x79, &cmds, &st, cfg))
        }
    }
}
