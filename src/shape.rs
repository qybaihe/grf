use crate::ast::NodeShape;
use crate::geom::{
    convex_polygons_overlap, point_in_polygon, ray_polygon_intersection, Point, Rect, Size,
};

pub fn shape_size(shape: NodeShape, text: Size, pad: f64) -> Size {
    let px = pad * 1.35;
    let py = pad * 0.85;
    let w = (text.width + 2.0 * px).max(36.0);
    let h = (text.height + 2.0 * py).max(32.0);
    let size = match shape {
        NodeShape::Rect | NodeShape::Round => Size {
            width: w,
            height: h,
        },
        NodeShape::Subroutine => Size {
            width: w + 16.0,
            height: h,
        },
        NodeShape::Stadium => Size {
            width: text.width + 2.0 * px + h * 0.8,
            height: h,
        },
        NodeShape::Asymmetric => Size {
            width: w + h * 0.3,
            height: h,
        },
        NodeShape::Circle | NodeShape::DoubleCircle => {
            let diag = (text.width * text.width + text.height * text.height).sqrt();
            let d = (diag + 2.0 * pad).max(48.0);
            let d = if shape == NodeShape::DoubleCircle {
                d + 12.0
            } else {
                d
            };
            Size {
                width: d,
                height: d,
            }
        }
        NodeShape::Diamond => {
            let a = text.width + 2.0 * (pad * 1.5).max(2.5);
            let b = text.height + 2.0 * (pad * 1.4).max(2.5);
            let k = (a / b).clamp(1.15, 2.0);
            Size {
                width: (a + k * b).max(64.0),
                height: (b + a / k).max(48.0),
            }
        }
        NodeShape::Hexagon => {
            let cut = h * 0.24;
            Size {
                width: w + 2.0 * cut,
                height: h,
            }
        }
        NodeShape::Parallelogram | NodeShape::ParallelogramAlt => {
            let slant = h * 0.26;
            Size {
                width: w + 2.0 * slant,
                height: h,
            }
        }
        NodeShape::Trapezoid | NodeShape::TrapezoidAlt => {
            let inset = h * 0.22;
            Size {
                width: w + 2.6 * inset,
                height: h,
            }
        }
        NodeShape::Cylinder => {
            let cap_ry = (h * 0.14).max(7.0);
            Size {
                width: text.width + 2.0 * px * 1.35,
                height: text.height + 2.0 * py + cap_ry * 2.2,
            }
        }
    };
    Size {
        width: size.width.ceil(),
        height: size.height.ceil(),
    }
}

pub fn text_offset(shape: NodeShape, rect: &Rect, text: Size) -> Point {
    let c = rect.center();
    match shape {
        NodeShape::Cylinder => {
            let cap_ry = (rect.height * 0.14).max(7.0);
            Point::new(
                c.x - text.width * 0.5,
                c.y - text.height * 0.5 + cap_ry * 0.55,
            )
        }
        _ => Point::new(c.x - text.width * 0.5, c.y - text.height * 0.5),
    }
}

/// Convex polygon approximation of a shape (clockwise), used for port
/// projection and geometry linting. Curved shapes use fine polygonization.
pub fn shape_polygon(shape: NodeShape, rect: &Rect) -> Vec<Point> {
    let c = rect.center();
    let l = rect.x;
    let r = rect.right();
    let t = rect.y;
    let b = rect.bottom();
    let w = rect.width;
    let h = rect.height;
    match shape {
        NodeShape::Rect | NodeShape::Subroutine => rect.corners().to_vec(),
        NodeShape::Round => rounded_rect_polygon(rect, (h * 0.18).min(12.0), 5),
        NodeShape::Stadium => rounded_rect_polygon(rect, h * 0.5, 10),
        NodeShape::Circle | NodeShape::DoubleCircle => {
            let rad = w.min(h) * 0.5;
            ellipse_polygon(c, rad, rad, 40)
        }
        NodeShape::Cylinder => {
            let rx = w * 0.5;
            let ry = (h * 0.14).max(7.0);
            let mut pts = Vec::new();
            for i in 0..=16 {
                let theta = std::f64::consts::PI * (i as f64 / 16.0);
                pts.push(Point::new(
                    c.x + rx * theta.cos(),
                    t + ry - ry * theta.sin(),
                ));
            }
            for i in 0..=16 {
                let theta = std::f64::consts::PI * (1.0 - i as f64 / 16.0);
                pts.push(Point::new(
                    c.x + rx * theta.cos(),
                    b - ry + ry * theta.sin(),
                ));
            }
            pts
        }
        NodeShape::Asymmetric => vec![
            Point::new(l + h * 0.3, t),
            Point::new(r, t),
            Point::new(r, b),
            Point::new(l + h * 0.3, b),
            Point::new(l, (t + b) * 0.5),
        ],
        NodeShape::Diamond => vec![
            Point::new(c.x, t),
            Point::new(r, c.y),
            Point::new(c.x, b),
            Point::new(l, c.y),
        ],
        NodeShape::Hexagon => {
            let cut = h * 0.24;
            vec![
                Point::new(l + cut, t),
                Point::new(r - cut, t),
                Point::new(r, c.y),
                Point::new(r - cut, b),
                Point::new(l + cut, b),
                Point::new(l, c.y),
            ]
        }
        NodeShape::Parallelogram => {
            let s = h * 0.26;
            vec![
                Point::new(l + s, t),
                Point::new(r, t),
                Point::new(r - s, b),
                Point::new(l, b),
            ]
        }
        NodeShape::ParallelogramAlt => {
            let s = h * 0.26;
            vec![
                Point::new(l, t),
                Point::new(r - s, t),
                Point::new(r, b),
                Point::new(l + s, b),
            ]
        }
        NodeShape::Trapezoid => {
            let inset = h * 0.22;
            vec![
                Point::new(l + inset, t),
                Point::new(r - inset, t),
                Point::new(r, b),
                Point::new(l, b),
            ]
        }
        NodeShape::TrapezoidAlt => {
            let inset = h * 0.22;
            vec![
                Point::new(l, t),
                Point::new(r, t),
                Point::new(r - inset, b),
                Point::new(l + inset, b),
            ]
        }
    }
}

