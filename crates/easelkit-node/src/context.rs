use std::sync::Arc;

use easelkit_core::{FillRule, Matrix, Rgba, Style};
use napi_derive::napi;

use crate::canvas::Shared;
use crate::error::{Code, Error, Result};
use crate::bitmap::NativeBitmap;
use crate::canvas::NativeCanvas;
use crate::gradient::NativeGradient;
use crate::path2d::NativePath;
use crate::pattern::NativePattern;

fn fill_rule(name: &str) -> Result<FillRule> {
    match name {
        "nonzero" => Ok(FillRule::Winding),
        "evenodd" => Ok(FillRule::EvenOdd),
        other => Err(Error::new(
            Code("ERR_INVALID_ARGUMENT"),
            format!("fill rule must be \"nonzero\" or \"evenodd\", got {other:?}"),
        )),
    }
}

fn color_css(style: &Style) -> Option<String> {
    match style {
        Style::Color(c) => Some(c.to_css()),
        Style::Gradient(_) | Style::Pattern(_) => None,
    }
}

#[napi(js_name = "NativeContext")]
pub struct NativeContext {
    shared: Arc<Shared>,
}

impl NativeContext {
    pub fn new(shared: Arc<Shared>) -> Self {
        NativeContext { shared }
    }

    fn set_style(&self, fill: bool, style: Style) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_style(&style)?;
            if fill {
                c.set_fill_style(style);
            } else {
                c.set_stroke_style(style);
            }
            Ok(())
        })
    }
}

#[napi]
impl NativeContext {
    #[napi]
    pub fn save(&self) -> Result<()> {
        self.shared.with(|c| c.save())
    }

    #[napi]
    pub fn restore(&self) -> Result<()> {
        self.shared.with(|c| c.restore())
    }

    #[napi]
    pub fn reset(&self) -> Result<()> {
        self.shared.with(|c| c.reset())
    }

