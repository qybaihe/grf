use serde::{Deserialize, Serialize};

pub const EPS: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn dist(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn lerp(self, other: Self, t: f64) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn from_center(center: Point, size: Size) -> Self {
        Self {
            x: center.x - size.width * 0.5,
            y: center.y - size.height * 0.5,
            width: size.width,
            height: size.height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    pub fn expand(&self, pad: f64) -> Self {
        self.expand_xy(pad, pad)
    }

    pub fn expand_xy(&self, px: f64, py: f64) -> Self {
        Self {
            x: self.x - px,
            y: self.y - py,
            width: self.width + 2.0 * px,
            height: self.height + 2.0 * py,
        }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.x < other.right() - EPS
            && self.right() > other.x + EPS
            && self.y < other.bottom() - EPS
            && self.bottom() > other.y + EPS
    }

    pub fn intersection_area(&self, other: &Self) -> f64 {
        let w = (self.right().min(other.right()) - self.x.max(other.x)).max(0.0);
        let h = (self.bottom().min(other.bottom()) - self.y.max(other.y)).max(0.0);
        if w > EPS && h > EPS {
            w * h
        } else {
            0.0
        }
    }

    pub fn contains_rect(&self, other: &Self) -> bool {
        other.x >= self.x - EPS
            && other.right() <= self.right() + EPS
            && other.y >= self.y - EPS
            && other.bottom() <= self.bottom() + EPS
    }

    pub fn contains_point(&self, p: Point) -> bool {
        p.x >= self.x - EPS
            && p.x <= self.right() + EPS
            && p.y >= self.y - EPS
            && p.y <= self.bottom() + EPS
    }

    pub fn strictly_contains_point(&self, p: Point) -> bool {
        p.x > self.x + EPS
            && p.x < self.right() - EPS
            && p.y > self.y + EPS
            && p.y < self.bottom() - EPS
    }

    pub fn union(&self, other: &Self) -> Self {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        let x2 = self.right().max(other.right());
        let y2 = self.bottom().max(other.bottom());
        Self::new(x1, y1, x2 - x1, y2 - y1)
    }

    pub fn distance_to_point(&self, p: Point) -> f64 {
        let dx = (self.x - p.x).max(0.0).max(p.x - self.right());
        let dy = (self.y - p.y).max(0.0).max(p.y - self.bottom());
        (dx * dx + dy * dy).sqrt()
    }

    pub fn corners(&self) -> [Point; 4] {
        [
            Point::new(self.x, self.y),
            Point::new(self.right(), self.y),
            Point::new(self.right(), self.bottom()),
            Point::new(self.x, self.bottom()),
        ]
    }

    pub fn rounded(&self) -> Self {
        Self::new(
            round2(self.x),
            round2(self.y),
            round2(self.width),
            round2(self.height),
        )
    }
}

pub fn round2(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

/// Compact decimal float parser for CSS/Mermaid numeric attributes, avoiding
/// `core::num::dec2flt` (~14 KB of Eisel-Lemire tables) in the release binary.
pub fn parse_decimal(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut neg = false;
    if bytes[0] == b'-' || bytes[0] == b'+' {
        neg = bytes[0] == b'-';
        i += 1;
    }
    let mut val = 0.0f64;
    let mut digits = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        val = val * 10.0 + (bytes[i] - b'0') as f64;
        digits += 1;
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let mut scale = 0.1f64;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            val += (bytes[i] - b'0') as f64 * scale;
            scale *= 0.1;
            digits += 1;
            i += 1;
        }
    }
    if digits == 0 {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        let mut eneg = false;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            eneg = bytes[i] == b'-';
            i += 1;
        }
        let start = i;
        let mut exp = 0u32;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            exp = (exp * 10 + (bytes[i] - b'0') as u32).min(24);
            i += 1;
        }
        if i == start {
            return None;
        }
        let mut factor = 1.0f64;
        for _ in 0..exp {
            factor *= 10.0;
        }
        if eneg {
            val /= factor;
        } else {
            val *= factor;
        }
    }
    if i != bytes.len() {
        return None;
    }
    Some(if neg { -val } else { val })
}