fn ellipse_polygon(center: Point, rx: f64, ry: f64, n: usize) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let theta =
                -std::f64::consts::FRAC_PI_2 + 2.0 * std::f64::consts::PI * (i as f64 / n as f64);
            Point::new(center.x + rx * theta.cos(), center.y + ry * theta.sin())
        })
        .collect()
}

fn rounded_rect_polygon(rect: &Rect, radius: f64, segs: usize) -> Vec<Point> {
    let r = radius.min(rect.width * 0.5).min(rect.height * 0.5);
    let centers = [
        (
            Point::new(rect.right() - r, rect.y + r),
            -std::f64::consts::FRAC_PI_2,
        ),
        (Point::new(rect.right() - r, rect.bottom() - r), 0.0),
        (
            Point::new(rect.x + r, rect.bottom() - r),
            std::f64::consts::FRAC_PI_2,
        ),
        (Point::new(rect.x + r, rect.y + r), std::f64::consts::PI),
    ];
    let mut pts = Vec::new();
    for (c, start) in centers {
        for i in 0..=segs {
            let theta = start + std::f64::consts::FRAC_PI_2 * (i as f64 / segs as f64);
            pts.push(Point::new(c.x + r * theta.cos(), c.y + r * theta.sin()));
        }
    }
    pts
}

/// Boundary port where the ray from the shape's center toward `target` exits.
pub fn boundary_port(shape: NodeShape, rect: &Rect, target: Point) -> Point {
    let center = rect.center();
    if (target.x - center.x).abs() < 1e-9 && (target.y - center.y).abs() < 1e-9 {
        return Point::new(center.x, rect.bottom());
    }
    let poly = shape_polygon(shape, rect);
    ray_polygon_intersection(center, target, &poly)
        .unwrap_or_else(|| Point::new(center.x, rect.bottom()))
}

/// Returns true if `text_rect` fits completely inside the shape's interior
/// (optionally inset by `margin`).
pub fn text_fits_shape(shape: NodeShape, rect: &Rect, text_rect: &Rect, margin: f64) -> bool {
    if !rect.contains_rect(text_rect) {
        return false;
    }
    let poly = shape_polygon(shape, rect);
    let inner_text = text_rect.expand(margin);
    let inner_text = Rect::from_center(
        text_rect.center(),
        Size {
            width: inner_text.width,
            height: inner_text.height,
        },
    );
    for corner in inner_text.corners() {
        if !point_in_polygon(corner, &poly) {
            return false;
        }
        let on_boundary = (0..poly.len())
            .any(|i| crate::geom::point_on_segment(corner, poly[i], poly[(i + 1) % poly.len()]));
        if on_boundary && margin > 0.0 {
            return false;
        }
    }
    match shape {
        NodeShape::DoubleCircle => {
            let c = rect.center();
            let r = rect.width * 0.5 - 6.0;
            inner_text
                .corners()
                .iter()
                .all(|p| p.dist(c) <= r - margin + 1e-4)
        }
        _ => {
            let _ = convex_polygons_overlap;
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::FontSet;

    #[test]
    fn all_shapes_contain_measured_text() {
        let fonts = FontSet::embedded();
        let samples = [
            "OK",
            "User Authentication Service",
            "用户登录校验",
            "Multi\nLine\nLabel 中文",
            "W",
        ];
        let shapes = [
            NodeShape::Rect,
            NodeShape::Round,
            NodeShape::Stadium,
            NodeShape::Subroutine,
            NodeShape::Cylinder,
            NodeShape::Circle,
            NodeShape::DoubleCircle,
            NodeShape::Asymmetric,
            NodeShape::Diamond,
            NodeShape::Hexagon,
            NodeShape::Parallelogram,
            NodeShape::ParallelogramAlt,
            NodeShape::Trapezoid,
            NodeShape::TrapezoidAlt,
        ];
        for shape in shapes {
            for sample in samples {
                let layout = fonts.layout_text(sample, 16.0, 240.0);
                let size = shape_size(shape, layout.size(), 12.0);
                let rect = Rect::new(100.0, 100.0, size.width, size.height);
                let off = text_offset(shape, &rect, layout.size());
                let text_rect = Rect::new(off.x, off.y, layout.width, layout.height);
                assert!(
                    text_fits_shape(shape, &rect, &text_rect, 2.0),
                    "shape {:?} failed to contain `{sample}`: rect={rect:?} text={text_rect:?}",
                    shape
                );
            }
        }
    }
}
