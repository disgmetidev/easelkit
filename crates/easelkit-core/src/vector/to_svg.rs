use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use tiny_skia::{FillRule, LineCap, LineJoin};

use super::{ClipNode, Op, Page, Paint, StrokeParams, base64, clip_chain, dash_array, image_key, num};
use crate::color::Rgba;
use crate::encode::{ImageFormat, Snapshot};
use crate::image_data::Bitmap;
use crate::matrix::Matrix;
use crate::path::{Path, Seg};
use crate::style::GradientKind;

#[derive(Default)]
struct Writer {
    defs: String,
    body: String,
    next_id: usize,
    paints: HashMap<String, String>,
    clips: HashMap<*const ClipNode, String>,
    images: HashMap<(u32, u32, u64), String>,
    open: Vec<*const ClipNode>,
}

pub fn write(page: &Page) -> String {
    let mut w = Writer::default();
    for op in &page.ops {
        w.op(op);
    }
    w.close_clips(0);
    let (width, height) = (page.width, page.height);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n"
    );
    if !w.defs.is_empty() {
        out.push_str("<defs>\n");
        out.push_str(&w.defs);
        out.push_str("</defs>\n");
    }
    out.push_str(&w.body);
    out.push_str("</svg>\n");
    out
}

fn path_data(path: &Path) -> String {
    let mut d = String::new();
    let mut push = |cmd: char, points: &[(f64, f64)]| {
        if !d.is_empty() {
            d.push(' ');
        }
        d.push(cmd);
        for (i, (x, y)) in points.iter().enumerate() {
            if i > 0 {
                d.push(' ');
            }
            let _ = write!(d, "{} {}", num(*x), num(*y));
        }
    };
    for seg in path.segments() {
        match *seg {
            Seg::Move(p) => push('M', &[(p.x, p.y)]),
            Seg::Line(p) => push('L', &[(p.x, p.y)]),
            Seg::Quad(c, p) => push('Q', &[(c.x, c.y), (p.x, p.y)]),
            Seg::Cubic(a, b, p) => push('C', &[(a.x, a.y), (b.x, b.y), (p.x, p.y)]),
            Seg::Close => push('Z', &[]),
        }
    }
    d
}

