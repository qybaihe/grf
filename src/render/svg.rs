use crate::geom::{round2, Point, Rect};
use crate::scene::{Color, DrawGeometry, MarkerKind, PathCmd, Scene, ShapePrimitive, StrokeStyle};
use std::fmt::Write;

pub fn render_svg(scene: &Scene) -> String {
    let mut s = String::with_capacity(16384);
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="{ff}">"##,
        w = fmt_num(scene.width),
        h = fmt_num(scene.height),
        ff = escape_xml(&scene.font_family),
    );
    s.push('\n');
    let _ = write!(
        s,
        r##"  <rect width="100%" height="100%" fill="{}"/>"##,
        scene.background.to_css()
    );
    s.push('\n');

    if !scene.clusters.is_empty() {
        s.push_str("  <g class=\"clusters\">\n");
        for c in &scene.clusters {
            write_shape(&mut s, c, "cluster");
        }
        s.push_str("  </g>\n");
    }

    if !scene.edges.is_empty() {
        s.push_str("  <g class=\"edges\" fill=\"none\">\n");
        for e in &scene.edges {
            if e.invisible {
                continue;
            }
            let cmds = crate::render::edge_path_cmds(&e.points, e.curve);
            let _ = write!(
                s,
                r##"    <path id="edge-{}" class="edge" d="{}"{}/>"##,
                e.id,
                path_to_svg(&cmds),
                stroke_attrs(&e.stroke),
            );
            s.push('\n');
            if let Some(m) = &e.start_marker {
                write_marker(&mut s, m);
            }
            if let Some(m) = &e.end_marker {
                write_marker(&mut s, m);
            }
        }
        s.push_str("  </g>\n");
    }

    if !scene.nodes.is_empty() {
        s.push_str("  <g class=\"nodes\">\n");
        for n in &scene.nodes {
            write_shape(&mut s, n, "node");
        }
        s.push_str("  </g>\n");
    }

    if !scene.texts.is_empty() {
        s.push_str("  <g class=\"labels\">\n");
        for t in &scene.texts {
            if let Some(bg) = t.background {
                if bg.a > 0 {
                    let _ = write!(
                        s,
                        r##"    <rect x="{}" y="{}" width="{}" height="{}" rx="3" fill="{}"/>"##,
                        fmt_num(t.bounds.x),
                        fmt_num(t.bounds.y),
                        fmt_num(t.bounds.width),
                        fmt_num(t.bounds.height),
                        bg.to_css(),
                    );
                    s.push('\n');
                }
            }
            let id_attr = t
                .id
                .as_ref()
                .map(|id| format!(r##" id="label-{}""##, escape_xml(id)))
                .unwrap_or_default();
            let _ = write!(
                s,
                r##"    <text{} font-size="{}" fill="{}">"##,
                id_attr,
                fmt_num(t.font_size),
                t.color.to_css(),
            );
            for line in &t.lines {
                let _ = write!(
                    s,
                    r##"<tspan x="{}" y="{}">{}</tspan>"##,
                    fmt_num(line.x),
                    fmt_num(line.baseline_y),
                    escape_xml(&line.text),
                );
            }
            s.push_str("</text>\n");
        }
        s.push_str("  </g>\n");
    }
    s.push_str("</svg>\n");
    s
}

fn write_shape(s: &mut String, shape: &ShapePrimitive, class: &str) {
    let id_attr = shape
        .id
        .as_ref()
        .map(|id| format!(r##" id="{}""##, escape_xml(id)))
        .unwrap_or_default();
    let fill_attr = match shape.fill {
        Some(c) if c.a > 0 => format!(r##" fill="{}""##, c.to_css()),
        _ => " fill=\"none\"".to_string(),
    };
    let stroke_attr = shape
        .stroke
        .as_ref()
        .map(stroke_attrs)
        .unwrap_or_else(|| " stroke=\"none\"".to_string());

    match &shape.geometry {
        DrawGeometry::Rect { rect, rx } => {
            let _ = write!(
                s,
                r##"    <rect{} class="{}" x="{}" y="{}" width="{}" height="{}" rx="{}"{}{}/>"##,
                id_attr,
                class,
                fmt_num(rect.x),
                fmt_num(rect.y),
                fmt_num(rect.width),
                fmt_num(rect.height),
                fmt_num(*rx),
                fill_attr,
                stroke_attr,
            );
        }
        DrawGeometry::Polygon(pts) => {
            let points = pts
                .iter()
                .map(|p| format!("{},{}", fmt_num(p.x), fmt_num(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = write!(
                s,
                r##"    <polygon{} class="{}" points="{}"{}{}/>"##,
                id_attr, class, points, fill_attr, stroke_attr,
            );
        }
        DrawGeometry::Ellipse { center, rx, ry } => {
            let _ = write!(
                s,
                r##"    <ellipse{} class="{}" cx="{}" cy="{}" rx="{}" ry="{}"{}{}/>"##,
                id_attr,
                class,
                fmt_num(center.x),
                fmt_num(center.y),
                fmt_num(*rx),
                fmt_num(*ry),
                fill_attr,
                stroke_attr,
            );
        }
        DrawGeometry::Path(cmds) => {
            let _ = write!(
                s,
                r##"    <path{} class="{}" d="{}"{}{}/>"##,
                id_attr,
                class,
                path_to_svg(cmds),
                fill_attr,
                stroke_attr,
            );
        }
    }
    s.push('\n');
}

fn write_marker(s: &mut String, marker: &MarkerKind) {
    match marker {
        MarkerKind::Triangle { points: pts, fill } => {
            let points = pts
                .iter()
                .map(|p| format!("{},{}", fmt_num(p.x), fmt_num(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = writeln!(
                s,
                r##"    <polygon points="{points}" fill="{}" stroke="none"/>"##,
                fill.to_css()
            );
        }
        MarkerKind::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let _ = writeln!(
                s,
                r##"    <circle cx="{}" cy="{}" r="{}" fill="{}"{}/>"##,
                fmt_num(center.x),
                fmt_num(center.y),
                fmt_num(*radius),
                fill.to_css(),
                stroke_attrs(stroke),
            );
        }
        MarkerKind::Cross { a1, a2, b1, b2, stroke } => {
            let _ = writeln!(
                s,
                r##"    <path d="M{} {} L{} {} M{} {} L{} {}"{}/>"##,
                fmt_num(a1.x),
                fmt_num(a1.y),
                fmt_num(a2.x),
                fmt_num(a2.y),
                fmt_num(b1.x),
                fmt_num(b1.y),
                fmt_num(b2.x),
                fmt_num(b2.y),
                stroke_attrs(stroke),
            );
        }
    }
}

fn stroke_attrs(stroke: &StrokeStyle) -> String {
    let mut out = format!(
        r##" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round""##,
        stroke.color.to_css(),
        fmt_num(stroke.width),
    );
    if let Some(dash) = &stroke.dash {
        if !dash.is_empty() {
            let d = dash.iter().map(|&v| fmt_num(v)).collect::<Vec<_>>().join(",");
            let _ = write!(out, r##" stroke-dasharray="{d}""##);
        }
    }
    out
}

fn path_to_svg(cmds: &[PathCmd]) -> String {
    let mut d = String::new();
    for (i, cmd) in cmds.iter().enumerate() {
        if i > 0 {
            d.push(' ');
        }
        match cmd {
            PathCmd::MoveTo(p) => {
                let _ = write!(d, "M{} {}", fmt_num(p.x), fmt_num(p.y));
            }
            PathCmd::LineTo(p) => {
                let _ = write!(d, "L{} {}", fmt_num(p.x), fmt_num(p.y));
            }
            PathCmd::QuadTo(c, p) => {
                let _ = write!(
                    d,
                    "Q{} {} {} {}",
                    fmt_num(c.x),
                    fmt_num(c.y),
                    fmt_num(p.x),
                    fmt_num(p.y)
                );
            }
            PathCmd::CubicTo(c1, c2, p) => {
                let _ = write!(
                    d,
                    "C{} {} {} {} {} {}",
                    fmt_num(c1.x),
                    fmt_num(c1.y),
                    fmt_num(c2.x),
                    fmt_num(c2.y),
                    fmt_num(p.x),
                    fmt_num(p.y)
                );
            }
            PathCmd::Close => d.push('Z'),
        }
    }
    d
}

pub fn fmt_num(v: f64) -> String {
    let r = round2(v);
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        let s = format!("{r:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn point_to_svg(p: Point) -> String {
    format!("{},{}", fmt_num(p.x), fmt_num(p.y))
}

pub fn rect_to_svg(r: &Rect) -> String {
    format!(
        "x={} y={} w={} h={}",
        fmt_num(r.x),
        fmt_num(r.y),
        fmt_num(r.width),
        fmt_num(r.height)
    )
}

pub fn color_stroke(c: Color, w: f64) -> StrokeStyle {
    StrokeStyle {
        color: c,
        width: w,
        dash: None,
    }
}
