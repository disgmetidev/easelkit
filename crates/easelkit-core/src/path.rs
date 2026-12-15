use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::error::{Error, Result};
use crate::matrix::Matrix;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

/// A canvas path. Points are stored after being mapped through the matrix that was
/// active when they were added, as the Canvas specification requires.
#[derive(Clone, Debug, Default)]
pub struct Path {
    segs: Vec<Seg>,
    start: Option<Point>,
    current: Option<Point>,
}

const COORD_LIMIT: f64 = 1.0e7;

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

impl Path {
    pub fn new() -> Self {
        Path::default()
    }

    pub fn is_empty(&self) -> bool {
        self.segs.is_empty()
    }

    pub fn segments(&self) -> &[Seg] {
        &self.segs
    }

    pub fn current_point(&self) -> Option<Point> {
        self.current
    }

    pub fn clear(&mut self) {
        *self = Path::default();
    }

    fn map(m: &Matrix, x: f64, y: f64) -> Point {
        let (x, y) = m.apply(x, y);
        Point::new(x, y)
    }

    // After close_path a new subpath starts implicitly at the old start point.
    fn reopen(&mut self) {
        if let (Some(Seg::Close), Some(p)) = (self.segs.last(), self.start) {
            self.segs.push(Seg::Move(p));
        }
    }

    pub fn move_to(&mut self, m: &Matrix, x: f64, y: f64) {
        if !finite(&[x, y]) {
            return;
        }
        let p = Self::map(m, x, y);
        self.segs.push(Seg::Move(p));
        self.start = Some(p);
        self.current = Some(p);
    }

    pub fn line_to(&mut self, m: &Matrix, x: f64, y: f64) {
        if !finite(&[x, y]) {
            return;
        }
        if self.current.is_none() {
            return self.move_to(m, x, y);
        }
        self.reopen();
        let p = Self::map(m, x, y);
        self.segs.push(Seg::Line(p));
        self.current = Some(p);
    }

    pub fn quad_to(&mut self, m: &Matrix, cx: f64, cy: f64, x: f64, y: f64) {
        if !finite(&[cx, cy, x, y]) {
            return;
        }
        if self.current.is_none() {
            self.move_to(m, cx, cy);
        }
        self.reopen();
        let c = Self::map(m, cx, cy);
        let p = Self::map(m, x, y);
        self.segs.push(Seg::Quad(c, p));
        self.current = Some(p);
    }

    pub fn cubic_to(&mut self, m: &Matrix, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        if !finite(&[c1x, c1y, c2x, c2y, x, y]) {
            return;
        }
        if self.current.is_none() {
            self.move_to(m, c1x, c1y);
        }
        self.reopen();
        let c1 = Self::map(m, c1x, c1y);
        let c2 = Self::map(m, c2x, c2y);
        let p = Self::map(m, x, y);
        self.segs.push(Seg::Cubic(c1, c2, p));
        self.current = Some(p);
    }

    pub fn close(&mut self) {
        if self.current.is_some() && !matches!(self.segs.last(), Some(Seg::Close)) {
            self.segs.push(Seg::Close);
        }
        self.current = self.start;
    }

    pub fn rect(&mut self, m: &Matrix, x: f64, y: f64, w: f64, h: f64) {
        if !finite(&[x, y, w, h]) {
            return;
        }
        self.move_to(m, x, y);
        self.line_to(m, x + w, y);
        self.line_to(m, x + w, y + h);
        self.line_to(m, x, y + h);
        self.close();
    }

