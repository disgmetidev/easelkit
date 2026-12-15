use tiny_skia::FillRule;

use super::{Canvas, Direction, TextAlign, TextBaseline};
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

    fn text_path(&self, text: &str, x: f64, y: f64, max_width: Option<f64>) -> Result<Option<Path>> {
        let shaped = self.shape(text)?;
        if !x.is_finite() || !y.is_finite() {
            return Ok(None);
        }
        let mut squeeze = 1.0;
        if let Some(max) = max_width {
            if max.is_nan() || max <= 0.0 {
                return Ok(None);
            }
            if shaped.width > max {
                squeeze = max / shaped.width;
            }
        }
        let place = self.place(&shaped);
        let left = x - place.anchor * squeeze;
        let baseline = y + place.baseline_offset;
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
        Ok(Some(path))
    }

    pub fn fill_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        if let Some(path) = self.text_path(text, x, y, max_width)? {
            self.fill_device_path(&path, FillRule::Winding);
        }
        Ok(())
    }

    pub fn stroke_text(&mut self, text: &str, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        if let Some(path) = self.text_path(text, x, y, max_width)? {
            self.stroke_device_path(&path);
        }
        Ok(())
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
