use std::sync::Arc;

use tiny_skia::FillRule;

use super::{Canvas, State, check_size, finite};
use crate::error::{Error, Result};
use crate::image_data::Bitmap;
use crate::matrix::Matrix;
use crate::path::Path;
use crate::style::{GradientKind, Style};
use crate::vector::{ClipNode, Document, Op, Paint, Recorder, StrokeParams, VectorKind};

impl Canvas {
    /// A canvas that records drawing commands instead of rendering pixels.
    pub fn new_vector(width: u32, height: u32, kind: VectorKind) -> Result<Canvas> {
        check_size(width, height)?;
        Ok(Canvas {
            width,
            height,
            pixmap: None,
            recorder: Some(Recorder::new(kind, width, height)),
            state: State::default(),
            stack: Vec::new(),
            path: Path::new(),
        })
    }

    pub fn vector_kind(&self) -> Option<VectorKind> {
        self.recorder.as_ref().map(|r| r.kind())
    }

    /// Fails on svg and pdf canvases, naming the feature that needs pixels.
    pub fn require_raster(&self, what: &str) -> Result<()> {
        match self.vector_kind() {
            Some(kind) => Err(Error::NotImplemented(format!("{what} on a {} canvas", kind.name()))),
            None => Ok(()),
        }
    }

    /// Rejects styles a vector canvas cannot write out.
    pub fn check_style(&self, style: &Style) -> Result<()> {
        if self.recorder.is_none() {
            return Ok(());
        }
        match style {
            Style::Pattern(_) => self.require_raster("pattern fill and stroke styles"),
            Style::Gradient(g) => {
                let conic = matches!(g.lock().unwrap_or_else(|e| e.into_inner()).kind(), GradientKind::Conic { .. });
                if conic { self.require_raster("conic gradients") } else { Ok(()) }
            }
            Style::Color(_) => Ok(()),
        }
    }

    pub fn check_shadow_blur(&self, v: f64) -> Result<()> {
        if v.is_finite() && v > 0.0 { self.require_raster("shadows") } else { Ok(()) }
    }

    pub fn check_shadow_offset(&self, v: f64) -> Result<()> {
        if v.is_finite() && v != 0.0 { self.require_raster("shadows") } else { Ok(()) }
    }

    pub fn check_composite(&self, name: &str) -> Result<()> {
        match crate::composite::CompositeOp::parse(name) {
            Some(op) if op.name() != "source-over" => self.require_raster("globalCompositeOperation values other than source-over"),
            _ => Ok(()),
        }
    }

    pub fn check_filter(&self, text: &str) -> Result<()> {
        match crate::filter::parse(text) {
            Some(ops) if !ops.is_empty() => self.require_raster("filters"),
            _ => Ok(()),
        }
    }

    /// Frozen copy of everything drawn so far, ready to be written on another thread.
    pub fn document(&self) -> Result<Document> {
        self.recorder
            .as_ref()
            .map(|r| r.document())
            .ok_or_else(|| Error::UnsupportedFormat("only svg and pdf canvases produce documents".into()))
    }

    /// Starts a new PDF page. The size defaults to the canvas size.
    pub fn add_page(&mut self, width: Option<u32>, height: Option<u32>) -> Result<()> {
        let (w, h) = (width.unwrap_or(self.width), height.unwrap_or(self.height));
        check_size(w, h)?;
        match self.recorder.as_mut() {
            Some(rec) => rec.add_page(w, h),
            None => Err(Error::NotImplemented("pages exist only on pdf canvases".into())),
        }
    }