fn hex(c: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn matrix_attr(m: &Matrix) -> String {
    format!("matrix({} {} {} {} {} {})", num(m.a), num(m.b), num(m.c), num(m.d), num(m.e), num(m.f))
}

/// Opacity values are written with more precision than coordinates.
fn opacity(v: f64) -> String {
    let s = format!("{:.4}", v.clamp(0.0, 1.0));
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Writer {
    fn id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}{}", self.next_id)
    }

    fn op(&mut self, op: &Arc<Op>) {
        let clip = match &**op {
            Op::Fill { clip, .. } | Op::Stroke { clip, .. } | Op::Image { clip, .. } => clip,
        };
        self.set_clip(clip);
        match &**op {
            Op::Fill { path, rule, paint, alpha, .. } => {
                let (fill, extra) = self.paint_attrs("fill", paint, true, *alpha, true);
                let rule = if *rule == FillRule::EvenOdd { " fill-rule=\"evenodd\"" } else { "" };
                let _ = writeln!(self.body, "<path d=\"{}\" {fill}{extra}{rule}/>", path_data(path));
            }
            Op::Stroke { path, matrix, params, paint, alpha, .. } => {
                let (stroke, extra) = self.paint_attrs("stroke", paint, false, *alpha, false);
                let _ = writeln!(
                    self.body,
                    "<path d=\"{}\" fill=\"none\" {stroke}{extra}{} transform=\"{}\"/>",
                    path_data(path),
                    stroke_attrs(params),
                    matrix_attr(matrix)
                );
            }
            Op::Image { bitmap, matrix, smooth, alpha, .. } => {
                let id = self.image(bitmap);
                let rendering = if *smooth { "" } else { " image-rendering=\"optimizeSpeed\"" };
                let alpha_attr = if *alpha < 1.0 { format!(" opacity=\"{}\"", opacity(*alpha)) } else { String::new() };
                let _ = writeln!(self.body, "<use xlink:href=\"#{id}\" transform=\"{}\"{rendering}{alpha_attr}/>", matrix_attr(matrix));
            }
        }
    }

    // Groups stay open while consecutive operations share a clip chain.
    fn set_clip(&mut self, clip: &super::Clip) {
        let chain = clip_chain(clip);
        let common = self.open.iter().zip(&chain).take_while(|(a, b)| **a == Arc::as_ptr(b)).count();
        self.close_clips(common);
        for node in &chain[common..] {
            let ptr = Arc::as_ptr(node);
            let id = match self.clips.get(&ptr) {
                Some(id) => id.clone(),
                None => {
                    let id = self.id("c");
                    let rule = if node.rule == FillRule::EvenOdd { " clip-rule=\"evenodd\"" } else { "" };
                    let _ = writeln!(self.defs, "<clipPath id=\"{id}\"><path d=\"{}\"{rule}/></clipPath>", path_data(&node.path));
                    self.clips.insert(ptr, id.clone());
                    id
                }
            };
            let _ = writeln!(self.body, "<g clip-path=\"url(#{id})\">");
            self.open.push(ptr);
        }
    }

    fn close_clips(&mut self, keep: usize) {
        while self.open.len() > keep {
            self.open.pop();
            self.body.push_str("</g>\n");
        }
    }

    /// Returns the attribute that sets the paint and the opacity attribute, if one is needed.
    /// Fills are in device space, so their gradients carry the matrix; strokes inherit it from the element.
    fn paint_attrs(&mut self, name: &str, paint: &Paint, apply_matrix: bool, alpha: f64, fill: bool) -> (String, String) {
        let opacity_name = if fill { "fill-opacity" } else { "stroke-opacity" };
        match paint {
            Paint::Solid(c) => {
                let a = c.a as f64 / 255.0 * alpha;
                let extra = if a < 1.0 { format!(" {opacity_name}=\"{}\"", opacity(a)) } else { String::new() };
                (format!("{name}=\"{}\"", hex(*c)), extra)
            }
            Paint::Gradient { gradient, matrix } => {
                let id = self.gradient(gradient, apply_matrix.then_some(matrix));
                let extra = if alpha < 1.0 { format!(" {opacity_name}=\"{}\"", opacity(alpha)) } else { String::new() };
                (format!("{name}=\"url(#{id})\""), extra)
            }
        }
    }

    fn gradient(&mut self, g: &crate::style::Gradient, matrix: Option<&Matrix>) -> String {
        let transform = matrix.map(|m| format!(" gradientTransform=\"{}\"", matrix_attr(m))).unwrap_or_default();
        let mut stops = String::new();
        for (offset, c) in g.stops() {
            let a = if c.a < 255 { format!(" stop-opacity=\"{}\"", opacity(c.a as f64 / 255.0)) } else { String::new() };
            let _ = write!(stops, "<stop offset=\"{}\" stop-color=\"{}\"{a}/>", opacity(*offset), hex(*c));
        }
        let (tag, geometry) = match *g.kind() {
            GradientKind::Linear { x0, y0, x1, y1 } => {
                ("linearGradient", format!("x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"", num(x0), num(y0), num(x1), num(y1)))
            }
            GradientKind::Radial { x0, y0, r0, x1, y1, r1 } => (
                "radialGradient",
                format!(
                    "cx=\"{}\" cy=\"{}\" r=\"{}\" fx=\"{}\" fy=\"{}\" fr=\"{}\"",
                    num(x1),
                    num(y1),
                    num(r1),
                    num(x0),
                    num(y0),
                    num(r0)
                ),
            ),
            GradientKind::Conic { .. } => return "none".to_string(),
        };
        let body = format!("<{tag} gradientUnits=\"userSpaceOnUse\" {geometry}{transform}>{stops}</{tag}>");
        if let Some(id) = self.paints.get(&body) {
            return id.clone();
        }
        let id = self.id("g");
        let with_id = body.replacen(&format!("<{tag} "), &format!("<{tag} id=\"{id}\" "), 1);
        let _ = writeln!(self.defs, "{with_id}");
        self.paints.insert(body, id.clone());
        id
    }

    fn image(&mut self, bitmap: &Bitmap) -> String {
        let (w, h, hash) = image_key(bitmap);
        let key = (w, h, hash);
        if let Some(id) = self.images.get(&key) {
            return id.clone();
        }
        let id = self.id("i");
        let snapshot = Snapshot { width: w, height: h, data: bitmap.pixmap().data().to_vec() };
        let png = snapshot.encode(ImageFormat::Png { compression: 6 }).unwrap_or_default();
        let _ = writeln!(
            self.defs,
            "<image id=\"{id}\" width=\"{w}\" height=\"{h}\" preserveAspectRatio=\"none\" xlink:href=\"data:image/png;base64,{}\"/>",
            base64(&png)
        );
        self.images.insert(key, id.clone());
        id
    }
}

fn stroke_attrs(p: &StrokeParams) -> String {
    let cap = match p.cap {
        LineCap::Butt => "butt",
        LineCap::Round => "round",
        LineCap::Square => "square",
    };
    let join = match p.join {
        LineJoin::Miter | LineJoin::MiterClip => "miter",
        LineJoin::Round => "round",
        LineJoin::Bevel => "bevel",
    };
    let mut s = format!(
        " stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{}\"",
        num(p.width),
        num(p.miter_limit)
    );
    if let Some(dash) = dash_array(p) {
        let list: Vec<String> = dash.iter().map(|v| num(*v)).collect();
        let _ = write!(s, " stroke-dasharray=\"{}\"", list.join(" "));
        if p.dash_offset != 0.0 {
            let _ = write!(s, " stroke-dashoffset=\"{}\"", num(p.dash_offset));
        }
    }
    s
}
