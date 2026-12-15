use std::sync::Arc;

use tiny_skia::{FillRule, LineCap, LineJoin};

use crate::color::Rgba;
use crate::error::{Error, Result};
use crate::image_data::Bitmap;
use crate::matrix::Matrix;
use crate::path::{Path, Seg};
use crate::style::Gradient;

mod to_pdf;
mod to_svg;

pub use to_pdf::PdfInfo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorKind {
    Svg,
    Pdf,
}

impl VectorKind {
    pub fn name(self) -> &'static str {
        match self {
            VectorKind::Svg => "svg",
            VectorKind::Pdf => "pdf",
        }
    }
}

/// One link of a clip chain. Each link intersects its path with everything before it.
#[derive(Debug)]
pub struct ClipNode {
    pub path: Path,
    pub rule: FillRule,
    pub parent: Option<Arc<ClipNode>>,
}

#[derive(Clone, Debug)]
pub enum Paint {
    Solid(Rgba),
    /// The matrix maps gradient space to device space.
    Gradient { gradient: Gradient, matrix: Matrix },
}

#[derive(Clone, Debug)]
pub struct StrokeParams {
    pub width: f64,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
    pub dash_offset: f64,
}

pub type Clip = Option<Arc<ClipNode>>;

#[derive(Debug)]
pub enum Op {
    /// The path is in device space.
    Fill { path: Path, rule: FillRule, paint: Paint, alpha: f64, clip: Clip },
    /// The path is in user space; `matrix` maps it to device space.
    Stroke { path: Path, matrix: Matrix, params: StrokeParams, paint: Paint, alpha: f64, clip: Clip },
    /// `matrix` maps image pixels to device space.
    Image { bitmap: Arc<Bitmap>, matrix: Matrix, smooth: bool, alpha: f64, clip: Clip },
}

#[derive(Clone, Debug, Default)]
pub struct Page {
    pub width: u32,
    pub height: u32,
    pub ops: Vec<Arc<Op>>,
}

/// Drawing commands of a vector canvas, kept until the document is written.
#[derive(Clone, Debug)]
pub struct Recorder {
    kind: VectorKind,
    pages: Vec<Page>,
}

impl Recorder {
    pub fn new(kind: VectorKind, width: u32, height: u32) -> Recorder {
        Recorder { kind, pages: vec![Page { width, height, ops: Vec::new() }] }
    }

    pub fn kind(&self) -> VectorKind {
        self.kind
    }

    pub fn push(&mut self, op: Op) {
        if let Some(page) = self.pages.last_mut() {
            page.ops.push(Arc::new(op));
        }
    }

    pub fn clear_page(&mut self) {
        if let Some(page) = self.pages.last_mut() {
            page.ops.clear();
        }
    }

    pub fn reset(&mut self, width: u32, height: u32) {
        self.pages = vec![Page { width, height, ops: Vec::new() }];
    }

    pub fn add_page(&mut self, width: u32, height: u32) -> Result<()> {
        if self.kind != VectorKind::Pdf {
            return Err(Error::NotImplemented("only pdf canvases have pages".into()));
        }
        self.pages.push(Page { width, height, ops: Vec::new() });
        Ok(())
    }

    pub fn page_size(&self) -> (u32, u32) {
        self.pages.last().map_or((0, 0), |p| (p.width, p.height))
    }

    pub fn document(&self) -> Document {
        Document { kind: self.kind, pages: self.pages.clone() }
    }
}

/// An immutable copy of a recording that can be written out on any thread.
#[derive(Clone, Debug)]
pub struct Document {
    kind: VectorKind,
    pages: Vec<Page>,
}

impl Document {
    pub fn kind(&self) -> VectorKind {
        self.kind
    }

    pub fn to_svg(&self) -> Result<Vec<u8>> {
        let page = self.pages.first().ok_or(Error::EmptyCanvas)?;
        Ok(to_svg::write(page).into_bytes())
    }

    pub fn to_pdf(&self, info: &PdfInfo) -> Result<Vec<u8>> {
        if self.pages.iter().any(|p| p.width == 0 || p.height == 0) {
            return Err(Error::EmptyCanvas);
        }
        Ok(to_pdf::write(&self.pages, info))
    }
}

/// Clip links from the outermost to the innermost.
pub(crate) fn clip_chain(clip: &Clip) -> Vec<&Arc<ClipNode>> {
    let mut chain = Vec::new();
    let mut node = clip.as_ref();
    while let Some(n) = node {
        chain.push(n);
        node = n.parent.as_ref();
    }
    chain.reverse();
    chain
}

/// Shortest decimal form with at most three fraction digits.
pub(crate) fn num(v: f64) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let mut s = format!("{v:.3}");
    if s.contains('.') {
        s.truncate(s.trim_end_matches('0').trim_end_matches('.').len());
    }
    if s == "-0" { "0".to_string() } else { s }
}

pub(crate) fn dash_array(params: &StrokeParams) -> Option<&[f64]> {
    let valid = params.dash.len() >= 2 && params.dash.len().is_multiple_of(2) && params.dash.iter().sum::<f64>() > 0.0;
    valid.then_some(params.dash.as_slice())
}

/// Segments with quadratic curves raised to cubic ones, for formats that only have cubics.
pub(crate) fn cubic_segments(path: &Path) -> Vec<Seg> {
    let mut out = Vec::with_capacity(path.segments().len());
    let mut current = crate::path::Point::new(0.0, 0.0);
    let mut start = current;
    for seg in path.segments() {
        match *seg {
            Seg::Move(p) => {
                current = p;
                start = p;
                out.push(*seg);
            }
            Seg::Line(p) => {
                current = p;
                out.push(*seg);
            }
            Seg::Quad(c, p) => {
                let c1 = crate::path::Point::new(current.x + 2.0 / 3.0 * (c.x - current.x), current.y + 2.0 / 3.0 * (c.y - current.y));
                let c2 = crate::path::Point::new(p.x + 2.0 / 3.0 * (c.x - p.x), p.y + 2.0 / 3.0 * (c.y - p.y));
                current = p;
                out.push(Seg::Cubic(c1, c2, p));
            }
            Seg::Cubic(_, _, p) => {
                current = p;
                out.push(*seg);
            }
            Seg::Close => {
                current = start;
                out.push(*seg);
            }
        }
    }
    out
}

pub(crate) fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Unpremultiplied RGBA bytes of a bitmap.
pub(crate) fn straight_rgba(bitmap: &Bitmap) -> Vec<u8> {
    let mut data = bitmap.pixmap().data().to_vec();
    for px in data.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    data
}

/// Cheap content key used to embed an image once however many times it is drawn.
pub(crate) fn image_key(bitmap: &Bitmap) -> (u32, u32, u64) {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bitmap.pixmap().data() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (bitmap.width(), bitmap.height(), hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(1.5), "1.5");
        assert_eq!(num(-0.0001), "0");
        assert_eq!(num(0.12345), "0.123");
        assert_eq!(num(f64::NAN), "0");
        assert_eq!(num(100.0), "100");
    }

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }
}
