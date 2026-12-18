pub mod png;
pub mod svg;

use crate::ast::{Diagram, EdgeLine};
use crate::geom::{Point, Rect};
use crate::layout::LayoutResult;
use crate::scene::{
    build_edge_marker, curve_mode_from_str, shape_geometry, Color, CurveMode, DrawGeometry,
    EdgePrimitive, PathCmd, PositionedLine, Scene, ShapePrimitive, StrokeStyle, TextPrimitive, Theme,
};
use std::collections::BTreeMap;

pub fn build_scene(diagram: &Diagram, layout: &LayoutResult) -> Scene {
    build_scene_with_theme(diagram, layout, &Theme::default())
}

pub fn build_scene_with_theme(diagram: &Diagram, layout: &LayoutResult, theme: &Theme) -> Scene {
    let mut scene = Scene {
        width: layout.bounds.width,
        height: layout.bounds.height,
        background: theme.background,
        font_family: theme.font_family.clone(),
        clusters: Vec::new(),
        edges: Vec::new(),
        nodes: Vec::new(),
        texts: Vec::new(),
    };

    // Depth-sort clusters so outer clusters render beneath nested clusters.
    let depth_of = |id: &str| -> usize {
        let mut d = 0;
        let mut cur = diagram.subgraphs.iter().find(|s| s.id == id).and_then(|s| s.parent.as_deref());
        while let Some(p) = cur {
            d += 1;
            cur = diagram.subgraphs.iter().find(|s| s.id == p).and_then(|s| s.parent.as_deref());
        }
        d
    };
    let mut cluster_list: Vec<_> = layout.clusters.values().collect();
    cluster_list.sort_by_key(|c| (depth_of(&c.id), c.id.clone()));
    for cl in cluster_list {
        let style = diagram.subgraph_style(&cl.id);
        let fill = style
            .fill
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.cluster_fill);
        let stroke_color = style
            .stroke
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.cluster_stroke);
        let dash = style
            .stroke_dasharray
            .as_deref()
            .map(parse_dash)
            .or_else(|| Some(vec![5.0, 4.0]));
        scene.clusters.push(ShapePrimitive {
            id: Some(cl.id.clone()),
            geometry: DrawGeometry::Rect {
                rect: cl.rect,
                rx: 6.0,
            },
            fill: Some(fill),
            stroke: Some(StrokeStyle {
                color: stroke_color,
                width: style.stroke_width.unwrap_or(1.2),
                dash,
            }),
        });
        let text_color = style
            .color
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.cluster_text);
        let bounds = Rect::new(
            cl.title_origin.x,
            cl.title_origin.y,
            cl.title_text.width,
            cl.title_text.height,
        );
        scene.texts.push(TextPrimitive {
            id: Some(format!("{}:title", cl.id)),
            lines: centered_lines(&cl.title_text, bounds),
            font_size: cl.title_text.font_size,
            color: text_color,
            bounds,
            background: None,
        });
    }

    // Edges.
    for edge in &diagram.edges {
        let Some(el) = layout.edges.iter().find(|e| e.id == edge.id) else {
            continue;
        };
        let style = diagram.edge_styles.get(&edge.id).cloned().unwrap_or_default();
        let mut stroke_color = style
            .stroke
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.edge_stroke);
        let mut width = match edge.line {
            EdgeLine::Thick => 3.2,
            _ => 1.6,
        };
        if let Some(w) = style.stroke_width {
            width = w;
        }
        if let Some(extra_color) = style.extra.iter().find(|(k, _)| k == "stroke") {
            if let Some(c) = Color::parse(&extra_color.1) {
                stroke_color = c;
            }
        }
        let dash = if let Some(d) = &style.stroke_dasharray {
            Some(parse_dash(d))
        } else {
            match edge.line {
                EdgeLine::Dotted => Some(vec![4.0, 3.5]),
                _ => None,
            }
        };
        let stroke = StrokeStyle {
            color: stroke_color,
            width,
            dash,
        };
        let (start_marker, start_trim) = build_edge_marker(
            edge.head_start,
            el.points[0],
            Point::new(-el.start_tangent.x, -el.start_tangent.y),
            &stroke,
            theme.background,
        );
        let (end_marker, end_trim) = build_edge_marker(
            edge.head_end,
            *el.points.last().unwrap(),
            el.end_tangent,
            &stroke,
            theme.background,
        );
        let trimmed = trim_polyline(&el.points, start_trim, end_trim);
        let curve = curve_mode_from_str(&diagram.config.curve);
        scene.edges.push(EdgePrimitive {
            id: edge.id,
            from: edge.from.clone(),
            to: edge.to.clone(),
            points: trimmed,
            curve,
            stroke,
            start_marker,
            end_marker,
            invisible: edge.line == EdgeLine::Invisible,
        });

        if let (Some(tl), Some(lr)) = (&el.label, el.label_rect) {
            let text_color = style
                .color
                .as_deref()
                .and_then(Color::parse)
                .unwrap_or(theme.edge_text);
            let bg = style
                .fill
                .as_deref()
                .and_then(Color::parse)
                .unwrap_or(theme.label_background);
            scene.texts.push(TextPrimitive {
                id: Some(format!("edge:{}:label", edge.id)),
                lines: centered_lines(tl, lr),
                font_size: tl.font_size,
                color: text_color,
                bounds: lr,
                background: Some(bg),
            });
        }
    }

    // Nodes.
    for node in &diagram.nodes {
        let Some(nl) = layout.nodes.get(&node.id) else {
            continue;
        };
        let style = diagram.node_style(&node.id);
        let fill = style
            .fill
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.node_fill);
        let stroke_color = style
            .stroke
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.node_stroke);
        let stroke = StrokeStyle {
            color: stroke_color,
            width: style.stroke_width.unwrap_or(theme.node_stroke_width),
            dash: style.stroke_dasharray.as_deref().map(parse_dash),
        };
        let geoms = shape_geometry(node.shape, &nl.rect);
        for (gi, geom) in geoms.into_iter().enumerate() {
            let is_decorative = gi > 0;
            scene.nodes.push(ShapePrimitive {
                id: if gi == 0 { Some(node.id.clone()) } else { None },
                geometry: geom,
                fill: if is_decorative { None } else { Some(fill) },
                stroke: Some(stroke.clone()),
            });
        }
        let text_color = style
            .color
            .as_deref()
            .and_then(Color::parse)
            .unwrap_or(theme.node_text);
        let bounds = Rect::new(
            nl.text_origin.x,
            nl.text_origin.y,
            nl.text.width,
            nl.text.height,
        );
        scene.texts.push(TextPrimitive {
            id: Some(node.id.clone()),
            lines: centered_lines(&nl.text, bounds),
            font_size: nl.text.font_size,
            color: text_color,
            bounds,
            background: None,
        });
    }

    scene
}