    /// Like clear_rect. A vector canvas cannot erase part of what it recorded, so there it
    /// only works when the rectangle covers the whole page and no clip is active.
    pub fn try_clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        let Some(rec) = self.recorder.as_ref() else {
            self.clear_rect(x, y, w, h);
            return Ok(());
        };
        if !finite(&[x, y, w, h]) || w == 0.0 || h == 0.0 {
            return Ok(());
        }
        let m = self.state.ctm;
        let axis_aligned = (m.b == 0.0 && m.c == 0.0) || (m.a == 0.0 && m.d == 0.0);
        let corners = [m.apply(x, y), m.apply(x + w, y + h)];
        let (x0, x1) = (corners[0].0.min(corners[1].0), corners[0].0.max(corners[1].0));
        let (y0, y1) = (corners[0].1.min(corners[1].1), corners[0].1.max(corners[1].1));
        let (pw, ph) = rec.page_size();
        if axis_aligned && self.state.vclip.is_none() && x0 <= 0.0 && y0 <= 0.0 && x1 >= pw as f64 && y1 >= ph as f64 {
            if let Some(rec) = self.recorder.as_mut() {
                rec.clear_page();
            }
            return Ok(());
        }
        Err(Error::NotImplemented(
            "clearRect on a vector canvas only works for the whole page without a clip, because recorded shapes cannot be erased".into(),
        ))
    }

    fn vector_paint(&self, style: &Style, matrix: Matrix) -> Option<Paint> {
        match style {
            Style::Color(c) => (c.a != 0).then_some(Paint::Solid(*c)),
            Style::Gradient(g) => {
                let gradient = g.lock().unwrap_or_else(|e| e.into_inner()).clone();
                (gradient.paints() && !matches!(gradient.kind(), GradientKind::Conic { .. }))
                    .then_some(Paint::Gradient { gradient, matrix })
            }
            Style::Pattern(_) => None,
        }
    }

    pub(super) fn record_fill(&mut self, path: &Path, rule: FillRule) {
        if path.is_empty() {
            return;
        }
        let Some(paint) = self.vector_paint(&self.state.fill, self.state.ctm) else { return };
        let op = Op::Fill { path: path.clone(), rule, paint, alpha: self.state.alpha, clip: self.state.vclip.clone() };
        if let Some(rec) = self.recorder.as_mut() {
            rec.push(op);
        }
    }

    /// `path` is in user space.
    pub(super) fn record_stroke(&mut self, path: &Path) {
        if path.is_empty() {
            return;
        }
        let s = &self.state;
        let Some(paint) = self.vector_paint(&s.stroke, s.ctm) else { return };
        let params = StrokeParams {
            width: s.line_width,
            cap: s.line_cap,
            join: s.line_join,
            miter_limit: s.miter_limit,
            dash: s.dash.clone(),
            dash_offset: s.dash_offset,
        };
        let op = Op::Stroke { path: path.clone(), matrix: s.ctm, params, paint, alpha: s.alpha, clip: s.vclip.clone() };
        if let Some(rec) = self.recorder.as_mut() {
            rec.push(op);
        }
    }

    /// `origin` is the pixel of `bitmap` that sits at the source position `map` describes:
    /// [sx, sy, kx, ky, dx, dy] maps source pixels to user space as `d + (p - s) * k`.
    pub(super) fn record_image(&mut self, bitmap: Arc<Bitmap>, origin: [u32; 2], map: [f64; 6], rect: (f64, f64, f64, f64)) {
        let [sx, sy, kx, ky, dx, dy] = map;
        let ctm = self.state.ctm;
        let user = Matrix::new(kx, 0.0, 0.0, ky, dx + (origin[0] as f64 - sx) * kx, dy + (origin[1] as f64 - sy) * ky);
        let mut shape = Path::new();
        shape.rect(&ctm, rect.0, rect.1, rect.2 - rect.0, rect.3 - rect.1);
        let clip = Some(Arc::new(ClipNode { path: shape, rule: FillRule::Winding, parent: self.state.vclip.clone() }));
        let op = Op::Image {
            bitmap,
            matrix: ctm.mul(&user),
            smooth: self.state.smoothing,
            alpha: self.state.alpha,
            clip,
        };
        if let Some(rec) = self.recorder.as_mut() {
            rec.push(op);
        }
    }
}