/// Integer-based fixed-point formatter (trailing zeros trimmed) that avoids pulling
/// `core::fmt::float` (~15 KB) into the stripped release binary.
#[inline(never)]
pub fn fmt_fixed(v: f64, decimals: u32) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let scale = 10i64.pow(decimals.min(6));
    let scaled = (v * scale as f64).round() as i64;
    if decimals == 0 || scaled == 0 {
        return (scaled / scale).to_string();
    }
    let abs = scaled.abs();
    let whole = abs / scale;
    let frac = abs % scale;
    let digits = format!("{:0width$}", frac, width = decimals as usize);
    let trimmed = digits.trim_end_matches('0');
    let sign = if scaled < 0 { "-" } else { "" };
    if trimmed.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{trimmed}")
    }
}

/// Deterministic total-order sort that avoids instantiating `core::slice::sort`
/// (`quicksort` + `smallsort`, ~2 KB each) for every element/comparator type.
/// Small slices (<= 32, the common case in flowchart layers) use direct insertion
/// sort; larger slices sort a `u32` index permutation through one shared `dyn`
/// comparator instantiation and permute in place.
#[inline]
pub fn compact_sort<T, F>(slice: &mut [T], mut cmp: F)
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    let n = slice.len();
    if n <= 1 {
        return;
    }
    if n <= 32 {
        for i in 1..n {
            let mut j = i;
            while j > 0 && cmp(&slice[j], &slice[j - 1]).is_lt() {
                slice.swap(j, j - 1);
                j -= 1;
            }
        }
        return;
    }
    let mut perm: Vec<u32> = (0..n as u32).collect();
    sort_indices_shared(&mut perm, &mut |a, b| {
        cmp(&slice[a as usize], &slice[b as usize])
    });
    let mut inv = vec![0u32; n];
    for (i, &p) in perm.iter().enumerate() {
        inv[p as usize] = i as u32;
    }
    for i in 0..n {
        while inv[i] as usize != i {
            let j = inv[i] as usize;
            slice.swap(i, j);
            inv.swap(i, j);
        }
    }
}

#[inline(never)]
fn sort_indices_shared(perm: &mut [u32], cmp: &mut dyn FnMut(u32, u32) -> std::cmp::Ordering) {
    perm.sort_unstable_by(|&a, &b| cmp(a, b));
}

fn cross(o: Point, a: Point, b: Point) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

pub fn point_on_segment(p: Point, a: Point, b: Point) -> bool {
    if cross(a, b, p).abs() > 1e-4 * (1.0 + a.dist(b)) {
        return false;
    }
    p.x >= a.x.min(b.x) - 1e-4
        && p.x <= a.x.max(b.x) + 1e-4
        && p.y >= a.y.min(b.y) - 1e-4
        && p.y <= a.y.max(b.y) + 1e-4
}

/// Returns `(point, t_ab, t_cd)` if segments `ab` and `cd` intersect.
pub fn segment_intersection(a: Point, b: Point, c: Point, d: Point) -> Option<(Point, f64, f64)> {
    let r_x = b.x - a.x;
    let r_y = b.y - a.y;
    let s_x = d.x - c.x;
    let s_y = d.y - c.y;
    let denom = r_x * s_y - r_y * s_x;
    let qpx = c.x - a.x;
    let qpy = c.y - a.y;
    if denom.abs() < 1e-9 {
        if (qpx * r_y - qpy * r_x).abs() > 1e-4 {
            return None;
        }
        let rr = r_x * r_x + r_y * r_y;
        if rr < 1e-12 {
            return None;
        }
        let t0 = (qpx * r_x + qpy * r_y) / rr;
        let t1 = t0 + (s_x * r_x + s_y * r_y) / rr;
        let lo = t0.min(t1).max(0.0);
        let hi = t0.max(t1).min(1.0);
        if lo <= hi - 1e-4 {
            let mid = (lo + hi) * 0.5;
            return Some((a.lerp(b, mid), mid, 0.5));
        }
        return None;
    }
    let t = (qpx * s_y - qpy * s_x) / denom;
    let u = (qpx * r_y - qpy * r_x) / denom;
    if (-1e-6..=1.0 + 1e-6).contains(&t) && (-1e-6..=1.0 + 1e-6).contains(&u) {
        Some((a.lerp(b, t), t, u))
    } else {
        None
    }
}