    #[napi]
    pub fn translate(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.translate(x, y))
    }

    #[napi]
    pub fn scale(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.scale(x, y))
    }

    #[napi]
    pub fn rotate(&self, angle: f64) -> Result<()> {
        self.shared.with(|c| c.rotate(angle))
    }

    #[napi]
    pub fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.shared.with(|cv| cv.transform(Matrix::new(a, b, c, d, e, f)))
    }

    #[napi]
    pub fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.shared.with(|cv| cv.set_transform(Matrix::new(a, b, c, d, e, f)))
    }

    #[napi]
    pub fn reset_transform(&self) -> Result<()> {
        self.shared.with(|c| c.reset_transform())
    }

    #[napi]
    pub fn get_transform(&self) -> Result<Vec<f64>> {
        self.shared.with(|c| {
            let m = c.get_transform();
            vec![m.a, m.b, m.c, m.d, m.e, m.f]
        })
    }

    /// Returns the normalized color string, or null when the input is not a valid CSS color.
    #[napi]
    pub fn set_fill_color(&self, css: String) -> Result<Option<String>> {
        self.shared.with(|c| {
            Rgba::parse(&css).ok().map(|color| {
                c.set_fill_style(Style::Color(color));
                color.to_css()
            })
        })
    }

    #[napi]
    pub fn set_stroke_color(&self, css: String) -> Result<Option<String>> {
        self.shared.with(|c| {
            Rgba::parse(&css).ok().map(|color| {
                c.set_stroke_style(Style::Color(color));
                color.to_css()
            })
        })
    }

    #[napi]
    pub fn set_fill_gradient(&self, gradient: &NativeGradient) -> Result<()> {
        self.set_style(true, Style::Gradient(gradient.inner.clone()))
    }

    #[napi]
    pub fn set_stroke_gradient(&self, gradient: &NativeGradient) -> Result<()> {
        self.set_style(false, Style::Gradient(gradient.inner.clone()))
    }

    /// The CSS color of the current fill style, or null when it is a gradient.
    #[napi]
    pub fn fill_color(&self) -> Result<Option<String>> {
        self.shared.with(|c| color_css(c.fill_style()))
    }

    #[napi]
    pub fn stroke_color(&self) -> Result<Option<String>> {
        self.shared.with(|c| color_css(c.stroke_style()))
    }

    #[napi]
    pub fn set_line_width(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_line_width(v))
    }

    #[napi]
    pub fn line_width(&self) -> Result<f64> {
        self.shared.with(|c| c.line_width())
    }

    #[napi]
    pub fn set_line_cap(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_line_cap(&v);
        })
    }

    #[napi]
    pub fn line_cap(&self) -> Result<String> {
        self.shared.with(|c| c.line_cap().to_string())
    }

    #[napi]
    pub fn set_line_join(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_line_join(&v);
        })
    }

    #[napi]
    pub fn line_join(&self) -> Result<String> {
        self.shared.with(|c| c.line_join().to_string())
    }

    #[napi]
    pub fn set_miter_limit(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_miter_limit(v))
    }

    #[napi]
    pub fn miter_limit(&self) -> Result<f64> {
        self.shared.with(|c| c.miter_limit())
    }

    #[napi]
    pub fn set_line_dash(&self, segments: Vec<f64>) -> Result<()> {
        self.shared.with(|c| c.set_line_dash(&segments))
    }

    #[napi]
    pub fn line_dash(&self) -> Result<Vec<f64>> {
        self.shared.with(|c| c.line_dash().to_vec())
    }

    #[napi]
    pub fn set_line_dash_offset(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_line_dash_offset(v))
    }

    #[napi]
    pub fn line_dash_offset(&self) -> Result<f64> {
        self.shared.with(|c| c.line_dash_offset())
    }

    #[napi]
    pub fn set_global_alpha(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_global_alpha(v))
    }

    #[napi]
    pub fn global_alpha(&self) -> Result<f64> {
        self.shared.with(|c| c.global_alpha())
    }

    #[napi]
    pub fn set_global_composite_operation(&self, v: String) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_composite(&v)?;
            c.set_global_composite_operation(&v);
            Ok(())
        })
    }

    #[napi]
    pub fn global_composite_operation(&self) -> Result<String> {
        self.shared.with(|c| c.global_composite_operation().to_string())
    }

    #[napi]
    pub fn begin_path(&self) -> Result<()> {
        self.shared.with(|c| c.begin_path())
    }

    #[napi]
    pub fn close_path(&self) -> Result<()> {
        self.shared.with(|c| c.close_path())
    }

    #[napi]
    pub fn move_to(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.move_to(x, y))
    }

    #[napi]
    pub fn line_to(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.line_to(x, y))
    }

    #[napi]
    pub fn quadratic_curve_to(&self, cx: f64, cy: f64, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.quadratic_curve_to(cx, cy, x, y))
    }

    #[napi]
    pub fn bezier_curve_to(&self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.bezier_curve_to(c1x, c1y, c2x, c2y, x, y))
    }

    #[napi]
    pub fn arc(&self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.shared.try_with(|c| c.arc(x, y, r, start, end, ccw))
    }

    #[napi]
    pub fn arc_to(&self, x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Result<()> {
        self.shared.try_with(|c| c.arc_to(x1, y1, x2, y2, r))
    }

    #[napi]
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.shared.try_with(|c| c.ellipse(x, y, rx, ry, rot, start, end, ccw))
    }

    #[napi]
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.rect(x, y, w, h))
    }

    /// radii holds exactly four values: top-left, top-right, bottom-right, bottom-left.
    #[napi]
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64, radii: Vec<f64>) -> Result<()> {
        let radii: [f64; 4] = radii.try_into().map_err(|_| {
            Error::new(Code("ERR_INVALID_ARGUMENT"), "roundRect expects four corner radii")
        })?;
        self.shared.try_with(|c| c.round_rect(x, y, w, h, radii))
    }

    #[napi]
    pub fn fill(&self, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.fill(rule))
    }

    #[napi]
    pub fn stroke(&self) -> Result<()> {
        self.shared.with(|c| c.stroke())
    }

    #[napi]
    pub fn clip(&self, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.clip(rule))
    }

    #[napi]
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.fill_rect(x, y, w, h))
    }

    #[napi]
    pub fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.stroke_rect(x, y, w, h))
    }

    #[napi]
    pub fn add_page(&self, width: Option<u32>, height: Option<u32>) -> Result<()> {
        self.shared.try_with(|c| c.add_page(width, height))
    }

    #[napi]
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.try_with(|c| c.try_clear_rect(x, y, w, h))
    }

    #[napi]
    pub fn set_image_smoothing_enabled(&self, v: bool) -> Result<()> {
        self.shared.with(|c| c.set_image_smoothing_enabled(v))
    }

    #[napi]
    pub fn image_smoothing_enabled(&self) -> Result<bool> {
        self.shared.with(|c| c.image_smoothing_enabled())
    }

    #[napi]
    pub fn set_image_smoothing_quality(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_image_smoothing_quality(&v);
        })
    }

    #[napi]
    pub fn image_smoothing_quality(&self) -> Result<String> {
        self.shared.with(|c| c.image_smoothing_quality().to_string())
    }

    #[napi]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bitmap(&self, bitmap: &NativeBitmap, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64) -> Result<()> {
        self.shared.with(|c| c.draw_image(&bitmap.inner, sx, sy, sw, sh, dx, dy, dw, dh))
    }

    /// The source canvas is copied first, so drawing a canvas onto itself works.
    #[napi]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_canvas(&self, source: &NativeCanvas, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64) -> Result<()> {
        let bitmap = source.bitmap()?;
        self.shared.with(|c| c.draw_image(&bitmap, sx, sy, sw, sh, dx, dy, dw, dh))
    }

    #[napi]
    pub fn set_font(&self, css: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_font(&css);
        })
    }

    #[napi]
    pub fn font(&self) -> Result<String> {
        self.shared.with(|c| c.font())
    }

    #[napi]
    pub fn set_text_align(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_text_align(&v);
        })
    }

    #[napi]
    pub fn text_align(&self) -> Result<String> {
        self.shared.with(|c| c.text_align().to_string())
    }

    #[napi]
    pub fn set_text_baseline(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_text_baseline(&v);
        })
    }

    #[napi]
    pub fn text_baseline(&self) -> Result<String> {
        self.shared.with(|c| c.text_baseline().to_string())
    }

    #[napi]
    pub fn set_direction(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_direction(&v);
        })
    }

    #[napi]
    pub fn direction(&self) -> Result<String> {
        self.shared.with(|c| c.direction().to_string())
    }

    #[napi]
    pub fn set_letter_spacing(&self, px: f64) -> Result<()> {
        self.shared.with(|c| c.set_letter_spacing(px))
    }

    #[napi]
    pub fn letter_spacing(&self) -> Result<f64> {
        self.shared.with(|c| c.letter_spacing())
    }

    #[napi]
    pub fn set_word_spacing(&self, px: f64) -> Result<()> {
        self.shared.with(|c| c.set_word_spacing(px))
    }

    #[napi]
    pub fn word_spacing(&self) -> Result<f64> {
        self.shared.with(|c| c.word_spacing())
    }

    #[napi]
    pub fn fill_text(&self, text: String, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        self.shared.try_with(|c| c.fill_text(&text, x, y, max_width))
    }

    #[napi]
    pub fn stroke_text(&self, text: String, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        self.shared.try_with(|c| c.stroke_text(&text, x, y, max_width))
    }

    /// Returns width, actualBoundingBoxLeft, Right, fontBoundingBoxAscent, Descent,
    /// actualBoundingBoxAscent, Descent, emHeightAscent, Descent, hangingBaseline,
    /// alphabeticBaseline, ideographicBaseline, in that order.
    #[napi]
    pub fn measure_text(&self, text: String) -> Result<Vec<f64>> {
        let m = self.shared.try_with(|c| c.measure_text(&text))?;
        Ok(vec![
            m.width,
            m.actual_left,
            m.actual_right,
            m.font_ascent,
            m.font_descent,
            m.actual_ascent,
            m.actual_descent,
            m.em_ascent,
            m.em_descent,
            m.hanging_baseline,
            m.alphabetic_baseline,
            m.ideographic_baseline,
        ])
    }

    #[napi]
    pub fn set_fill_pattern(&self, pattern: &NativePattern) -> Result<()> {
        self.set_style(true, Style::Pattern(pattern.inner.clone()))
    }

    #[napi]
    pub fn set_stroke_pattern(&self, pattern: &NativePattern) -> Result<()> {
        self.set_style(false, Style::Pattern(pattern.inner.clone()))
    }

    #[napi]
    pub fn fill_path(&self, path: &NativePath, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.fill_path(&path, rule))
    }

    #[napi]
    pub fn stroke_path(&self, path: &NativePath) -> Result<()> {
        let path = path.snapshot();
        self.shared.with(|c| c.stroke_path(&path))
    }

    #[napi]
    pub fn clip_path(&self, path: &NativePath, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.clip_path(&path, rule))
    }

    #[napi]
    pub fn is_point_in_current_path(&self, x: f64, y: f64, rule: String) -> Result<bool> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.is_point_in_current_path(x, y, rule))
    }

    #[napi]
    pub fn is_point_in_path(&self, path: &NativePath, x: f64, y: f64, rule: String) -> Result<bool> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.is_point_in_path(&path, x, y, rule))
    }

    #[napi]
    pub fn is_point_in_current_stroke(&self, x: f64, y: f64) -> Result<bool> {
        self.shared.with(|c| c.is_point_in_current_stroke(x, y))
    }

    #[napi]
    pub fn is_point_in_stroke(&self, path: &NativePath, x: f64, y: f64) -> Result<bool> {
        let path = path.snapshot();
        self.shared.with(|c| c.is_point_in_stroke(&path, x, y))
    }

    #[napi]
    pub fn get_image_data(&self, sx: i32, sy: i32, sw: i32, sh: i32) -> Result<napi::bindgen_prelude::Buffer> {
        let data = self.shared.try_with(|c| c.get_image_data(sx, sy, sw, sh))?;
        Ok(data.into())
    }

    #[napi]
    #[allow(clippy::too_many_arguments)]
    pub fn put_image_data(
        &self,
        data: napi::bindgen_prelude::Buffer,
        width: u32,
        height: u32,
        dx: i32,
        dy: i32,
        dirty_x: Option<i32>,
        dirty_y: Option<i32>,
        dirty_w: Option<i32>,
        dirty_h: Option<i32>,
    ) -> Result<()> {
        let dirty = match (dirty_x, dirty_y, dirty_w, dirty_h) {
            (Some(x), Some(y), Some(w), Some(h)) => Some((x, y, w, h)),
            _ => None,
        };
        self.shared.try_with(|c| {
            c.require_raster("putImageData")?;
            c.put_image_data(&data, width, height, dx, dy, dirty);
            Ok(())
        })
    }

    #[napi]
    pub fn set_shadow_color(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_shadow_color(&v);
        })
    }

    #[napi]
    pub fn shadow_color(&self) -> Result<String> {
        self.shared.with(|c| c.shadow_color())
    }

    #[napi]
    pub fn set_shadow_blur(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_blur(v)?;
            c.set_shadow_blur(v);
            Ok(())
        })
    }

    #[napi]
    pub fn shadow_blur(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_blur())
    }

    #[napi]
    pub fn set_shadow_offset_x(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_offset(v)?;
            c.set_shadow_offset_x(v);
            Ok(())
        })
    }

    #[napi]
    pub fn shadow_offset_x(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_offset_x())
    }

    #[napi]
    pub fn set_shadow_offset_y(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_offset(v)?;
            c.set_shadow_offset_y(v);
            Ok(())
        })
    }

    #[napi]
    pub fn shadow_offset_y(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_offset_y())
    }

    /// Returns false when the text is not a supported filter list; the filter is left unchanged.
    #[napi]
    pub fn set_filter(&self, v: String) -> Result<bool> {
        self.shared.try_with(|c| {
            c.check_filter(&v)?;
            Ok(c.set_filter(&v))
        })
    }

    #[napi]
    pub fn filter(&self) -> Result<String> {
        self.shared.with(|c| c.filter().to_string())
    }
}
