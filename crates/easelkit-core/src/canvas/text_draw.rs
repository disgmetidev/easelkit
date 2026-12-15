use tiny_skia::{FillRule, Pixmap, PixmapPaint};

use super::glyph_cache::{self, SUBPIXELS};
use super::{Canvas, Direction, TextAlign, TextBaseline};
use crate::style::Style;
use crate::error::Result;
use crate::font::{Shaped, TextStyle, library};
use crate::fontspec::FontSpec;
use crate::path::{Path, Seg};

/// Values in pixels, relative to the alignment point and baseline set on the context.
/// Positive vertical values point up, positive horizontal values point right,
/// except the bounding box left distance, which is positive towards the left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMetrics {
    pub width: f64,
    pub actual_left: f64,
    pub actual_right: f64,
    pub font_ascent: f64,
    pub font_descent: f64,
    pub actual_ascent: f64,
    pub actual_descent: f64,
    pub em_ascent: f64,
    pub em_descent: f64,
    pub hanging_baseline: f64,
    pub alphabetic_baseline: f64,
    pub ideographic_baseline: f64,
}

struct Placement {
    /// Distance from the alignment point to the left edge, i.e. how far the point sits inside the box.
    anchor: f64,
    /// How far below the requested y the alphabetic baseline lies.
    baseline_offset: f64,
}

impl Canvas {
    pub fn font(&self) -> String {
        self.state.font.to_css()
    }

    pub fn set_font(&mut self, css: &str) -> bool {
        match FontSpec::parse(css) {
            Some(spec) => {
                self.state.font = spec;
                true
            }
            None => false,
        }
    }