pub fn segments_cross(a: Point, b: Point, c: Point, d: Point) -> bool {
    segment_intersection(a, b, c, d).is_some()
}

/// Returns `(point, t_ab, t_cd)` only for proper non-collinear intersections.
/// Collinear shared-track overlaps are handled separately from transverse crossings.
pub fn transverse_segment_intersection(
    a: Point,
    b: Point,
    c: Point,
    d: Point,
) -> Option<(Point, f64, f64)> {
    let r_x = b.x - a.x;
    let r_y = b.y - a.y;
    let s_x = d.x - c.x;
    let s_y = d.y - c.y;
    let denom = r_x * s_y - r_y * s_x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let qpx = c.x - a.x;
    let qpy = c.y - a.y;
    let t = (qpx * s_y - qpy * s_x) / denom;
    let u = (qpx * r_y - qpy * r_x) / denom;
    if (-1e-6..=1.0 + 1e-6).contains(&t) && (-1e-6..=1.0 + 1e-6).contains(&u) {
        Some((a.lerp(b, t), t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)))
    } else {
        None
    }
}

/// Length of the collinear overlap between two segments (0 if not collinear).
pub fn collinear_overlap_length(a: Point, b: Point, c: Point, d: Point) -> f64 {
    let rx = b.x - a.x;
    let ry = b.y - a.y;
    let sx = d.x - c.x;
    let sy = d.y - c.y;
    let len = (rx * rx + ry * ry).sqrt();
    if len < 1e-6 || (rx * sy - ry * sx).abs() > 1e-4 * len {
        return 0.0;
    }
    if ((c.x - a.x) * ry - (c.y - a.y) * rx).abs() > 0.5 * len {
        return 0.0;
    }
    let ux = rx / len;
    let uy = ry / len;
    let proj = |p: Point| (p.x - a.x) * ux + (p.y - a.y) * uy;
    let (a0, a1) = (0.0f64, len);
    let p0 = proj(c);
    let p1 = proj(d);
    (a1.min(p0.max(p1)) - a0.max(p0.min(p1))).max(0.0)
}

pub fn rect_intersects_polygon(rect: &Rect, poly: &[Point]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    if !rect.intersects(&polygon_bounds(poly)) {
        return false;
    }
    if poly.iter().any(|&p| rect.contains_point(p)) {
        return true;
    }
    let corners = rect.corners();
    if corners.iter().any(|&c| point_in_polygon(c, poly)) {
        return true;
    }
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        if segment_intersects_polygon(a, b, poly) {
            return true;
        }
    }
    false
}

pub fn segment_intersects_rect(a: Point, b: Point, rect: &Rect) -> bool {
    if rect.strictly_contains_point(a) || rect.strictly_contains_point(b) {
        return true;
    }
    let corners = rect.corners();
    for i in 0..4 {
        let c = corners[i];
        let d = corners[(i + 1) % 4];
        if let Some((_, t_ab, t_cd)) = segment_intersection(a, b, c, d) {
            if (1e-4..=1.0 - 1e-4).contains(&t_ab) && (-1e-6..=1.0 + 1e-6).contains(&t_cd) {
                return true;
            }
        }
    }
    false
}