    /// Radii are given per corner in the order top-left, top-right, bottom-right, bottom-left.
    pub fn round_rect(&mut self, m: &Matrix, x: f64, y: f64, w: f64, h: f64, radii: [f64; 4]) -> Result<()> {
        if !finite(&[x, y, w, h]) || !finite(&radii) {
            return Ok(());
        }
        if radii.iter().any(|r| *r < 0.0) {
            return Err(Error::IndexSize("roundRect radii must not be negative".into()));
        }
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        let [tl, tr, br, bl] = radii;
        let sides = [(tl + tr, w), (tr + br, h), (br + bl, w), (bl + tl, h)];
        let scale = sides
            .iter()
            .filter(|(sum, _)| *sum > 0.0)
            .map(|(sum, len)| len / sum)
            .fold(1.0_f64, f64::min);
        let [tl, tr, br, bl] = [tl * scale, tr * scale, br * scale, bl * scale];

        self.move_to(m, x + tl, y);
        self.line_to(m, x + w - tr, y);
        self.corner(m, x + w - tr, y + tr, tr, -FRAC_PI_2);
        self.line_to(m, x + w, y + h - br);
        self.corner(m, x + w - br, y + h - br, br, 0.0);
        self.line_to(m, x + bl, y + h);
        self.corner(m, x + bl, y + h - bl, bl, FRAC_PI_2);
        self.line_to(m, x, y + tl);
        self.corner(m, x + tl, y + tl, tl, PI);
        self.close();
        Ok(())
    }

    fn corner(&mut self, m: &Matrix, cx: f64, cy: f64, r: f64, start: f64) {
        if r > 0.0 {
            self.push_arc(m, cx, cy, r, r, 0.0, start, FRAC_PI_2);
        }
    }

    pub fn arc(&mut self, m: &Matrix, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.ellipse(m, x, y, r, r, 0.0, start, end, ccw)
    }

    pub fn ellipse(
        &mut self,
        m: &Matrix,
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        rotation: f64,
        start: f64,
        end: f64,
        ccw: bool,
    ) -> Result<()> {
        if !finite(&[x, y, rx, ry, rotation, start, end]) {
            return Ok(());
        }
        if rx < 0.0 || ry < 0.0 {
            return Err(Error::IndexSize("radius must not be negative".into()));
        }
        let sweep = sweep_angle(start, end, ccw);
        let (sin_r, cos_r) = rotation.sin_cos();
        let (sin_s, cos_s) = start.sin_cos();
        let first = (
            x + rx * cos_s * cos_r - ry * sin_s * sin_r,
            y + rx * cos_s * sin_r + ry * sin_s * cos_r,
        );
        self.line_to(m, first.0, first.1);
        if rx > 0.0 && ry > 0.0 {
            self.push_arc(m, x, y, rx, ry, rotation, start, sweep);
        }
        Ok(())
    }

