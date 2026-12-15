use std::collections::HashMap;
use std::sync::Arc;

use pdf_writer::types::{ColorSpaceOperand, FunctionShadingType, LineCapStyle, LineJoinStyle, MaskType};
use pdf_writer::{Content, Date, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};
use tiny_skia::{FillRule, LineCap, LineJoin};

use super::{ClipNode, Op, Page, Paint, StrokeParams, clip_chain, cubic_segments, dash_array, image_key, straight_rgba};
use crate::color::Rgba;
use crate::image_data::Bitmap;
use crate::matrix::Matrix;
use crate::path::{Path, Seg};
use crate::style::{Gradient, GradientKind};

/// Document metadata. Times are seconds since the Unix epoch.
#[derive(Clone, Debug, Default)]
pub struct PdfInfo {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub created: Option<i64>,
    pub modified: Option<i64>,
}

#[derive(Default)]
struct Resources {
    gs: Vec<(String, Ref)>,
    gs_keys: HashMap<String, String>,
    images: Vec<(String, Ref)>,
    patterns: Vec<(String, Ref)>,
    pattern_keys: HashMap<String, String>,
    masks: HashMap<String, Ref>,
}

struct Builder {
    pdf: Pdf,
    next: i32,
    images: HashMap<(u32, u32, u64, bool), Ref>,
}

pub fn write(pages: &[Page], info: &PdfInfo) -> Vec<u8> {
    let mut b = Builder { pdf: Pdf::new(), next: 1, images: HashMap::new() };
    let catalog = b.alloc();
    let tree = b.alloc();
    let info_ref = b.alloc();
    let page_refs: Vec<Ref> = pages.iter().map(|_| b.alloc()).collect();

    b.pdf.catalog(catalog).pages(tree);
    b.pdf.pages(tree).kids(page_refs.iter().copied()).count(pages.len() as i32);
    b.write_info(info_ref, info);

    for (page, page_ref) in pages.iter().zip(&page_refs) {
        b.write_page(page, *page_ref, tree);
    }
    b.pdf.finish()
}

fn f(v: f64) -> f32 {
    v as f32
}

fn affine(m: &Matrix) -> [f32; 6] {
    [f(m.a), f(m.b), f(m.c), f(m.d), f(m.e), f(m.f)]
}

fn deflate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 6)
}

fn rgb(c: Rgba) -> [f32; 3] {
    [c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0]
}