pub fn point_in_polygon(p: Point, poly: &[Point]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let pi = poly[i];
        let pj = poly[j];
        if point_on_segment(p, pj, pi) {
            return true;
        }
        if ((pi.y > p.y) != (pj.y > p.y))
            && (p.x < (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y) + pi.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn segment_intersects_polygon(a: Point, b: Point, poly: &[Point]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let strictly_in = |p: Point| {
        if !point_in_polygon(p, poly) {
            return false;
        }
        for i in 0..poly.len() {
            if point_on_segment(p, poly[i], poly[(i + 1) % poly.len()]) {
                return false;
            }
        }
        true
    };
    if strictly_in(a) || strictly_in(b) {
        return true;
    }
    for i in 0..poly.len() {
        let c = poly[i];
        let d = poly[(i + 1) % poly.len()];
        if let Some((_, t_ab, _)) = segment_intersection(a, b, c, d) {
            if (1e-4..=1.0 - 1e-4).contains(&t_ab) {
                return true;
            }
        }
    }
    false
}

/// Intersects the ray starting at `origin` heading towards `target` with a convex
/// polygon boundary (e.g. to compute shape-aware boundary ports).
pub fn ray_polygon_intersection(origin: Point, target: Point, poly: &[Point]) -> Option<Point> {
    let dx = target.x - origin.x;
    let dy = target.y - origin.y;
    let mut best_t = f64::INFINITY;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let ex = b.x - a.x;
        let ey = b.y - a.y;
        let denom = dx * ey - dy * ex;
        if denom.abs() < 1e-9 {
            continue;
        }
        let qx = a.x - origin.x;
        let qy = a.y - origin.y;
        let t = (qx * ey - qy * ex) / denom;
        let u = (qx * dy - qy * dx) / denom;
        if t > 1e-6 && (-1e-6..=1.0 + 1e-6).contains(&u) && t < best_t {
            best_t = t;
        }
    }
    if best_t.is_finite() {
        Some(Point::new(origin.x + dx * best_t, origin.y + dy * best_t))
    } else {
        None
    }
}

pub fn polygon_bounds(poly: &[Point]) -> Rect {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in poly {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    if poly.is_empty() {
        Rect::default()
    } else {
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

/// Separating Axis Theorem overlap test for two convex polygons.
pub fn convex_polygons_overlap(a: &[Point], b: &[Point]) -> bool {
    if a.len() < 3 || b.len() < 3 {
        return false;
    }
    for poly in [a, b] {
        for i in 0..poly.len() {
            let p1 = poly[i];
            let p2 = poly[(i + 1) % poly.len()];
            let nx = -(p2.y - p1.y);
            let ny = p2.x - p1.x;
            let len = (nx * nx + ny * ny).sqrt();
            if len < 1e-9 {
                continue;
            }
            let nx = nx / len;
            let ny = ny / len;
            let (min_a, max_a) = project_polygon(a, nx, ny);
            let (min_b, max_b) = project_polygon(b, nx, ny);
            if max_a <= min_b + 1e-4 || max_b <= min_a + 1e-4 {
                return false;
            }
        }
    }
    true
}

fn project_polygon(poly: &[Point], nx: f64, ny: f64) -> (f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for p in poly {
        let d = p.x * nx + p.y * ny;
        min = min.min(d);
        max = max.max(d);
    }
    (min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_intersection_cross() {
        let hit = segment_intersection(
            Point::new(0.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(10.0, 0.0),
        )
        .unwrap();
        assert!((hit.0.x - 5.0).abs() < 1e-6);
        assert!((hit.0.y - 5.0).abs() < 1e-6);
    }

    #[test]
    fn rect_overlap() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(10.0, 0.0, 10.0, 10.0);
        assert!(!a.intersects(&b));
        let c = Rect::new(9.5, 5.0, 10.0, 10.0);
        assert!(a.intersects(&c));
        assert!((a.intersection_area(&c) - 2.5).abs() < 1e-6);
    }

    #[test]
    fn diamond_overlap() {
        let d = vec![
            Point::new(10.0, 0.0),
            Point::new(20.0, 10.0),
            Point::new(10.0, 20.0),
            Point::new(0.0, 10.0),
        ];
        let corner = [
            Point::new(-5.0, -5.0),
            Point::new(5.0, -5.0),
            Point::new(5.0, 4.0),
            Point::new(-5.0, 4.0),
        ];
        assert!(!convex_polygons_overlap(&d, &corner));
        let hit = [
            Point::new(0.0, 0.0),
            Point::new(12.0, 0.0),
            Point::new(12.0, 12.0),
            Point::new(0.0, 12.0),
        ];
        assert!(convex_polygons_overlap(&d, &hit));
    }
}
