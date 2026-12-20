use crate::font::{is_wide_char, FontSet};
use crate::geom::{Point, Rect};
use crate::scene::{Color, DrawGeometry, MarkerKind, PathCmd, Scene, StrokeStyle};
use std::fmt;
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

#[derive(Debug, Clone)]
pub struct RenderError(pub String);

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "render error: {}", self.0)
    }
}

impl std::error::Error for RenderError {}

pub fn render_png(scene: &Scene, fonts: &FontSet, scale: f64) -> Result<Vec<u8>, RenderError> {
    if !scale.is_finite() || scale <= 0.0 || scale > 16.0 {
        return Err(RenderError(format!(
            "invalid scale {} (expected 0 < scale <= 16)",
            crate::geom::fmt_fixed(scale, 2)
        )));
    }
    let pw = (scene.width * scale).ceil().max(1.0);
    let ph = (scene.height * scale).ceil().max(1.0);
    if pw > 16384.0 || ph > 16384.0 || pw * ph > 64_000_000.0 {
        return Err(RenderError(format!(
            "image dimensions {}x{} exceed raster limit",
            pw as u32, ph as u32
        )));
    }
    let mut pixmap = Pixmap::new(pw as u32, ph as u32)
        .ok_or_else(|| RenderError("failed to allocate pixmap".to_string()))?;
    pixmap.fill(to_sk_color(scene.background));

    let xf = Transform::from_scale(scale as f32, scale as f32);

    if let Some(grid) = &scene.grid {
        let (minor, major) = crate::render::sketch::grid_path_cmds(scene.width, scene.height, grid);
        for (cmds, col, w) in [
            (minor, grid.minor_color, 0.7),
            (major, grid.major_color, 1.0),
        ] {
            if let Some(path) = cmds_to_path(&cmds) {
                stroke_path(
                    &mut pixmap,
                    &path,
                    &StrokeStyle {
                        color: col,
                        width: w,
                        dash: None,
                    },
                    xf,
                );
            }
        }
    }

    for (i, shape) in scene.clusters.iter().enumerate() {
        if let (Some(col), DrawGeometry::Rect { rect, .. }) = (scene.cluster_dots, &shape.geometry)
        {
            let dots = crate::render::sketch::dot_grid_cmds(rect, 10.0);
            if let Some(path) = cmds_to_path(&dots) {
                stroke_path(
                    &mut pixmap,
                    &path,
                    &StrokeStyle {
                        color: col,
                        width: 1.6,
                        dash: None,
                    },
                    xf,
                );
            }
        }
        if let Some(cfg) = &scene.sketch {
            draw_sketch_shape(&mut pixmap, shape, i, cfg, "cluster", true, xf);
        } else {
            draw_shape(&mut pixmap, shape, xf);
        }
    }
    for edge in &scene.edges {
        if edge.invisible {
            continue;
        }
        let cmds = crate::render::edge_path_cmds(&edge.points, edge.curve);
        if let Some(cfg) = &scene.sketch {
            let key = format!("edge:{}:{}:{}", edge.id, edge.from, edge.to);
            for st in crate::render::sketch::sketch_open_path(&key, 0x33, &cmds, &edge.stroke, cfg)
            {
                if let Some(path) = cmds_to_path(&st.cmds) {
                    stroke_path(
                        &mut pixmap,
                        &path,
                        &StrokeStyle {
                            color: st.color,
                            width: st.width,
                            dash: edge.stroke.dash.clone(),
                        },
                        xf,
                    );
                }
            }
            for (mi, m) in [&edge.start_marker, &edge.end_marker]
                .into_iter()
                .enumerate()
            {
                if let Some(m) = m {
                    let (fill, strokes) =
                        crate::render::sketch::sketch_marker(&key, 0x200 + mi as u64, m, cfg);
                    if let Some((fcmds, col)) = fill {
                        if let Some(path) = cmds_to_path(&fcmds) {
                            fill_path(&mut pixmap, &path, col, xf);
                        }
                    }
                    for st in strokes {
                        if let Some(path) = cmds_to_path(&st.cmds) {
                            stroke_path(
                                &mut pixmap,
                                &path,
                                &StrokeStyle {
                                    color: st.color,
                                    width: st.width,
                                    dash: None,
                                },
                                xf,
                            );
                        }
                    }
                }
            }
        } else {
            if let Some(path) = cmds_to_path(&cmds) {
                stroke_path(&mut pixmap, &path, &edge.stroke, xf);
            }
            if let Some(m) = &edge.start_marker {
                draw_marker(&mut pixmap, m, xf);
            }
            if let Some(m) = &edge.end_marker {
                draw_marker(&mut pixmap, m, xf);
            }
        }
    }
    for (i, shape) in scene.nodes.iter().enumerate() {
        if let Some(cfg) = &scene.sketch {
            draw_sketch_shape(&mut pixmap, shape, i, cfg, "node", false, xf);
        } else {
            draw_shape(&mut pixmap, shape, xf);
        }
    }
    for (ti, text) in scene.texts.iter().enumerate() {
        if let Some(bg) = text.background {
            if bg.a > 0 {
                let px = text.label_pad_x;
                let py = text.label_pad_y;
                let rect = Rect::new(
                    text.bounds.x - px,
                    text.bounds.y - py,
                    text.bounds.width + px * 2.0,
                    text.bounds.height + py * 2.0,
                );
                if let (Some(cfg), Some(border)) = (&scene.sketch, &text.label_border) {
                    let sk = crate::render::sketch::sketch_pill(
                        text.id.as_deref().unwrap_or("pill"),
                        ti as u64,
                        rect,
                        text.label_radius,
                        bg,
                        border,
                        cfg,
                    );
                    if let Some((cmds, col)) = sk.fill {
                        if let Some(path) = cmds_to_path(&cmds) {
                            fill_path(&mut pixmap, &path, col, xf);
                        }
                    }
                    for st in sk.strokes {
                        if let Some(path) = cmds_to_path(&st.cmds) {
                            stroke_path(
                                &mut pixmap,
                                &path,
                                &StrokeStyle {
                                    color: st.color,
                                    width: st.width,
                                    dash: None,
                                },
                                xf,
                            );
                        }
                    }
                } else if let Some(path) = rounded_rect_path(&rect, text.label_radius) {
                    fill_path(&mut pixmap, &path, bg, xf);
                    if let Some(border) = &text.label_border {
                        stroke_path(&mut pixmap, &path, border, xf);
                    }
                }
            }
        }
        let paint_color = to_sk_color(text.color);
        let mut paint = Paint::default();
        paint.set_color(paint_color);
        paint.anti_alias = true;
        let size_px = (text.font_size * scale) as f32;
        for line in &text.lines {
            let mut pen_x = (line.x * scale) as f32;
            let baseline_y = (line.baseline_y * scale) as f32;
            let mut prev: Option<(usize, ttf_parser::GlyphId)> = None;
            for ch in line.text.chars() {
                if let Some((idx, gid, adv)) = fonts.glyph_for(ch) {
                    if let Some((pidx, pgid)) = prev {
                        if pidx == idx {
                            pen_x += (fonts.kerning_em(idx, pgid, gid) * size_px as f64) as f32;
                        }
                    }
                    let outline = fonts.outline_glyph(idx, gid, |face, g, em_scale| {
                        let mut builder = GlyphPathBuilder {
                            pb: PathBuilder::new(),
                            ox: pen_x,
                            oy: baseline_y,
                            s: size_px * em_scale as f32,
                        };
                        face.outline_glyph(g, &mut builder);
                        builder.pb.finish()
                    });
                    if let Some(Some(path)) = outline {
                        pixmap.fill_path(
                            &path,
                            &paint,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                    pen_x += (adv * size_px as f64) as f32;
                    prev = Some((idx, gid));
                } else {
                    let adv = if is_wide_char(ch) { 1.0 } else { 0.6 };
                    if !ch.is_whitespace() && !ch.is_control() {
                        draw_missing_glyph(&mut pixmap, pen_x, baseline_y, size_px, text.color);
                    }
                    pen_x += adv * size_px;
                    prev = None;
                }
            }
        }
    }

    if let Some(col) = scene.outer_frame {
        let cmds = crate::render::sketch::outer_frame_cmds(scene.width, scene.height);
        if let Some(path) = cmds_to_path(&cmds) {
            stroke_path(
                &mut pixmap,
                &path,
                &StrokeStyle {
                    color: col,
                    width: 1.0,
                    dash: None,
                },
                xf,
            );
        }
    }

    let width = pixmap.width();
    let height = pixmap.height();
    let mut rgba = Vec::with_capacity(pixmap.data().len());
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    encode_rgba_png(width, height, &rgba)
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut n = 0usize;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
};

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc = CRC_TABLE[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = !crc32_update(crc32_update(!0u32, kind), data);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, RenderError> {
    let stride = width as usize * 4;
    if rgba.len() != stride.saturating_mul(height as usize) {
        return Err(RenderError("invalid RGBA buffer length".to_string()));
    }
    let mut raw = Vec::with_capacity(rgba.len() + height as usize);
    let zero_row = vec![0u8; stride];
    let mut prev: &[u8] = &zero_row;
    let mut sub_buf = vec![0u8; stride];
    let mut up_buf = vec![0u8; stride];
    for row in rgba.chunks_exact(stride) {
        let (mut sum_none, mut sum_sub, mut sum_up) = (0u64, 0u64, 0u64);
        for i in 0..stride {
            let v = row[i];
            let left = if i >= 4 { row[i - 4] } else { 0 };
            let s = v.wrapping_sub(left);
            let u = v.wrapping_sub(prev[i]);
            sub_buf[i] = s;
            up_buf[i] = u;
            sum_none += (v as i8).unsigned_abs() as u64;
            sum_sub += (s as i8).unsigned_abs() as u64;
            sum_up += (u as i8).unsigned_abs() as u64;
        }
        if sum_none <= sum_sub && sum_none <= sum_up {
            raw.push(0);
            raw.extend_from_slice(row);
        } else if sum_sub <= sum_up {
            raw.push(1);
            raw.extend_from_slice(&sub_buf);
        } else {
            raw.push(2);
            raw.extend_from_slice(&up_buf);
        }
        prev = row;
    }

    let mut idat = fdeflate::compress_to_vec(&raw);
    if idat.len()
        > fdeflate::StoredOnlyCompressor::<std::io::Cursor<Vec<u8>>>::compressed_size(raw.len())
    {
        let mut sc = fdeflate::StoredOnlyCompressor::new(std::io::Cursor::new(Vec::new()))
            .map_err(|e| RenderError(format!("PNG encoder init failed: {e}")))?;
        sc.write_data(&raw)
            .map_err(|e| RenderError(format!("PNG encode failed: {e}")))?;
        idat = sc
            .finish()
            .map_err(|e| RenderError(format!("PNG finish failed: {e}")))?
            .into_inner();
    }

    let mut out = Vec::with_capacity(idat.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6;
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &idat);
    write_png_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

struct GlyphPathBuilder {
    pb: PathBuilder,
    ox: f32,
    oy: f32,
    s: f32,
}

impl ttf_parser::OutlineBuilder for GlyphPathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(self.ox + x * self.s, self.oy - y * self.s);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.pb.line_to(self.ox + x * self.s, self.oy - y * self.s);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.pb.quad_to(
            self.ox + x1 * self.s,
            self.oy - y1 * self.s,
            self.ox + x * self.s,
            self.oy - y * self.s,
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.pb.cubic_to(
            self.ox + x1 * self.s,
            self.oy - y1 * self.s,
            self.ox + x2 * self.s,
            self.oy - y2 * self.s,
            self.ox + x * self.s,
            self.oy - y * self.s,
        );
    }
    fn close(&mut self) {
        self.pb.close();
    }
}

fn draw_missing_glyph(
    pixmap: &mut Pixmap,
    pen_x: f32,
    baseline_y: f32,
    size_px: f32,
    color: Color,
) {
    let w = size_px * 0.68;
    let h = size_px * 0.78;
    let top = baseline_y - size_px * 0.82;
    let rect = tiny_skia::Rect::from_xywh(pen_x + size_px * 0.08, top, w, h);
    if let Some(r) = rect {
        let mut pb = PathBuilder::new();
        pb.push_rect(r);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            let mut c = to_sk_color(color);
            c.set_alpha(0.45);
            paint.set_color(c);
            let stroke = Stroke {
                width: (size_px * 0.06).max(1.0),
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

fn draw_sketch_shape(
    pixmap: &mut Pixmap,
    shape: &crate::scene::ShapePrimitive,
    idx: usize,
    cfg: &crate::theme::SketchConfig,
    class: &str,
    is_cluster: bool,
    xf: Transform,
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
    if let Some((cmds, col)) = sk.fill {
        if let Some(path) = cmds_to_path(&cmds) {
            fill_path(pixmap, &path, col, xf);
        }
    }
    if let Some(h) = sk.hatch {
        if let Some(path) = cmds_to_path(&h.cmds) {
            stroke_path(
                pixmap,
                &path,
                &StrokeStyle {
                    color: h.color,
                    width: h.width,
                    dash: None,
                },
                xf,
            );
        }
    }
    let dash = shape.stroke.as_ref().and_then(|st| st.dash.clone());
    for st in sk.strokes {
        if let Some(path) = cmds_to_path(&st.cmds) {
            stroke_path(
                pixmap,
                &path,
                &StrokeStyle {
                    color: st.color,
                    width: st.width,
                    dash: dash.clone(),
                },
                xf,
            );
        }
    }
}

fn draw_shape(pixmap: &mut Pixmap, shape: &crate::scene::ShapePrimitive, xf: Transform) {
    let Some(path) = geometry_to_path(&shape.geometry) else {
        return;
    };
    if let Some(fill) = shape.fill {
        if fill.a > 0 {
            fill_path(pixmap, &path, fill, xf);
        }
    }
    if let Some(stroke) = &shape.stroke {
        if stroke.color.a > 0 && stroke.width > 0.0 {
            stroke_path(pixmap, &path, stroke, xf);
        }
    }
}

fn draw_marker(pixmap: &mut Pixmap, marker: &MarkerKind, xf: Transform) {
    match marker {
        MarkerKind::Triangle { points, fill } => {
            if let Some(path) = geometry_to_path(&DrawGeometry::Polygon(points.clone())) {
                fill_path(pixmap, &path, *fill, xf);
            }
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
            if let Some(path) = geometry_to_path(&geom) {
                fill_path(pixmap, &path, *fill, xf);
                stroke_path(pixmap, &path, stroke, xf);
            }
        }
        MarkerKind::Cross {
            a1,
            a2,
            b1,
            b2,
            stroke,
        } => {
            let mut pb = PathBuilder::new();
            pb.move_to(a1.x as f32, a1.y as f32);
            pb.line_to(a2.x as f32, a2.y as f32);
            pb.move_to(b1.x as f32, b1.y as f32);
            pb.line_to(b2.x as f32, b2.y as f32);
            if let Some(path) = pb.finish() {
                stroke_path(pixmap, &path, stroke, xf);
            }
        }
    }
}

fn geometry_to_path(geom: &DrawGeometry) -> Option<Path> {
    match geom {
        DrawGeometry::Rect { rect, rx } => {
            if *rx > 0.0 {
                rounded_rect_path(rect, *rx)
            } else {
                let r = tiny_skia::Rect::from_xywh(
                    rect.x as f32,
                    rect.y as f32,
                    rect.width as f32,
                    rect.height as f32,
                )?;
                let mut pb = PathBuilder::new();
                pb.push_rect(r);
                pb.finish()
            }
        }
        DrawGeometry::Polygon(pts) => {
            if pts.len() < 3 {
                return None;
            }
            let mut pb = PathBuilder::new();
            pb.move_to(pts[0].x as f32, pts[0].y as f32);
            for p in &pts[1..] {
                pb.line_to(p.x as f32, p.y as f32);
            }
            pb.close();
            pb.finish()
        }
        DrawGeometry::Ellipse { center, rx, ry } => {
            let r = tiny_skia::Rect::from_xywh(
                (center.x - rx) as f32,
                (center.y - ry) as f32,
                (rx * 2.0) as f32,
                (ry * 2.0) as f32,
            )?;
            let mut pb = PathBuilder::new();
            pb.push_oval(r);
            pb.finish()
        }
        DrawGeometry::Path(cmds) => cmds_to_path(cmds),
    }
}

fn rounded_rect_path(rect: &Rect, rx: f64) -> Option<Path> {
    let r = rx.max(0.0).min(rect.width * 0.5).min(rect.height * 0.5) as f32;
    let l = rect.x as f32;
    let t = rect.y as f32;
    let rt = rect.right() as f32;
    let b = rect.bottom() as f32;
    let mut pb = PathBuilder::new();
    pb.move_to(l + r, t);
    pb.line_to(rt - r, t);
    pb.quad_to(rt, t, rt, t + r);
    pb.line_to(rt, b - r);
    pb.quad_to(rt, b, rt - r, b);
    pb.line_to(l + r, b);
    pb.quad_to(l, b, l, b - r);
    pb.line_to(l, t + r);
    pb.quad_to(l, t, l + r, t);
    pb.close();
    pb.finish()
}

fn cmds_to_path(cmds: &[PathCmd]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(p) => pb.move_to(p.x as f32, p.y as f32),
            PathCmd::LineTo(p) => pb.line_to(p.x as f32, p.y as f32),
            PathCmd::QuadTo(c, p) => pb.quad_to(c.x as f32, c.y as f32, p.x as f32, p.y as f32),
            PathCmd::CubicTo(c1, c2, p) => pb.cubic_to(
                c1.x as f32,
                c1.y as f32,
                c2.x as f32,
                c2.y as f32,
                p.x as f32,
                p.y as f32,
            ),
            PathCmd::Close => pb.close(),
        }
    }
    pb.finish()
}

fn fill_path(pixmap: &mut Pixmap, path: &Path, color: Color, xf: Transform) {
    let mut paint = Paint::default();
    paint.set_color(to_sk_color(color));
    paint.anti_alias = true;
    pixmap.fill_path(path, &paint, FillRule::Winding, xf, None);
}

fn stroke_path(pixmap: &mut Pixmap, path: &Path, style: &StrokeStyle, xf: Transform) {
    let mut paint = Paint::default();
    paint.set_color(to_sk_color(style.color));
    paint.anti_alias = true;
    let dash = style.dash.as_ref().and_then(|d| {
        let vals: Vec<f32> = d.iter().map(|&v| v as f32).collect();
        StrokeDash::new(vals, 0.0)
    });
    let stroke = Stroke {
        width: style.width as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        dash,
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &paint, &stroke, xf, None);
}

fn to_sk_color(c: Color) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

pub fn point_to_sk(p: Point) -> (f32, f32) {
    (p.x as f32, p.y as f32)
}