    // Splits the arc into pieces of at most a quarter turn and approximates each with a cubic.
    // For a piece of angle d the control handle length is k = 4/3 * tan(d/4) times the
    // derivative of the ellipse at the end point.
    fn push_arc(&mut self, m: &Matrix, cx: f64, cy: f64, rx: f64, ry: f64, rot: f64, start: f64, sweep: f64) {
        if sweep == 0.0 {
            return;
        }
        let pieces = (sweep.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
        let step = sweep / pieces as f64;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let (sin_r, cos_r) = rot.sin_cos();
        let at = |t: f64| {
            let (s, c) = t.sin_cos();
            (cx + rx * c * cos_r - ry * s * sin_r, cy + rx * c * sin_r + ry * s * cos_r)
        };
        let deriv = |t: f64| {
            let (s, c) = t.sin_cos();
            (-rx * s * cos_r - ry * c * sin_r, -rx * s * sin_r + ry * c * cos_r)
        };
        for i in 0..pieces {
            let t0 = start + step * i as f64;
            let t1 = t0 + step;
            let (p0, d0) = (at(t0), deriv(t0));
            let (p1, d1) = (at(t1), deriv(t1));
            self.cubic_to(
                m,
                p0.0 + k * d0.0,
                p0.1 + k * d0.1,
                p1.0 - k * d1.0,
                p1.1 - k * d1.1,
                p1.0,
                p1.1,
            );
        }
    }

    pub fn arc_to(&mut self, m: &Matrix, x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Result<()> {
        if !finite(&[x1, y1, x2, y2, r]) {
            return Ok(());
        }
        if r < 0.0 {
            return Err(Error::IndexSize("radius must not be negative".into()));
        }
        if self.current.is_none() {
            self.move_to(m, x1, y1);
        }
        let Some(inv) = m.invert() else { return Ok(()) };
        let cur = self.current.unwrap_or(Point::new(x1, y1));
        let (x0, y0) = inv.apply(cur.x, cur.y);

        let (ax, ay) = (x0 - x1, y0 - y1);
        let (bx, by) = (x2 - x1, y2 - y1);
        let la = ax.hypot(ay);
        let lb = bx.hypot(by);
        let cross = ax * by - ay * bx;
        if r == 0.0 || la == 0.0 || lb == 0.0 || cross.abs() < 1e-12 * la * lb {
            self.line_to(m, x1, y1);
            return Ok(());
        }
        let (ux, uy) = (ax / la, ay / la);
        let (vx, vy) = (bx / lb, by / lb);
        let half = (ux * vx + uy * vy).clamp(-1.0, 1.0).acos() / 2.0;
        let tangent = r / half.tan();
        let t0 = (x1 + ux * tangent, y1 + uy * tangent);
        let t1 = (x1 + vx * tangent, y1 + vy * tangent);
        let (mx, my) = (ux + vx, uy + vy);
        let ml = mx.hypot(my);
        let dist = r / half.sin();
        let center = (x1 + mx / ml * dist, y1 + my / ml * dist);

        let a0 = (t0.1 - center.1).atan2(t0.0 - center.0);
        let a1 = (t1.1 - center.1).atan2(t1.0 - center.0);
        let mut sweep = a1 - a0;
        while sweep > PI {
            sweep -= TAU;
        }
        while sweep < -PI {
            sweep += TAU;
        }
        self.line_to(m, t0.0, t0.1);
        self.push_arc(m, center.0, center.1, r, r, 0.0, a0, sweep);
        Ok(())
    }

    pub fn transformed(&self, m: &Matrix) -> Path {
        let map = |p: &Point| Self::map(m, p.x, p.y);
        let segs = self
            .segs
            .iter()
            .map(|s| match s {
                Seg::Move(p) => Seg::Move(map(p)),
                Seg::Line(p) => Seg::Line(map(p)),
                Seg::Quad(c, p) => Seg::Quad(map(c), map(p)),
                Seg::Cubic(a, b, p) => Seg::Cubic(map(a), map(b), map(p)),
                Seg::Close => Seg::Close,
            })
            .collect();
        Path {
            segs,
            start: self.start.as_ref().map(map),
            current: self.current.as_ref().map(map),
        }
    }

    /// Converts to a tiny-skia path. Returns None for paths with nothing to draw.
    pub fn to_skia(&self) -> Option<tiny_skia::Path> {
        // The rasterizer uses fixed-point math and panics on coordinates near 1e9, so
        // absurdly large values are clamped. Anything this far out is off the canvas anyway.
        let f = |v: f64| v.clamp(-COORD_LIMIT, COORD_LIMIT) as f32;
        let mut b = tiny_skia::PathBuilder::new();
        for seg in &self.segs {
            match *seg {
                Seg::Move(p) => b.move_to(f(p.x), f(p.y)),
                Seg::Line(p) => b.line_to(f(p.x), f(p.y)),
                Seg::Quad(c, p) => b.quad_to(f(c.x), f(c.y), f(p.x), f(p.y)),
                Seg::Cubic(c1, c2, p) => b.cubic_to(f(c1.x), f(c1.y), f(c2.x), f(c2.y), f(p.x), f(p.y)),
                Seg::Close => b.close(),
            }
        }
        b.finish()
    }
}

impl Path {
    /// Appends the segments of `other`, which must already be in this path's space.
    pub fn append(&mut self, other: &Path) {
        if other.segs.is_empty() {
            return;
        }
        self.segs.extend_from_slice(&other.segs);
        self.start = other.start;
        self.current = other.current;
    }

    /// Parses SVG path data in user space. Parsing stops at the first error and keeps
    /// what was read so far, which is what browsers do for `new Path2D(string)`.
    pub fn from_svg(data: &str) -> Path {
        use svgtypes::{SimplePathSegment as S, SimplifyingPathParser};
        let mut path = Path::new();
        let id = Matrix::IDENTITY;
        for seg in SimplifyingPathParser::from(data) {
            let Ok(seg) = seg else { break };
            match seg {
                S::MoveTo { x, y } => path.move_to(&id, x, y),
                S::LineTo { x, y } => path.line_to(&id, x, y),
                S::CurveTo { x1, y1, x2, y2, x, y } => path.cubic_to(&id, x1, y1, x2, y2, x, y),
                S::Quadratic { x1, y1, x, y } => path.quad_to(&id, x1, y1, x, y),
                S::ClosePath => path.close(),
            }
        }
        path
    }

    pub fn from_skia(path: &tiny_skia::Path) -> Path {
        use tiny_skia::PathSegment as S;
        let mut out = Path::new();
        let id = Matrix::IDENTITY;
        let pt = |p: tiny_skia::Point| (p.x as f64, p.y as f64);
        for seg in path.segments() {
            match seg {
                S::MoveTo(p) => out.move_to(&id, pt(p).0, pt(p).1),
                S::LineTo(p) => out.line_to(&id, pt(p).0, pt(p).1),
                S::QuadTo(c, p) => out.quad_to(&id, pt(c).0, pt(c).1, pt(p).0, pt(p).1),
                S::CubicTo(a, b, p) => out.cubic_to(&id, pt(a).0, pt(a).1, pt(b).0, pt(b).1, pt(p).0, pt(p).1),
                S::Close => out.close(),
            }
        }
        out
    }

    /// Bounding box of the control points: (min_x, min_y, max_x, max_y).
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let mut b: Option<(f64, f64, f64, f64)> = None;
        let mut add = |p: &Point| {
            let e = b.get_or_insert((p.x, p.y, p.x, p.y));
            e.0 = e.0.min(p.x);
            e.1 = e.1.min(p.y);
            e.2 = e.2.max(p.x);
            e.3 = e.3.max(p.y);
        };
        for seg in &self.segs {
            match seg {
                Seg::Move(p) | Seg::Line(p) => add(p),
                Seg::Quad(c, p) => {
                    add(c);
                    add(p);
                }
                Seg::Cubic(a, c, p) => {
                    add(a);
                    add(c);
                    add(p);
                }
                Seg::Close => {}
            }
        }
        b
    }

    /// Whether the point lies inside the filled path. Every subpath is treated as closed.
    pub fn contains(&self, x: f64, y: f64, rule: tiny_skia::FillRule) -> bool {
        if !finite(&[x, y]) {
            return false;
        }
        let mut winding = 0i32;
        let mut crossings = 0u32;
        let mut edge = |a: Point, b: Point| {
            if (a.y <= y) != (b.y <= y) {
                let t = (y - a.y) / (b.y - a.y);
                if a.x + t * (b.x - a.x) > x {
                    crossings += 1;
                    winding += if b.y > a.y { 1 } else { -1 };
                }
            }
        };
        let mut start = None;
        let mut cur = Point::new(0.0, 0.0);
        for seg in &self.segs {
            match *seg {
                Seg::Move(p) => {
                    if let Some(s) = start {
                        edge(cur, s);
                    }
                    start = Some(p);
                    cur = p;
                }
                Seg::Line(p) => {
                    edge(cur, p);
                    cur = p;
                }
                Seg::Quad(c, p) => {
                    let n = curve_steps(&[cur, c, p]);
                    let mut prev = cur;
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1.0 - t;
                        let q = Point::new(
                            u * u * cur.x + 2.0 * u * t * c.x + t * t * p.x,
                            u * u * cur.y + 2.0 * u * t * c.y + t * t * p.y,
                        );
                        edge(prev, q);
                        prev = q;
                    }
                    cur = p;
                }
                Seg::Cubic(a, b, p) => {
                    let n = curve_steps(&[cur, a, b, p]);
                    let mut prev = cur;
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1.0 - t;
                        let q = Point::new(
                            u * u * u * cur.x + 3.0 * u * u * t * a.x + 3.0 * u * t * t * b.x + t * t * t * p.x,
                            u * u * u * cur.y + 3.0 * u * u * t * a.y + 3.0 * u * t * t * b.y + t * t * t * p.y,
                        );
                        edge(prev, q);
                        prev = q;
                    }
                    cur = p;
                }
                Seg::Close => {
                    if let Some(s) = start {
                        edge(cur, s);
                        cur = s;
                    }
                }
            }
        }
        if let Some(s) = start {
            edge(cur, s);
        }
        match rule {
            tiny_skia::FillRule::Winding => winding != 0,
            tiny_skia::FillRule::EvenOdd => crossings % 2 == 1,
        }
    }
}