fn centered_lines(tl: &crate::font::TextLayout, bounds: Rect) -> Vec<PositionedLine> {
    let cx = bounds.x + bounds.width * 0.5;
    tl.lines
        .iter()
        .map(|l| PositionedLine {
            text: l.text.clone(),
            x: cx - l.width * 0.5,
            baseline_y: bounds.y + l.baseline_y,
            width: l.width,
        })
        .collect()
}

pub fn parse_dash(s: &str) -> Vec<f64> {
    let vals: Vec<f64> = s
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .filter_map(|t| t.trim_end_matches("px").parse::<f64>().ok())
        .filter(|&v| v > 0.0)
        .collect();
    if vals.is_empty() {
        vec![5.0, 4.0]
    } else if vals.len() % 2 == 1 {
        let mut doubled = vals.clone();
        doubled.extend(vals);
        doubled
    } else {
        vals
    }
}

fn trim_polyline(pts: &[Point], start_trim: f64, end_trim: f64) -> Vec<Point> {
    let mut clean: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in pts {
        if clean.last().map(|q| q.dist(p) > 1e-5).unwrap_or(true) {
            clean.push(p);
        }
    }
    if clean.len() < 2 {
        return clean;
    }
    let total: f64 = clean.windows(2).map(|w| w[0].dist(w[1])).sum();
    if total <= start_trim + end_trim + 1.0 {
        return clean;
    }
    let clip_start = |pts: &[Point], d: f64| -> Vec<Point> {
        if d <= 1e-4 {
            return pts.to_vec();
        }
        let mut rem = d;
        let mut out = Vec::new();
        let mut i = 0;
        while i + 1 < pts.len() {
            let len = pts[i].dist(pts[i + 1]);
            if len < 1e-6 {
                i += 1;
                continue;
            }
            if rem >= len {
                rem -= len;
                i += 1;
                continue;
            }
            out.push(pts[i].lerp(pts[i + 1], rem / len));
            out.extend_from_slice(&pts[i + 1..]);
            break;
        }
        if out.is_empty() {
            pts.to_vec()
        } else {
            out
        }
    };
    let first = clip_start(&clean, start_trim);
    let rev: Vec<Point> = first.iter().rev().copied().collect();
    let mut second = clip_start(&rev, end_trim);
    second.reverse();
    second
}