fn write_path(c: &mut Content, path: &Path) {
    for seg in cubic_segments(path) {
        match seg {
            Seg::Move(p) => c.move_to(f(p.x), f(p.y)),
            Seg::Line(p) => c.line_to(f(p.x), f(p.y)),
            Seg::Cubic(a, b, p) => c.cubic_to(f(a.x), f(a.y), f(b.x), f(b.y), f(p.x), f(p.y)),
            Seg::Close => c.close_path(),
            Seg::Quad(..) => c,
        };
    }
}

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian calendar.
fn civil(days: i64) -> (i64, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn pdf_date(seconds: i64) -> Date {
    let (year, month, day) = civil(seconds.div_euclid(86_400));
    let rest = seconds.rem_euclid(86_400);
    Date::new(year.clamp(0, 9999) as u16)
        .month(month)
        .day(day)
        .hour((rest / 3600) as u8)
        .minute((rest % 3600 / 60) as u8)
        .second((rest % 60) as u8)
        .utc_offset_hour(0)
}

struct Stop {
    offset: f64,
    color: Rgba,
}

/// Stops covering the whole 0 to 1 range with strictly increasing offsets.
fn normalized_stops(g: &Gradient) -> Vec<Stop> {
    let mut stops: Vec<Stop> = g.stops().iter().map(|(offset, color)| Stop { offset: *offset, color: *color }).collect();
    if let Some(first) = stops.first().filter(|s| s.offset > 0.0) {
        stops.insert(0, Stop { offset: 0.0, color: first.color });
    }
    if let Some(last) = stops.last().filter(|s| s.offset < 1.0) {
        stops.push(Stop { offset: 1.0, color: last.color });
    }
    for i in 1..stops.len() {
        let floor = stops[i - 1].offset + 1e-6;
        if stops[i].offset < floor {
            stops[i].offset = floor.min(1.0);
        }
    }
    stops
}

impl Builder {
    fn alloc(&mut self) -> Ref {
        let r = Ref::new(self.next);
        self.next += 1;
        r
    }

    fn write_info(&mut self, id: Ref, info: &PdfInfo) {
        let mut doc = self.pdf.document_info(id);
        if let Some(v) = &info.title {
            doc.title(TextStr(v));
        }
        if let Some(v) = &info.author {
            doc.author(TextStr(v));
        }
        if let Some(v) = &info.subject {
            doc.subject(TextStr(v));
        }
        if let Some(v) = &info.keywords {
            doc.keywords(TextStr(v));
        }
        if let Some(v) = &info.creator {
            doc.creator(TextStr(v));
        }
        doc.producer(TextStr("easelkit"));
        if let Some(t) = info.created {
            doc.creation_date(pdf_date(t));
        }
        if let Some(t) = info.modified {
            doc.modified_date(pdf_date(t));
        }
    }

    fn write_page(&mut self, page: &Page, page_ref: Ref, tree: Ref) {
        let (w, h) = (page.width as f64, page.height as f64);
        let mut res = Resources::default();
        let mut content = Content::new();
        content.save_state();
        content.transform([1.0, 0.0, 0.0, -1.0, 0.0, f(h)]);
        let mut open: Vec<*const ClipNode> = Vec::new();
        for op in &page.ops {
            let clip = match &**op {
                Op::Fill { clip, .. } | Op::Stroke { clip, .. } | Op::Image { clip, .. } => clip,
            };
            let chain = clip_chain(clip);
            let common = open.iter().zip(&chain).take_while(|(a, b)| **a == Arc::as_ptr(b)).count();
            while open.len() > common {
                open.pop();
                content.restore_state();
            }
            for node in &chain[common..] {
                content.save_state();
                if node.path.is_empty() {
                    content.rect(0.0, 0.0, 0.0, 0.0);
                } else {
                    write_path(&mut content, &node.path);
                }
                if node.rule == FillRule::EvenOdd {
                    content.clip_even_odd();
                } else {
                    content.clip_nonzero();
                }
                content.end_path();
                open.push(Arc::as_ptr(node));
            }
            self.write_op(&mut content, &mut res, op, w, h);
        }
        for _ in &open {
            content.restore_state();
        }
        content.restore_state();

        let content_ref = self.alloc();
        let data = deflate(content.finish().as_slice());
        self.pdf.stream(content_ref, &data).filter(Filter::FlateDecode);

        let mut page_writer = self.pdf.page(page_ref);
        page_writer.media_box(Rect::new(0.0, 0.0, f(w), f(h))).parent(tree).contents(content_ref);
        let mut resources = page_writer.resources();
        if !res.gs.is_empty() {
            let mut dict = resources.ext_g_states();
            for (name, r) in &res.gs {
                dict.pair(Name(name.as_bytes()), *r);
            }
        }
        if !res.images.is_empty() {
            let mut dict = resources.x_objects();
            for (name, r) in &res.images {
                dict.pair(Name(name.as_bytes()), *r);
            }
        }
        if !res.patterns.is_empty() {
            let mut dict = resources.patterns();
            for (name, r) in &res.patterns {
                dict.pair(Name(name.as_bytes()), *r);
            }
        }
    }

    fn write_op(&mut self, c: &mut Content, res: &mut Resources, op: &Op, w: f64, h: f64) {
        match op {
            Op::Fill { path, rule, paint, alpha, .. } => {
                if path.is_empty() {
                    return;
                }
                c.save_state();
                if !self.apply_paint(c, res, paint, *alpha, true, w, h) {
                    c.restore_state();
                    return;
                }
                write_path(c, path);
                if *rule == FillRule::EvenOdd {
                    c.fill_even_odd();
                } else {
                    c.fill_nonzero();
                }
                c.restore_state();
            }
            Op::Stroke { path, matrix, params, paint, alpha, .. } => {
                if path.is_empty() {
                    return;
                }
                c.save_state();
                if !self.apply_paint(c, res, paint, *alpha, false, w, h) {
                    c.restore_state();
                    return;
                }
                c.transform(affine(matrix));
                stroke_state(c, params);
                write_path(c, path);
                c.stroke();
                c.restore_state();
            }
            Op::Image { bitmap, matrix, smooth, alpha, .. } => {
                let name = self.image(res, bitmap, *smooth);
                let (iw, ih) = (bitmap.width() as f64, bitmap.height() as f64);
                // The unit square of an image XObject has its origin at the bottom left.
                let m = matrix.mul(&Matrix::new(iw, 0.0, 0.0, -ih, 0.0, ih));
                c.save_state();
                if *alpha < 1.0 {
                    let gs = self.alpha_state(res, *alpha, None);
                    c.set_parameters(Name(gs.as_bytes()));
                }
                c.transform(affine(&m));
                c.x_object(Name(name.as_bytes()));
                c.restore_state();
            }
        }
    }

    /// Sets the graphics state and colour for a fill or stroke. False when nothing is painted.
    #[allow(clippy::too_many_arguments)]
    fn apply_paint(&mut self, c: &mut Content, res: &mut Resources, paint: &Paint, alpha: f64, fill: bool, w: f64, h: f64) -> bool {
        match paint {
            Paint::Solid(color) => {
                self.solid(c, res, *color, alpha, fill);
                true
            }
            Paint::Gradient { gradient, matrix } => {
                let stops = normalized_stops(gradient);
                match stops.as_slice() {
                    [] => false,
                    [only] => {
                        self.solid(c, res, only.color, alpha, fill);
                        true
                    }
                    _ => {
                        let (pattern, mask) = self.gradient(res, gradient, matrix, &stops, w, h);
                        if alpha < 1.0 || mask.is_some() {
                            let gs = self.alpha_state(res, alpha, mask);
                            c.set_parameters(Name(gs.as_bytes()));
                        }
                        if fill {
                            c.set_fill_color_space(ColorSpaceOperand::Pattern);
                            c.set_fill_pattern([], Name(pattern.as_bytes()));
                        } else {
                            c.set_stroke_color_space(ColorSpaceOperand::Pattern);
                            c.set_stroke_pattern([], Name(pattern.as_bytes()));
                        }
                        true
                    }
                }
            }
        }
    }

    fn solid(&mut self, c: &mut Content, res: &mut Resources, color: Rgba, alpha: f64, fill: bool) {
        let a = color.a as f64 / 255.0 * alpha;
        if a < 1.0 {
            let gs = self.alpha_state(res, a, None);
            c.set_parameters(Name(gs.as_bytes()));
        }
        let [r, g, b] = rgb(color);
        if fill {
            c.set_fill_rgb(r, g, b);
        } else {
            c.set_stroke_rgb(r, g, b);
        }
    }

    /// An ExtGState with constant alpha and, optionally, a luminosity soft mask.
    fn alpha_state(&mut self, res: &mut Resources, alpha: f64, mask: Option<Ref>) -> String {
        let key = format!("{:.4}/{}", alpha, mask.map_or(0, |m| m.get()));
        if let Some(name) = res.gs_keys.get(&key) {
            return name.clone();
        }
        let id = self.alloc();
        let mut state = self.pdf.ext_graphics(id);
        state.non_stroking_alpha(f(alpha)).stroking_alpha(f(alpha));
        if let Some(group) = mask {
            let mut sm = state.soft_mask();
            sm.subtype(MaskType::Luminosity).group(group);
        }
        state.finish();
        let name = format!("G{}", res.gs.len() + 1);
        res.gs.push((name.clone(), id));
        res.gs_keys.insert(key, name.clone());
        name
    }

    /// Returns the pattern name and the soft mask group that carries the stop alpha, if any.
    fn gradient(&mut self, res: &mut Resources, g: &Gradient, matrix: &Matrix, stops: &[Stop], w: f64, h: f64) -> (String, Option<Ref>) {
        let key = format!("{:?}|{:?}|{h}", g, matrix);
        let needs_mask = stops.iter().any(|s| s.color.a < 255);
        let mask_key = format!("{key}|mask");
        let cached = res.pattern_keys.get(&key).cloned();
        let name = match cached {
            Some(name) => name,
            None => {
                let colors: Vec<Vec<f32>> = stops.iter().map(|s| rgb(s.color).to_vec()).collect();
                let function = self.stitch(stops, &colors);
                let to_page = Matrix::new(1.0, 0.0, 0.0, -1.0, 0.0, h).mul(matrix);
                let id = self.shading_pattern(g, function, &affine(&to_page), false);
                let name = format!("P{}", res.patterns.len() + 1);
                res.patterns.push((name.clone(), id));
                res.pattern_keys.insert(key.clone(), name.clone());
                name
            }
        };
        if !needs_mask {
            return (name, None);
        }
        let mask = match res.masks.get(&mask_key) {
            Some(mask) => *mask,
            None => {
                let alphas: Vec<Vec<f32>> = stops.iter().map(|s| vec![s.color.a as f32 / 255.0]).collect();
                let function = self.stitch(stops, &alphas);
                let pattern = self.shading_pattern(g, function, &affine(matrix), true);
                let group = self.alpha_group(pattern, w, h);
                res.masks.insert(mask_key, group);
                group
            }
        };
        (name, Some(mask))
    }

    fn alpha_group(&mut self, pattern: Ref, w: f64, h: f64) -> Ref {
        let mut c = Content::new();
        c.set_fill_color_space(ColorSpaceOperand::Pattern);
        c.set_fill_pattern([], Name(b"Pa"));
        c.rect(0.0, 0.0, f(w), f(h));
        c.fill_nonzero();
        let data = c.finish();
        let id = self.alloc();
        let mut form = self.pdf.form_xobject(id, data.as_slice());
        form.bbox(Rect::new(0.0, 0.0, f(w), f(h)));
        form.group().transparency().color_space().device_gray();
        form.resources().patterns().pair(Name(b"Pa"), pattern);
        form.finish();
        id
    }

    fn shading_pattern(&mut self, g: &Gradient, function: Ref, matrix: &[f32; 6], gray: bool) -> Ref {
        let id = self.alloc();
        let mut pattern = self.pdf.shading_pattern(id);
        pattern.matrix(*matrix);
        let mut shading = pattern.function_shading();
        match *g.kind() {
            GradientKind::Linear { x0, y0, x1, y1 } => {
                shading.shading_type(FunctionShadingType::Axial);
                shading.coords([f(x0), f(y0), f(x1), f(y1)]);
            }
            GradientKind::Radial { x0, y0, r0, x1, y1, r1 } => {
                shading.shading_type(FunctionShadingType::Radial);
                shading.coords([f(x0), f(y0), f(r0), f(x1), f(y1), f(r1)]);
            }
            GradientKind::Conic { .. } => {}
        }
        if gray {
            shading.color_space().device_gray();
        } else {
            shading.color_space().device_rgb();
        }
        shading.function(function).extend([true, true]);
        shading.finish();
        pattern.finish();
        id
    }

    /// Piecewise linear colour ramp over the stops, one exponential function per segment.
    fn stitch(&mut self, stops: &[Stop], values: &[Vec<f32>]) -> Ref {
        let mut segments = Vec::new();
        for pair in 0..stops.len() - 1 {
            let id = self.alloc();
            let mut func = self.pdf.exponential_function(id);
            func.domain([0.0, 1.0]);
            func.c0(values[pair].iter().copied());
            func.c1(values[pair + 1].iter().copied());
            func.n(1.0);
            func.finish();
            segments.push(id);
        }
        if segments.len() == 1 {
            return segments[0];
        }
        let id = self.alloc();
        let mut func = self.pdf.stitching_function(id);
        func.domain([0.0, 1.0]);
        func.functions(segments.iter().copied());
        func.bounds(stops[1..stops.len() - 1].iter().map(|s| f(s.offset)));
        func.encode((0..segments.len()).flat_map(|_| [0.0, 1.0]));
        func.finish();
        id
    }

    fn image(&mut self, res: &mut Resources, bitmap: &Arc<Bitmap>, smooth: bool) -> String {
        let (w, h, hash) = image_key(bitmap);
        let key = (w, h, hash, smooth);
        let id = match self.images.get(&key) {
            Some(id) => *id,
            None => {
                let id = self.write_image(bitmap, smooth);
                self.images.insert(key, id);
                id
            }
        };
        if let Some((name, _)) = res.images.iter().find(|(_, r)| *r == id) {
            return name.clone();
        }
        let name = format!("Im{}", res.images.len() + 1);
        res.images.push((name.clone(), id));
        name
    }

    fn write_image(&mut self, bitmap: &Bitmap, smooth: bool) -> Ref {
        let rgba = straight_rgba(bitmap);
        let (w, h) = (bitmap.width() as i32, bitmap.height() as i32);
        let colors: Vec<u8> = rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let alphas: Vec<u8> = rgba.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        let mask = alphas.iter().any(|a| *a != 255).then(|| {
            let id = self.alloc();
            let data = deflate(&alphas);
            let mut image = self.pdf.image_xobject(id, &data);
            image.filter(Filter::FlateDecode);
            image.width(w).height(h).bits_per_component(8);
            image.color_space().device_gray();
            image.finish();
            id
        });
        let id = self.alloc();
        let data = deflate(&colors);
        let mut image = self.pdf.image_xobject(id, &data);
        image.filter(Filter::FlateDecode);
        image.width(w).height(h).bits_per_component(8).interpolate(smooth);
        image.color_space().device_rgb();
        if let Some(mask) = mask {
            image.s_mask(mask);
        }
        image.finish();
        id
    }
}

fn stroke_state(c: &mut Content, p: &StrokeParams) {
    c.set_line_width(f(p.width));
    c.set_line_cap(match p.cap {
        LineCap::Butt => LineCapStyle::ButtCap,
        LineCap::Round => LineCapStyle::RoundCap,
        LineCap::Square => LineCapStyle::ProjectingSquareCap,
    });
    c.set_line_join(match p.join {
        LineJoin::Miter | LineJoin::MiterClip => LineJoinStyle::MiterJoin,
        LineJoin::Round => LineJoinStyle::RoundJoin,
        LineJoin::Bevel => LineJoinStyle::BevelJoin,
    });
    c.set_miter_limit(f(p.miter_limit));
    if let Some(dash) = dash_array(p) {
        c.set_dash_pattern(dash.iter().map(|v| f(*v)), f(p.dash_offset));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(19_723), (2024, 1, 1));
        assert_eq!(civil(-1), (1969, 12, 31));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
