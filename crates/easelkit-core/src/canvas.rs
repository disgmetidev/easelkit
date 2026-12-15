use std::sync::Arc;

use tiny_skia::{BlendMode, FillRule, FilterQuality, Mask, Paint, Pixmap, Shader, Stroke, StrokeDash, Transform};

use crate::color::Rgba;
use crate::composite::CompositeOp;
use crate::encode::Snapshot;
use crate::error::{Error, Result};
use crate::filter::{self, FilterOp};
use crate::fontspec::FontSpec;
use crate::matrix::Matrix;
use crate::path::Path;
use crate::style::Style;
use crate::vector::{ClipNode, Recorder};

pub use tiny_skia::{LineCap, LineJoin};

mod effects;
mod glyph_cache;
mod image_draw;
mod path_ops;
mod pixels;
mod text_draw;
mod vector_draw;

pub use text_draw::TextMetrics;

macro_rules! keyword_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub fn parse(s: &str) -> Option<Self> {
                match s { $($text => Some($name::$variant),)+ _ => None }
            }

            pub fn name(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }
        }
    };
}

keyword_enum!(TextAlign { Start => "start", End => "end", Left => "left", Right => "right", Center => "center" });
keyword_enum!(TextBaseline {
    Top => "top",
    Hanging => "hanging",
    Middle => "middle",
    Alphabetic => "alphabetic",
    Ideographic => "ideographic",
    Bottom => "bottom",
});
keyword_enum!(Direction { Ltr => "ltr", Rtl => "rtl", Inherit => "inherit" });
keyword_enum!(SmoothingQuality { Low => "low", Medium => "medium", High => "high" });

pub const MAX_SIDE: u32 = 32767;
pub const MAX_AREA: u64 = 16384 * 16384;

#[derive(Clone)]
struct State {
    ctm: Matrix,
    fill: Style,
    stroke: Style,
    line_width: f64,
    line_cap: LineCap,
    line_join: LineJoin,
    miter_limit: f64,
    dash: Vec<f64>,
    dash_offset: f64,
    alpha: f64,
    op: CompositeOp,
    clip: Option<Arc<Mask>>,
    vclip: Option<Arc<ClipNode>>,
    font: FontSpec,
    text_align: TextAlign,
    text_baseline: TextBaseline,
    direction: Direction,
    letter_spacing: f64,
    word_spacing: f64,
    smoothing: bool,
    smoothing_quality: SmoothingQuality,
    shadow_color: Rgba,
    shadow_blur: f64,
    shadow_x: f64,
    shadow_y: f64,
    filter_text: String,
    filter: Vec<FilterOp>,
}

impl Default for State {
    fn default() -> Self {
        State {
            ctm: Matrix::IDENTITY,
            fill: Style::Color(Rgba::BLACK),
            stroke: Style::Color(Rgba::BLACK),
            line_width: 1.0,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            miter_limit: 10.0,
            dash: Vec::new(),
            dash_offset: 0.0,
            alpha: 1.0,
            op: CompositeOp::SourceOver,
            clip: None,
            vclip: None,
            font: FontSpec::default(),
            text_align: TextAlign::Start,
            text_baseline: TextBaseline::Alphabetic,
            direction: Direction::Inherit,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            smoothing: true,
            smoothing_quality: SmoothingQuality::Low,
            shadow_color: Rgba::TRANSPARENT,
            shadow_blur: 0.0,
            shadow_x: 0.0,
            shadow_y: 0.0,
            filter_text: "none".to_string(),
            filter: Vec::new(),
        }
    }
}

/// A raster surface together with the drawing state of its 2D context.
pub struct Canvas {
    width: u32,
    height: u32,
    pixmap: Option<Pixmap>,
    recorder: Option<Recorder>,
    state: State,
    stack: Vec<State>,
    path: Path,
}