fn curve_steps(points: &[Point]) -> usize {
    let len: f64 = points.windows(2).map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y)).sum();
    (len.sqrt() * 2.0).ceil().clamp(8.0, 200.0) as usize
}

// Canvas arc rules: a full turn or more is clamped to exactly one turn,
// otherwise the angle is taken modulo a turn in the requested direction.
fn sweep_angle(start: f64, end: f64, ccw: bool) -> f64 {
    let delta = end - start;
    if !ccw {
        if delta >= TAU {
            TAU
        } else {
            delta.rem_euclid(TAU)
        }
    } else if -delta >= TAU {
        -TAU
    } else {
        -((-delta).rem_euclid(TAU))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const I: Matrix = Matrix::IDENTITY;

    fn last_point(p: &Path) -> Point {
        p.current_point().unwrap()
    }

    #[test]
    fn line_to_without_subpath_starts_one() {
        let mut p = Path::new();
        p.line_to(&I, 5.0, 6.0);
        assert_eq!(p.segments(), &[Seg::Move(Point::new(5.0, 6.0))]);
    }

    #[test]
    fn non_finite_input_is_ignored() {
        let mut p = Path::new();
        p.move_to(&I, f64::NAN, 1.0);
        p.line_to(&I, 1.0, f64::INFINITY);
        assert!(p.is_empty());
    }

    #[test]
    fn matrix_is_applied_when_adding_points() {
        let mut p = Path::new();
        p.move_to(&Matrix::scaling(2.0, 3.0), 1.0, 1.0);
        assert_eq!(last_point(&p), Point::new(2.0, 3.0));
    }

    #[test]
    fn close_then_line_reopens_at_start() {
        let mut p = Path::new();
        p.move_to(&I, 1.0, 1.0);
        p.line_to(&I, 5.0, 1.0);
        p.close();
        p.line_to(&I, 3.0, 3.0);
        let segs = p.segments();
        assert_eq!(segs[2], Seg::Close);
        assert_eq!(segs[3], Seg::Move(Point::new(1.0, 1.0)));
        assert_eq!(segs[4], Seg::Line(Point::new(3.0, 3.0)));
    }

    #[test]
    fn full_circle_ends_where_it_starts() {
        let mut p = Path::new();
        p.arc(&I, 10.0, 10.0, 5.0, 0.0, TAU, false).unwrap();
        let end = last_point(&p);
        assert!((end.x - 15.0).abs() < 1e-9 && (end.y - 10.0).abs() < 1e-9);
        let cubics = p.segments().iter().filter(|s| matches!(s, Seg::Cubic(..))).count();
        assert_eq!(cubics, 4);
    }

    #[test]
    fn arc_midpoints_lie_on_the_circle() {
        let mut p = Path::new();
        p.arc(&I, 0.0, 0.0, 10.0, 0.0, PI, false).unwrap();
        for seg in p.segments() {
            if let Seg::Cubic(_, _, end) = seg {
                assert!((end.x.hypot(end.y) - 10.0).abs() < 1e-9);
            }
        }
        let end = last_point(&p);
        assert!((end.x + 10.0).abs() < 1e-9 && end.y.abs() < 1e-9);
    }

    #[test]
    fn counter_clockwise_arc_goes_the_other_way() {
        let mut p = Path::new();
        p.arc(&I, 0.0, 0.0, 10.0, 0.0, PI, true).unwrap();
        let end = last_point(&p);
        assert!((end.x + 10.0).abs() < 1e-9);
        let first_ctrl = p.segments().iter().find_map(|s| match s {
            Seg::Cubic(c, _, _) => Some(*c),
            _ => None,
        });
        assert!(first_ctrl.unwrap().y < 0.0);
    }

    #[test]
    fn negative_radius_is_an_error() {
        let mut p = Path::new();
        assert!(p.arc(&I, 0.0, 0.0, -1.0, 0.0, 1.0, false).is_err());
        assert!(p.arc_to(&I, 0.0, 0.0, 1.0, 1.0, -1.0).is_err());
        assert!(p.round_rect(&I, 0.0, 0.0, 1.0, 1.0, [-1.0, 0.0, 0.0, 0.0]).is_err());
    }

    #[test]
    fn arc_to_right_angle_hits_tangent_points() {
        let mut p = Path::new();
        p.move_to(&I, 0.0, 0.0);
        p.arc_to(&I, 10.0, 0.0, 10.0, 10.0, 5.0).unwrap();
        let end = last_point(&p);
        assert!((end.x - 10.0).abs() < 1e-9 && (end.y - 5.0).abs() < 1e-9);
        let tangent = p.segments().iter().find_map(|s| match s {
            Seg::Line(q) => Some(*q),
            _ => None,
        });
        let tangent = tangent.unwrap();
        assert!((tangent.x - 5.0).abs() < 1e-9 && tangent.y.abs() < 1e-9);
    }

    #[test]
    fn arc_to_collinear_degenerates_to_line() {
        let mut p = Path::new();
        p.move_to(&I, 0.0, 0.0);
        p.arc_to(&I, 5.0, 0.0, 10.0, 0.0, 3.0).unwrap();
        assert_eq!(p.segments().last(), Some(&Seg::Line(Point::new(5.0, 0.0))));
    }

    #[test]
    fn round_rect_scales_oversized_radii() {
        let mut p = Path::new();
        p.round_rect(&I, 0.0, 0.0, 10.0, 10.0, [100.0; 4]).unwrap();
        for seg in p.segments() {
            if let Seg::Cubic(_, _, e) = seg {
                assert!(e.x >= -1e-9 && e.x <= 10.0 + 1e-9 && e.y >= -1e-9 && e.y <= 10.0 + 1e-9);
            }
        }
    }

    #[test]
    fn rect_produces_closed_square() {
        let mut p = Path::new();
        p.rect(&I, 1.0, 2.0, 3.0, 4.0);
        assert_eq!(p.segments().len(), 5);
        assert_eq!(p.segments()[4], Seg::Close);
        assert_eq!(last_point(&p), Point::new(1.0, 2.0));
    }

    #[test]
    fn empty_path_has_no_skia_path() {
        assert!(Path::new().to_skia().is_none());
        let mut p = Path::new();
        p.rect(&I, 0.0, 0.0, 4.0, 4.0);
        assert!(p.to_skia().is_some());
    }
}
