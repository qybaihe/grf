use crate::geom::{Point, Rect};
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

    if let Some(grid) = &scene.grid {
        let (minor, major) = crate::render::sketch::grid_path_cmds(scene.width, scene.height, grid);
        for (cmds, col, w) in [
            (minor, grid.minor_color, 0.7),
            (major, grid.major_color, 1.0),
        ] {
            if !cmds.is_empty() {
                let _ = writeln!(
                    s,
                    r##"  <path class="grid" d="{}" fill="none" stroke="{}" stroke-width="{}"/>"##,
                    path_to_svg(&cmds),
                    col.to_css(),
                    fmt_num(w),
                );
            }
        }
    }

    if !scene.clusters.is_empty() {
        s.push_str("  <g class=\"clusters\">\n");
        for (i, c) in scene.clusters.iter().enumerate() {
            if let (Some(col), DrawGeometry::Rect { rect, .. }) = (scene.cluster_dots, &c.geometry)
            {
                let dots = crate::render::sketch::dot_grid_cmds(rect, 10.0);
                let _ = writeln!(
                    s,
                    r##"    <path class="cluster-dots" d="{}" fill="none"{}/>"##,
                    path_to_svg(&dots),
                    stroke_attrs(&StrokeStyle {
                        color: col,
                        width: 1.6,
                        dash: None
                    }),
                );
            }
            if let Some(cfg) = &scene.sketch {
                write_sketch_shape(&mut s, c, i, cfg, "cluster", true);
            } else {
                write_shape(&mut s, c, "cluster");
            }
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
            if let Some(cfg) = &scene.sketch {
                let key = format!("edge:{}:{}:{}", e.id, e.from, e.to);
                for st in crate::render::sketch::sketch_open_path(&key, 0x33, &cmds, &e.stroke, cfg)
                {
                    let _ = writeln!(
                        s,
                        r##"    <path class="edge" d="{}"{}/>"##,
                        path_to_svg(&st.cmds),
                        stroke_attrs(&StrokeStyle {
                            color: st.color,
                            width: st.width,
                            dash: e.stroke.dash.clone()
                        }),
                    );
                }
                for (mi, m) in [&e.start_marker, &e.end_marker].into_iter().enumerate() {
                    if let Some(m) = m {
                        write_sketch_marker(&mut s, &key, mi as u64, m, cfg);
                    }
                }
            } else {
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
        }
        s.push_str("  </g>\n");
    }

    if !scene.nodes.is_empty() {
        s.push_str("  <g class=\"nodes\">\n");
        for (i, n) in scene.nodes.iter().enumerate() {
            if let Some(cfg) = &scene.sketch {
                write_sketch_shape(&mut s, n, i, cfg, "node", false);
            } else {
                write_shape(&mut s, n, "node");
            }
        }
        s.push_str("  </g>\n");
    }

    if !scene.texts.is_empty() {
        s.push_str("  <g class=\"labels\">\n");
        for (ti, t) in scene.texts.iter().enumerate() {
            if let Some(bg) = t.background {
                if bg.a > 0 {
                    let px = t.label_pad_x;
                    let py = t.label_pad_y;
                    let rect = Rect::new(
                        t.bounds.x - px,
                        t.bounds.y - py,
                        t.bounds.width + px * 2.0,
                        t.bounds.height + py * 2.0,
                    );
                    if let (Some(cfg), Some(border)) = (&scene.sketch, &t.label_border) {
                        let sk = crate::render::sketch::sketch_pill(
                            t.id.as_deref().unwrap_or("pill"),
                            ti as u64,
                            rect,
                            t.label_radius,
                            bg,
                            border,
                            cfg,
                        );
                        if let Some((cmds, col)) = sk.fill {
                            let _ = writeln!(
                                s,
                                r##"    <path class="label-bg" d="{}" fill="{}" stroke="none"/>"##,
                                path_to_svg(&cmds),
                                col.to_css(),
                            );
                        }
                        for st in sk.strokes {
                            let _ = writeln!(
                                s,
                                r##"    <path class="label-border" d="{}" fill="none"{}/>"##,
                                path_to_svg(&st.cmds),
                                stroke_attrs(&StrokeStyle {
                                    color: st.color,
                                    width: st.width,
                                    dash: None,
                                }),
                            );
                        }
                    } else {
                        let stroke_attr = t
                            .label_border
                            .as_ref()
                            .map(stroke_attrs)
                            .unwrap_or_default();
                        let _ = write!(
                            s,
                            r##"    <rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"{}/>"##,
                            fmt_num(rect.x),
                            fmt_num(rect.y),
                            fmt_num(rect.width),
                            fmt_num(rect.height),
                            fmt_num(t.label_radius),
                            bg.to_css(),
                            stroke_attr,
                        );
                        s.push('\n');
                    }
                }
            }
            let id_attr =
                t.id.as_ref()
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
    if let Some(col) = scene.outer_frame {
        let cmds = crate::render::sketch::outer_frame_cmds(scene.width, scene.height);
        if !cmds.is_empty() {
            let _ = writeln!(
                s,
                r##"  <path class="outer-frame" d="{}" fill="none"{}/>"##,
                path_to_svg(&cmds),
                stroke_attrs(&StrokeStyle {
                    color: col,
                    width: 1.0,
                    dash: None
                }),
            );
        }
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
            let _ = write!(s, r##"    <polygon{} class="{}" points=""##, id_attr, class);
            write_points(s, pts);
            let _ = write!(s, r##""{fill_attr}{stroke_attr}/>"##);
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

fn write_sketch_shape(
    s: &mut String,
    shape: &ShapePrimitive,
    idx: usize,
    cfg: &crate::theme::SketchConfig,
    class: &str,
    is_cluster: bool,
) {
    let key = shape.id.as_deref().unwrap_or(class);
    let sk = crate::render::sketch::sketch_shape(
        key,
        0x100 + idx as u64,
        &shape.geometry,
        shape.fill,
        shape.stroke.as_ref(),
        cfg,
        is_cluster,
    );
    let id_attr = shape
        .id
        .as_ref()
        .map(|id| format!(r##" id="{}""##, escape_xml(id)))
        .unwrap_or_default();
    if let Some((cmds, col)) = sk.fill {
        let _ = writeln!(
            s,
            r##"    <path{} class="{}" d="{}" fill="{}" stroke="none"/>"##,
            id_attr,
            class,
            path_to_svg(&cmds),
            col.to_css(),
        );
    }
    if let Some(h) = sk.hatch {
        let _ = writeln!(
            s,
            r##"    <path class="{}-hatch" d="{}" fill="none"{}/>"##,
            class,
            path_to_svg(&h.cmds),
            stroke_attrs(&StrokeStyle {
                color: h.color,
                width: h.width,
                dash: None
            }),
        );
    }
    let dash = shape.stroke.as_ref().and_then(|st| st.dash.clone());
    for st in sk.strokes {
        let _ = writeln!(
            s,
            r##"    <path class="{}" d="{}" fill="none"{}/>"##,
            class,
            path_to_svg(&st.cmds),
            stroke_attrs(&StrokeStyle {
                color: st.color,
                width: st.width,
                dash: dash.clone()
            }),
        );
    }
}

fn write_sketch_marker(
    s: &mut String,
    key: &str,
    idx: u64,
    marker: &MarkerKind,
    cfg: &crate::theme::SketchConfig,
) {
    let (fill, strokes) = crate::render::sketch::sketch_marker(key, 0x200 + idx, marker, cfg);
    if let Some((cmds, col)) = fill {
        let _ = writeln!(
            s,
            r##"    <path d="{}" fill="{}" stroke="none"/>"##,
            path_to_svg(&cmds),
            col.to_css(),
        );
    }
    for st in strokes {
        let _ = writeln!(
            s,
            r##"    <path d="{}" fill="none"{}/>"##,
            path_to_svg(&st.cmds),
            stroke_attrs(&StrokeStyle {
                color: st.color,
                width: st.width,
                dash: None
            }),
        );
    }
}

fn write_marker(s: &mut String, marker: &MarkerKind) {
    match marker {
        MarkerKind::Triangle { points: pts, fill } => {
            s.push_str("    <polygon points=\"");
            write_points(s, pts);
            let _ = writeln!(s, r##"" fill="{}" stroke="none"/>"##, fill.to_css());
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
        MarkerKind::Cross {
            a1,
            a2,
            b1,
            b2,
            stroke,
        } => {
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

fn write_points(s: &mut String, pts: &[Point]) {
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{},{}", fmt_num(p.x), fmt_num(p.y));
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
            out.push_str(" stroke-dasharray=\"");
            for (i, &v) in dash.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&fmt_num(v));
            }
            out.push('"');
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
    crate::geom::fmt_fixed(v, 2)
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