fn check_size(width: u32, height: u32) -> Result<()> {
    if width > MAX_SIDE || height > MAX_SIDE || width as u64 * height as u64 > MAX_AREA {
        return Err(Error::InvalidSize { width, height, max_side: MAX_SIDE, max_area: MAX_AREA });
    }
    Ok(())
}

fn alloc(width: u32, height: u32) -> Result<Option<Pixmap>> {
    check_size(width, height)?;
    if width == 0 || height == 0 {
        return Ok(None);
    }
    Pixmap::new(width, height).map(Some).ok_or(Error::InvalidSize {
        width,
        height,
        max_side: MAX_SIDE,
        max_area: MAX_AREA,
    })
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Result<Canvas> {
        Ok(Canvas {
            width,
            height,
            pixmap: alloc(width, height)?,
            recorder: None,
            state: State::default(),
            stack: Vec::new(),
            path: Path::new(),
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Changes the size. Pixels and all context state are reset, like assigning canvas.width.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        let pixmap = if self.recorder.is_some() { check_size(width, height).map(|_| None)? } else { alloc(width, height)? };
        if let Some(rec) = self.recorder.as_mut() {
            rec.reset(width, height);
        }
        self.width = width;
        self.height = height;
        self.pixmap = pixmap;
        self.state = State::default();
        self.stack.clear();
        self.path.clear();
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            width: self.width,
            height: self.height,
            data: self.pixmap.as_ref().map(|p| p.data().to_vec()).unwrap_or_default(),
        }
    }

    pub fn save(&mut self) {
        self.stack.push(self.state.clone());
    }

    pub fn restore(&mut self) {
        if let Some(state) = self.stack.pop() {
            self.state = state;
        }
    }

    pub fn reset(&mut self) {
        if let Some(rec) = self.recorder.as_mut() {
            rec.reset(self.width, self.height);
        }
        if let Some(p) = self.pixmap.as_mut() {
            p.fill(tiny_skia::Color::TRANSPARENT);
        }
        self.state = State::default();
        self.stack.clear();
        self.path.clear();
    }

    pub fn translate(&mut self, x: f64, y: f64) {
        if finite(&[x, y]) {
            self.state.ctm = self.state.ctm.mul(&Matrix::translation(x, y));
        }
    }

    pub fn scale(&mut self, x: f64, y: f64) {
        if finite(&[x, y]) {
            self.state.ctm = self.state.ctm.mul(&Matrix::scaling(x, y));
        }
    }

    pub fn rotate(&mut self, angle: f64) {
        if angle.is_finite() {
            self.state.ctm = self.state.ctm.mul(&Matrix::rotation(angle));
        }
    }

    pub fn transform(&mut self, m: Matrix) {
        if m.is_finite() {
            self.state.ctm = self.state.ctm.mul(&m);
        }
    }

    pub fn set_transform(&mut self, m: Matrix) {
        if m.is_finite() {
            self.state.ctm = m;
        }
    }

    pub fn reset_transform(&mut self) {
        self.state.ctm = Matrix::IDENTITY;
    }

    pub fn get_transform(&self) -> Matrix {
        self.state.ctm
    }

    pub fn fill_style(&self) -> &Style {
        &self.state.fill
    }

    pub fn set_fill_style(&mut self, style: Style) {
        self.state.fill = style;
    }

    pub fn stroke_style(&self) -> &Style {
        &self.state.stroke
    }

    pub fn set_stroke_style(&mut self, style: Style) {
        self.state.stroke = style;
    }

    pub fn line_width(&self) -> f64 {
        self.state.line_width
    }

    pub fn set_line_width(&mut self, v: f64) {
        if v.is_finite() && v > 0.0 {
            self.state.line_width = v;
        }
    }

    pub fn line_cap(&self) -> &'static str {
        match self.state.line_cap {
            LineCap::Butt => "butt",
            LineCap::Round => "round",
            LineCap::Square => "square",
        }
    }

    pub fn set_line_cap(&mut self, v: &str) -> bool {
        self.state.line_cap = match v {
            "butt" => LineCap::Butt,
            "round" => LineCap::Round,
            "square" => LineCap::Square,
            _ => return false,
        };
        true
    }

    pub fn line_join(&self) -> &'static str {
        match self.state.line_join {
            LineJoin::Miter | LineJoin::MiterClip => "miter",
            LineJoin::Round => "round",
            LineJoin::Bevel => "bevel",
        }
    }

    pub fn set_line_join(&mut self, v: &str) -> bool {
        self.state.line_join = match v {
            "miter" => LineJoin::Miter,
            "round" => LineJoin::Round,
            "bevel" => LineJoin::Bevel,
            _ => return false,
        };
        true
    }

    pub fn miter_limit(&self) -> f64 {
        self.state.miter_limit
    }

    pub fn set_miter_limit(&mut self, v: f64) {
        if v.is_finite() && v > 0.0 {
            self.state.miter_limit = v;
        }
    }

    pub fn line_dash(&self) -> &[f64] {
        &self.state.dash
    }

    /// An odd-length list is repeated so the pattern alternates dash and gap.
    /// Negative or non-finite values make the call a no-op.
    pub fn set_line_dash(&mut self, segments: &[f64]) {
        if segments.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return;
        }
        let mut dash = segments.to_vec();
        if dash.len() % 2 == 1 {
            dash.extend_from_slice(segments);
        }
        self.state.dash = dash;
    }

    pub fn line_dash_offset(&self) -> f64 {
        self.state.dash_offset
    }

    pub fn set_line_dash_offset(&mut self, v: f64) {
        if v.is_finite() {
            self.state.dash_offset = v;
        }
    }

    pub fn global_alpha(&self) -> f64 {
        self.state.alpha
    }

    pub fn set_global_alpha(&mut self, v: f64) {
        if (0.0..=1.0).contains(&v) {
            self.state.alpha = v;
        }
    }

    pub fn global_composite_operation(&self) -> &'static str {
        self.state.op.name()
    }

    pub fn set_global_composite_operation(&mut self, name: &str) -> bool {
        match CompositeOp::parse(name) {
            Some(op) => {
                self.state.op = op;
                true
            }
            None => false,
        }
    }

    pub fn image_smoothing_enabled(&self) -> bool {
        self.state.smoothing
    }

    pub fn set_image_smoothing_enabled(&mut self, v: bool) {
        self.state.smoothing = v;
    }

    pub fn image_smoothing_quality(&self) -> &'static str {
        self.state.smoothing_quality.name()
    }

    pub fn set_image_smoothing_quality(&mut self, v: &str) -> bool {
        match SmoothingQuality::parse(v) {
            Some(q) => {
                self.state.smoothing_quality = q;
                true
            }
            None => false,
        }
    }

    pub fn shadow_color(&self) -> String {
        self.state.shadow_color.to_css()
    }

    pub fn set_shadow_color(&mut self, css: &str) -> bool {
        match Rgba::parse(css) {
            Ok(c) => {
                self.state.shadow_color = c;
                true
            }
            Err(_) => false,
        }
    }

    pub fn shadow_blur(&self) -> f64 {
        self.state.shadow_blur
    }

    pub fn set_shadow_blur(&mut self, v: f64) {
        if v.is_finite() && v >= 0.0 {
            self.state.shadow_blur = v;
        }
    }

    pub fn shadow_offset_x(&self) -> f64 {
        self.state.shadow_x
    }

    pub fn set_shadow_offset_x(&mut self, v: f64) {
        if v.is_finite() {
            self.state.shadow_x = v;
        }
    }

    pub fn shadow_offset_y(&self) -> f64 {
        self.state.shadow_y
    }

    pub fn set_shadow_offset_y(&mut self, v: f64) {
        if v.is_finite() {
            self.state.shadow_y = v;
        }
    }

    pub fn filter(&self) -> &str {
        &self.state.filter_text
    }

    /// Returns false, leaving the filter unchanged, when the text is not a supported filter list.
    pub fn set_filter(&mut self, text: &str) -> bool {
        match filter::parse(text) {
            Some(ops) => {
                self.state.filter_text = if ops.is_empty() { "none".to_string() } else { text.trim().to_string() };
                self.state.filter = ops;
                true
            }
            None => false,
        }
    }

    pub fn to_bitmap(&self) -> Result<crate::Bitmap> {
        self.require_raster("using an svg or pdf canvas as an image source")?;
        match &self.pixmap {
            Some(p) => Ok(crate::Bitmap::from_pixmap(p.clone())),
            None => Err(Error::InvalidArgument("the source canvas has zero width or height".into())),
        }
    }

    pub fn begin_path(&mut self) {
        self.path.clear();
    }

    pub fn close_path(&mut self) {
        self.path.close();
    }

    pub fn move_to(&mut self, x: f64, y: f64) {
        self.path.move_to(&self.state.ctm, x, y);
    }

    pub fn line_to(&mut self, x: f64, y: f64) {
        self.path.line_to(&self.state.ctm, x, y);
    }

    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        self.path.quad_to(&self.state.ctm, cx, cy, x, y);
    }

    pub fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        self.path.cubic_to(&self.state.ctm, c1x, c1y, c2x, c2y, x, y);
    }

    pub fn arc(&mut self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.path.arc(&self.state.ctm, x, y, r, start, end, ccw)
    }

    pub fn arc_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Result<()> {
        self.path.arc_to(&self.state.ctm, x1, y1, x2, y2, r)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.path.ellipse(&self.state.ctm, x, y, rx, ry, rot, start, end, ccw)
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.path.rect(&self.state.ctm, x, y, w, h);
    }

    pub fn round_rect(&mut self, x: f64, y: f64, w: f64, h: f64, radii: [f64; 4]) -> Result<()> {
        self.path.round_rect(&self.state.ctm, x, y, w, h, radii)
    }

    pub fn fill(&mut self, rule: FillRule) {
        let path = std::mem::take(&mut self.path);
        self.fill_device_path(&path, rule);
        self.path = path;
    }

    pub fn stroke(&mut self) {
        let path = std::mem::take(&mut self.path);
        self.stroke_device_path(&path);
        self.path = path;
    }

    pub fn clip(&mut self, rule: FillRule) {
        let path = std::mem::take(&mut self.path);
        self.clip_device_path(&path, rule);
        self.path = path;
    }

    fn clip_device_path(&mut self, path: &Path, rule: FillRule) {
        if self.recorder.is_some() {
            self.state.vclip = Some(Arc::new(ClipNode { path: path.clone(), rule, parent: self.state.vclip.take() }));
            return;
        }
        let (w, h) = (self.width, self.height);
        let skia = path.to_skia();
        let mut mask = match self.state.clip.take() {
            Some(m) => m,
            None => {
                let Some(mut m) = Mask::new(w, h) else { return };
                m.data_mut().fill(255);
                Arc::new(m)
            }
        };
        match skia {
            Some(p) => Arc::make_mut(&mut mask).intersect_path(&p, rule, true, Transform::identity()),
            None => Arc::make_mut(&mut mask).clear(),
        }
        self.state.clip = Some(mask);
    }

    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        if !finite(&[x, y, w, h]) || w == 0.0 || h == 0.0 {
            return;
        }
        let mut p = Path::new();
        p.rect(&self.state.ctm, x, y, w, h);
        self.fill_device_path(&p, FillRule::Winding);
    }

    pub fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        if !finite(&[x, y, w, h]) || (w == 0.0 && h == 0.0) {
            return;
        }
        let mut p = Path::new();
        p.rect(&self.state.ctm, x, y, w, h);
        self.stroke_device_path(&p);
    }

    pub fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        if !finite(&[x, y, w, h]) || w == 0.0 || h == 0.0 {
            return;
        }
        let mut p = Path::new();
        p.rect(&self.state.ctm, x, y, w, h);
        let Some(skia) = p.to_skia() else { return };
        let Some(pixmap) = self.pixmap.as_mut() else { return };
        let mut paint = Paint::default();
        paint.set_color(tiny_skia::Color::BLACK);
        paint.blend_mode = tiny_skia::BlendMode::Clear;
        paint.anti_alias = true;
        pixmap.fill_path(&skia, &paint, FillRule::Winding, Transform::identity(), self.state.clip.as_deref());
    }

    fn pattern_quality(&self) -> FilterQuality {
        match (self.state.smoothing, self.state.smoothing_quality) {
            (false, _) => FilterQuality::Nearest,
            (true, SmoothingQuality::High) => FilterQuality::Bicubic,
            (true, _) => FilterQuality::Bilinear,
        }
    }

    fn fill_device_path(&mut self, path: &Path, rule: FillRule) {
        if self.recorder.is_some() {
            self.record_fill(path, rule);
            return;
        }
        let Some(skia) = path.to_skia() else { return };
        let style = self.state.fill.clone();
        let ctm = self.state.ctm;
        let Some(shader) = style.shader(ctm.to_skia(), self.state.alpha as f32, self.pattern_quality()) else { return };
        let band = style.restriction(&ctm).and_then(|p| p.to_skia());
        self.paint(&skia, None, rule, shader, Transform::identity(), band.as_ref());
    }

    fn stroke_device_path(&mut self, path: &Path) {
        let ctm = self.state.ctm;
        let Some(inv) = ctm.invert() else { return };
        if self.recorder.is_some() {
            self.record_stroke(&path.transformed(&inv));
            return;
        }
        let Some(skia) = path.transformed(&inv).to_skia() else { return };
        let stroke = self.skia_stroke();
        let style = self.state.stroke.clone();
        let Some(shader) = style.shader(Transform::identity(), self.state.alpha as f32, self.pattern_quality()) else {
            return;
        };
        let band = style.restriction(&ctm).and_then(|p| p.to_skia());
        // The path is in user space here, so tiny-skia applies the CTM to both path and shader.
        self.paint(&skia, Some(&stroke), FillRule::Winding, shader, ctm.to_skia(), band.as_ref());
    }

    fn skia_stroke(&self) -> Stroke {
        let s = &self.state;
        let dash = if s.dash.is_empty() {
            None
        } else {
            StrokeDash::new(s.dash.iter().map(|v| *v as f32).collect(), s.dash_offset as f32)
        };
        Stroke {
            width: s.line_width as f32,
            miter_limit: s.miter_limit as f32,
            line_cap: s.line_cap,
            line_join: s.line_join,
            dash,
        }
    }

    fn paint(
        &mut self,
        path: &tiny_skia::Path,
        stroke: Option<&Stroke>,
        rule: FillRule,
        shader: Shader<'_>,
        path_ts: Transform,
        band: Option<&tiny_skia::Path>,
    ) {
        let bounds = effects::shape_bounds(path, stroke, path_ts);
        let mut clip = self.state.clip.clone();
        if let Some(band) = band {
            let mut mask = match clip.as_deref() {
                Some(m) => m.clone(),
                None => {
                    let Some(mut m) = Mask::new(self.width, self.height) else { return };
                    m.data_mut().fill(255);
                    m
                }
            };
            mask.intersect_path(band, FillRule::Winding, true, Transform::identity());
            clip = Some(Arc::new(mask));
        }
        let mut draw = |target: &mut Pixmap, ts: Transform, mask: Option<&Mask>, blend: BlendMode| {
            let paint = Paint { shader: shader.clone(), anti_alias: true, blend_mode: blend, ..Paint::default() };
            let ts = path_ts.post_concat(ts);
            match stroke {
                Some(s) => target.stroke_path(path, &paint, s, ts, mask),
                None => target.fill_path(path, &paint, rule, ts, mask),
            }
        };
        self.render(bounds, clip.as_deref(), &mut draw);
    }
}