pub fn edge_path_cmds(pts: &[Point], curve: CurveMode) -> Vec<PathCmd> {
    if pts.is_empty() {
        return Vec::new();
    }
    let mut dedup: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in pts {
        if dedup.last().map(|q| q.dist(p) > 1e-4).unwrap_or(true) {
            dedup.push(p);
        }
    }
    let pts = dedup.as_slice();
    if pts.len() == 1 {
        return vec![PathCmd::MoveTo(pts[0])];
    }
    if pts.len() == 1 {
        return vec![PathCmd::MoveTo(pts[0])];
    }
    let mut cmds = vec![PathCmd::MoveTo(pts[0])];
    match curve {
        CurveMode::Linear => {
            for &p in &pts[1..] {
                cmds.push(PathCmd::LineTo(p));
            }
        }
        CurveMode::Step => {
            for w in pts.windows(2) {
                let mid = w[0].lerp(w[1], 0.5);
                let (p1, p2) = if (w[0].x - w[1].x).abs() < 1.0 {
                    (Point::new(w[0].x, mid.y), Point::new(w[1].x, mid.y))
                } else {
                    (Point::new(mid.x, w[0].y), Point::new(mid.x, w[1].y))
                };
                cmds.push(PathCmd::LineTo(p1));
                cmds.push(PathCmd::LineTo(p2));
                cmds.push(PathCmd::LineTo(w[1]));
            }
        }
        CurveMode::Rounded => {
            let radius = 8.0f64;
            for i in 1..pts.len() {
                if i + 1 == pts.len() {
                    cmds.push(PathCmd::LineTo(pts[i]));
                } else {
                    let a = pts[i - 1];
                    let b = pts[i];
                    let c = pts[i + 1];
                    let d_ab = a.dist(b);
                    let d_bc = b.dist(c);
                    if d_ab < 1e-4 || d_bc < 1e-4 {
                        continue;
                    }
                    let r = radius.min(d_ab * 0.45).min(d_bc * 0.45);
                    let u_ab = Point::new((a.x - b.x) / d_ab, (a.y - b.y) / d_ab);
                    let u_bc = Point::new((c.x - b.x) / d_bc, (c.y - b.y) / d_bc);
                    let p_in = Point::new(b.x + u_ab.x * r, b.y + u_ab.y * r);
                    let p_out = Point::new(b.x + u_bc.x * r, b.y + u_bc.y * r);
                    cmds.push(PathCmd::LineTo(p_in));
                    cmds.push(PathCmd::QuadTo(b, p_out));
                }
            }
        }
        CurveMode::Smooth => {
            let n = pts.len();
            for i in 0..n - 1 {
                let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
                let p1 = pts[i];
                let p2 = pts[i + 1];
                let p3 = if i + 2 < n { pts[i + 2] } else { pts[n - 1] };
                let c1 = Point::new(p1.x + (p2.x - p0.x) / 6.0, p1.y + (p2.y - p0.y) / 6.0);
                let c2 = Point::new(p2.x - (p3.x - p1.x) / 6.0, p2.y - (p3.y - p1.y) / 6.0);
                cmds.push(PathCmd::CubicTo(c1, c2, p2));
            }
        }
    }
    cmds
}

pub fn build_node_index(scene: &Scene) -> BTreeMap<String, Rect> {
    let mut map = BTreeMap::new();
    for t in &scene.texts {
        if let Some(id) = &t.id {
            if !id.ends_with(":title") && !id.ends_with(":label") {
                map.insert(id.clone(), t.bounds);
            }
        }
    }
    map
}