    pub fn text_align(&self) -> &'static str {
        self.state.text_align.name()
    }

    pub fn set_text_align(&mut self, v: &str) -> bool {
        TextAlign::parse(v).map(|a| self.state.text_align = a).is_some()
    }

    pub fn text_baseline(&self) -> &'static str {
        self.state.text_baseline.name()
    }

    pub fn set_text_baseline(&mut self, v: &str) -> bool {
        TextBaseline::parse(v).map(|b| self.state.text_baseline = b).is_some()
    }

    pub fn direction(&self) -> &'static str {
        self.state.direction.name()
    }

    pub fn set_direction(&mut self, v: &str) -> bool {
        Direction::parse(v).map(|d| self.state.direction = d).is_some()
    }

    pub fn letter_spacing(&self) -> f64 {
        self.state.letter_spacing
    }

    pub fn set_letter_spacing(&mut self, px: f64) {
        if px.is_finite() {
            self.state.letter_spacing = px;
        }
    }

    pub fn word_spacing(&self) -> f64 {
        self.state.word_spacing
    }

    pub fn set_word_spacing(&mut self, px: f64) {
        if px.is_finite() {
            self.state.word_spacing = px;
        }
    }

    fn shape(&self, text: &str) -> Result<Shaped> {
        let style = TextStyle {
            spec: &self.state.font,
            letter_spacing: self.state.letter_spacing,
            word_spacing: self.state.word_spacing,
        };
        library().shape(text, &style)
    }

    fn place(&self, shaped: &Shaped) -> Placement {
        let rtl = match self.state.direction {
            Direction::Ltr => false,
            Direction::Rtl => true,
            Direction::Inherit => false,
        };
        let anchor = match (self.state.text_align, rtl) {
            (TextAlign::Left, _) | (TextAlign::Start, false) | (TextAlign::End, true) => 0.0,
            (TextAlign::Right, _) | (TextAlign::End, false) | (TextAlign::Start, true) => shaped.width,
            (TextAlign::Center, _) => shaped.width / 2.0,
        };
        let m = &shaped.metrics;
        // The em box is the font size split in the same ratio as ascent and descent.
        let total = (m.ascent + m.descent).max(f64::MIN_POSITIVE);
        let em_ascent = self.state.font.size * m.ascent / total;
        let em_descent = self.state.font.size * m.descent / total;
        let baseline_offset = match self.state.text_baseline {
            TextBaseline::Alphabetic => 0.0,
            TextBaseline::Top => em_ascent,
            TextBaseline::Hanging => m.ascent * 0.8,
            TextBaseline::Middle => (em_ascent - em_descent) / 2.0,
            TextBaseline::Ideographic | TextBaseline::Bottom => -em_descent,
        };
        Placement { anchor, baseline_offset }
    }

    /// Left edge, baseline and horizontal squeeze in user space, or None when nothing is drawn.
    fn layout(&self, shaped: &Shaped, x: f64, y: f64, max_width: Option<f64>) -> Option<(f64, f64, f64)> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let mut squeeze = 1.0;
        if let Some(max) = max_width {
            if max.is_nan() || max <= 0.0 {
                return None;
            }
            if shaped.width > max {
                squeeze = max / shaped.width;
            }
        }
        let place = self.place(shaped);
        Some((x - place.anchor * squeeze, y + place.baseline_offset, squeeze))
    }

    fn glyph_path(&self, shaped: &Shaped, left: f64, baseline: f64, squeeze: f64) -> Path {
        let ctm = self.state.ctm;
        let mut path = Path::new();
        for glyph in &shaped.glyphs {
            let to_user = |p: crate::path::Point| {
                (left + (glyph.x + p.x * glyph.scale) * squeeze, baseline + glyph.y - p.y * glyph.scale)
            };
            for seg in &glyph.outline.segs {
                match *seg {
                    Seg::Move(p) => {
                        let (px, py) = to_user(p);
                        path.move_to(&ctm, px, py);
                    }
                    Seg::Line(p) => {
                        let (px, py) = to_user(p);
                        path.line_to(&ctm, px, py);
                    }
                    Seg::Quad(c, p) => {
                        let (cx, cy) = to_user(c);
                        let (px, py) = to_user(p);
                        path.quad_to(&ctm, cx, cy, px, py);
                    }
                    Seg::Cubic(a, b, p) => {
                        let (ax, ay) = to_user(a);
                        let (bx, by) = to_user(b);
                        let (px, py) = to_user(p);
                        path.cubic_to(&ctm, ax, ay, bx, by, px, py);
                    }
                    Seg::Close => path.close(),
                }
            }
        }
        path
    }

    pub fn fill_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        let shaped = self.shape(text)?;
        let Some((left, baseline, squeeze)) = self.layout(&shaped, x, y, max_width) else { return Ok(()) };
        if self.fill_cached_glyphs(&shaped, left, baseline, squeeze) {
            return Ok(());
        }
        let path = self.glyph_path(&shaped, left, baseline, squeeze);
        self.fill_device_path(&path, FillRule::Winding);
        Ok(())
    }

    pub fn stroke_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        let shaped = self.shape(text)?;
        if let Some((left, baseline, squeeze)) = self.layout(&shaped, x, y, max_width) {
            let path = self.glyph_path(&shaped, left, baseline, squeeze);
            self.stroke_device_path(&path);
        }
        Ok(())
    }

    /// Fast path for the common case: a solid color, a transform that only scales uniformly and
    /// translates, and no recording. Glyphs come from a cache of coverage masks placed on a quarter
    /// pixel grid in both directions, composited as one layer. Returns false
    /// when the case is not covered and the caller must fill the outlines instead.
    fn fill_cached_glyphs(&mut self, shaped: &Shaped, left: f64, baseline: f64, squeeze: f64) -> bool {
        const MAX_SIZE: f64 = 150.0;
        const MAX_LAYER_PIXELS: usize = 1 << 24;
        let ctm = self.state.ctm;
        let Style::Color(color) = &self.state.fill else { return false };
        let uniform = ctm.b == 0.0 && ctm.c == 0.0 && ctm.a > 0.0 && (ctm.a - ctm.d).abs() <= ctm.a * 1e-9;
        if self.recorder.is_some() || self.pixmap.is_none() || squeeze != 1.0 || !uniform || shaped.glyphs.is_empty() {
            return false;
        }
        if self.state.font.size * ctm.a > MAX_SIZE {
            return false;
        }
        let tint = color.to_skia(self.state.alpha as f32).premultiply().to_color_u8();

        let mut placed = Vec::with_capacity(shaped.glyphs.len());
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for glyph in &shaped.glyphs {
            let dx = ctm.a * (left + glyph.x) + ctm.e;
            let dy = ctm.d * (baseline + glyph.y) + ctm.f;
            if !(dx.is_finite() && dy.is_finite()) || dx.abs() > 1e7 || dy.abs() > 1e7 {
                return false;
            }
            let split = |v: f64| {
                let steps = (v * SUBPIXELS as f64).round() as i64;
                (steps.div_euclid(SUBPIXELS as i64) as i32, steps.rem_euclid(SUBPIXELS as i64) as u8)
            };
            let ((ix, sub_x), (iy, sub_y)) = (split(dx), split(dy));
            let Some(mask) = glyph_cache::mask(shaped.generation, glyph, (glyph.scale * ctm.a) as f32, (sub_x, sub_y)) else { continue };
            let (gx, gy) = (ix + mask.left, iy + mask.top);
            x0 = x0.min(gx);
            y0 = y0.min(gy);
            x1 = x1.max(gx + mask.width as i32);
            y1 = y1.max(gy + mask.height as i32);
            placed.push((mask, gx, gy));
        }
        if placed.is_empty() {
            return true;
        }
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        if w * h > MAX_LAYER_PIXELS {
            return false;
        }
        let mut coverage = vec![0u8; w * h];
        for (mask, gx, gy) in &placed {
            let ox = (gx - x0) as usize;
            for row in 0..mask.height {
                let dst = &mut coverage[((gy - y0) as usize + row) * w + ox..][..mask.width];
                let src = &mask.alpha[row * mask.width..][..mask.width];
                for (d, s) in dst.iter_mut().zip(src) {
                    *d = d.saturating_add(*s);
                }
            }
        }
        let scale = |v: u8, c: u8| ((v as u32 * c as u32 + 127) / 255) as u8;
        let tinted = |c: u8| [scale(tint.red(), c), scale(tint.green(), c), scale(tint.blue(), c), scale(tint.alpha(), c)];

        let clip = self.state.clip.clone();
        let mut draw = |target: &mut Pixmap, ts: tiny_skia::Transform, mask: Option<&tiny_skia::Mask>, blend| {
            let whole_pixels = ts.sx == 1.0 && ts.sy == 1.0 && ts.kx == 0.0 && ts.ky == 0.0 && ts.tx.fract() == 0.0 && ts.ty.fract() == 0.0;
            if blend == tiny_skia::BlendMode::SourceOver && mask.is_none() && whole_pixels {
                blend_over(target, x0 + ts.tx as i32, y0 + ts.ty as i32, w, &coverage, &tinted);
                return;
            }
            let Some(mut layer) = Pixmap::new(w as u32, h as u32) else { return };
            for (px, &c) in layer.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(&coverage) {
                if c != 0 {
                    *px = tinted(c);
                }
            }
            let paint = PixmapPaint { blend_mode: blend, ..PixmapPaint::default() };
            target.draw_pixmap(x0, y0, layer.as_ref(), &paint, ts, mask);
        };
        self.render(Some([x0 as f64, y0 as f64, x1 as f64, y1 as f64]), clip.as_deref(), &mut draw);
        true
    }

    pub fn measure_text(&self, text: &str) -> Result<TextMetrics> {
        let shaped = self.shape(text)?;
        let place = self.place(&shaped);
        let m = &shaped.metrics;
        let total = (m.ascent + m.descent).max(f64::MIN_POSITIVE);
        let size = self.state.font.size;
        let (em_ascent, em_descent) = (size * m.ascent / total, size * m.descent / total);
        let bo = place.baseline_offset;

        let mut bounds: Option<[f64; 4]> = None;
        for g in &shaped.glyphs {
            let b = g.outline.bounds;
            if b[0] == b[2] && b[1] == b[3] {
                continue;
            }
            let rect = [g.x + b[0] * g.scale, b[1] * g.scale - g.y, g.x + b[2] * g.scale, b[3] * g.scale - g.y];
            let acc = bounds.get_or_insert(rect);
            acc[0] = acc[0].min(rect[0]);
            acc[1] = acc[1].min(rect[1]);
            acc[2] = acc[2].max(rect[2]);
            acc[3] = acc[3].max(rect[3]);
        }
        let [min_x, min_y, max_x, max_y] = bounds.unwrap_or([0.0; 4]);
        Ok(TextMetrics {
            width: shaped.width,
            actual_left: place.anchor - min_x,
            actual_right: max_x - place.anchor,
            font_ascent: m.ascent - bo,
            font_descent: m.descent + bo,
            actual_ascent: max_y - bo,
            actual_descent: bo - min_y,
            em_ascent: em_ascent - bo,
            em_descent: em_descent + bo,
            hanging_baseline: m.ascent * 0.8 - bo,
            alphabetic_baseline: 0.0 - bo,
            ideographic_baseline: -em_descent - bo,
        })
    }
}

/// Source-over of premultiplied pixels `tinted(coverage)` onto the target, whose top left of the
/// coverage grid (`w` pixels per row) is at (ox, oy). Pixels outside the target are skipped.
fn blend_over(target: &mut Pixmap, ox: i32, oy: i32, w: usize, coverage: &[u8], tinted: &dyn Fn(u8) -> [u8; 4]) {
    let (tw, th) = (target.width() as i32, target.height() as i32);
    let rows = coverage.len() / w;
    let stride = tw as usize;
    let data = target.data_mut().as_chunks_mut::<4>().0;
    for row in 0..rows {
        let y = oy + row as i32;
        if y < 0 || y >= th {
            continue;
        }
        for (col, &c) in coverage[row * w..][..w].iter().enumerate() {
            let x = ox + col as i32;
            if c == 0 || x < 0 || x >= tw {
                continue;
            }
            let src = tinted(c);
            let dst = &mut data[y as usize * stride + x as usize];
            let keep = 255 - src[3] as u32;
            for k in 0..4 {
                dst[k] = (src[k] as u32 + ((dst[k] as u32 * keep + 255) >> 8)).min(255) as u8;
            }
        }
    }
}
