use std::sync::Arc;

use easelkit_core::{FillRule, Matrix, Rgba, Style};
use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;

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
        other => Err(Error::make(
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

#[wasm_bindgen(js_name = "NativeContext")]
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

#[wasm_bindgen]
impl NativeContext {
    #[wasm_bindgen(js_name = "save")]
    pub fn save(&self) -> Result<()> {
        self.shared.with(|c| c.save())
    }

    #[wasm_bindgen(js_name = "restore")]
    pub fn restore(&self) -> Result<()> {
        self.shared.with(|c| c.restore())
    }

    #[wasm_bindgen(js_name = "reset")]
    pub fn reset(&self) -> Result<()> {
        self.shared.with(|c| c.reset())
    }

    #[wasm_bindgen(js_name = "translate")]
    pub fn translate(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.translate(x, y))
    }

    #[wasm_bindgen(js_name = "scale")]
    pub fn scale(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.scale(x, y))
    }

    #[wasm_bindgen(js_name = "rotate")]
    pub fn rotate(&self, angle: f64) -> Result<()> {
        self.shared.with(|c| c.rotate(angle))
    }

    #[wasm_bindgen(js_name = "transform")]
    pub fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.shared.with(|cv| cv.transform(Matrix::new(a, b, c, d, e, f)))
    }

    #[wasm_bindgen(js_name = "setTransform")]
    pub fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.shared.with(|cv| cv.set_transform(Matrix::new(a, b, c, d, e, f)))
    }

    #[wasm_bindgen(js_name = "resetTransform")]
    pub fn reset_transform(&self) -> Result<()> {
        self.shared.with(|c| c.reset_transform())
    }

    #[wasm_bindgen(js_name = "getTransform")]
    pub fn get_transform(&self) -> Result<Vec<f64>> {
        self.shared.with(|c| {
            let m = c.get_transform();
            vec![m.a, m.b, m.c, m.d, m.e, m.f]
        })
    }

    /// Returns the normalized color string, or null when the input is not a valid CSS color.
    #[wasm_bindgen(js_name = "setFillColor")]
    pub fn set_fill_color(&self, css: String) -> Result<Option<String>> {
        self.shared.with(|c| {
            Rgba::parse(&css).ok().map(|color| {
                c.set_fill_style(Style::Color(color));
                color.to_css()
            })
        })
    }

    #[wasm_bindgen(js_name = "setStrokeColor")]
    pub fn set_stroke_color(&self, css: String) -> Result<Option<String>> {
        self.shared.with(|c| {
            Rgba::parse(&css).ok().map(|color| {
                c.set_stroke_style(Style::Color(color));
                color.to_css()
            })
        })
    }

    #[wasm_bindgen(js_name = "setFillGradient")]
    pub fn set_fill_gradient(&self, gradient: &NativeGradient) -> Result<()> {
        self.set_style(true, Style::Gradient(gradient.inner.clone()))
    }

    #[wasm_bindgen(js_name = "setStrokeGradient")]
    pub fn set_stroke_gradient(&self, gradient: &NativeGradient) -> Result<()> {
        self.set_style(false, Style::Gradient(gradient.inner.clone()))
    }

    /// The CSS color of the current fill style, or null when it is a gradient.
    #[wasm_bindgen(js_name = "fillColor")]
    pub fn fill_color(&self) -> Result<Option<String>> {
        self.shared.with(|c| color_css(c.fill_style()))
    }

    #[wasm_bindgen(js_name = "strokeColor")]
    pub fn stroke_color(&self) -> Result<Option<String>> {
        self.shared.with(|c| color_css(c.stroke_style()))
    }

    #[wasm_bindgen(js_name = "setLineWidth")]
    pub fn set_line_width(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_line_width(v))
    }

    #[wasm_bindgen(js_name = "lineWidth")]
    pub fn line_width(&self) -> Result<f64> {
        self.shared.with(|c| c.line_width())
    }

    #[wasm_bindgen(js_name = "setLineCap")]
    pub fn set_line_cap(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_line_cap(&v);
        })
    }

    #[wasm_bindgen(js_name = "lineCap")]
    pub fn line_cap(&self) -> Result<String> {
        self.shared.with(|c| c.line_cap().to_string())
    }

    #[wasm_bindgen(js_name = "setLineJoin")]
    pub fn set_line_join(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_line_join(&v);
        })
    }

    #[wasm_bindgen(js_name = "lineJoin")]
    pub fn line_join(&self) -> Result<String> {
        self.shared.with(|c| c.line_join().to_string())
    }

    #[wasm_bindgen(js_name = "setMiterLimit")]
    pub fn set_miter_limit(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_miter_limit(v))
    }

    #[wasm_bindgen(js_name = "miterLimit")]
    pub fn miter_limit(&self) -> Result<f64> {
        self.shared.with(|c| c.miter_limit())
    }

    #[wasm_bindgen(js_name = "setLineDash")]
    pub fn set_line_dash(&self, segments: Vec<f64>) -> Result<()> {
        self.shared.with(|c| c.set_line_dash(&segments))
    }

    #[wasm_bindgen(js_name = "lineDash")]
    pub fn line_dash(&self) -> Result<Vec<f64>> {
        self.shared.with(|c| c.line_dash().to_vec())
    }

    #[wasm_bindgen(js_name = "setLineDashOffset")]
    pub fn set_line_dash_offset(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_line_dash_offset(v))
    }

    #[wasm_bindgen(js_name = "lineDashOffset")]
    pub fn line_dash_offset(&self) -> Result<f64> {
        self.shared.with(|c| c.line_dash_offset())
    }

    #[wasm_bindgen(js_name = "setGlobalAlpha")]
    pub fn set_global_alpha(&self, v: f64) -> Result<()> {
        self.shared.with(|c| c.set_global_alpha(v))
    }

    #[wasm_bindgen(js_name = "globalAlpha")]
    pub fn global_alpha(&self) -> Result<f64> {
        self.shared.with(|c| c.global_alpha())
    }

    #[wasm_bindgen(js_name = "setGlobalCompositeOperation")]
    pub fn set_global_composite_operation(&self, v: String) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_composite(&v)?;
            c.set_global_composite_operation(&v);
            Ok(())
        })
    }

    #[wasm_bindgen(js_name = "globalCompositeOperation")]
    pub fn global_composite_operation(&self) -> Result<String> {
        self.shared.with(|c| c.global_composite_operation().to_string())
    }

    #[wasm_bindgen(js_name = "beginPath")]
    pub fn begin_path(&self) -> Result<()> {
        self.shared.with(|c| c.begin_path())
    }

    #[wasm_bindgen(js_name = "closePath")]
    pub fn close_path(&self) -> Result<()> {
        self.shared.with(|c| c.close_path())
    }

    #[wasm_bindgen(js_name = "moveTo")]
    pub fn move_to(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.move_to(x, y))
    }

    #[wasm_bindgen(js_name = "lineTo")]
    pub fn line_to(&self, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.line_to(x, y))
    }

    #[wasm_bindgen(js_name = "quadraticCurveTo")]
    pub fn quadratic_curve_to(&self, cx: f64, cy: f64, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.quadratic_curve_to(cx, cy, x, y))
    }

    #[wasm_bindgen(js_name = "bezierCurveTo")]
    pub fn bezier_curve_to(&self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> Result<()> {
        self.shared.with(|c| c.bezier_curve_to(c1x, c1y, c2x, c2y, x, y))
    }

    #[wasm_bindgen(js_name = "arc")]
    pub fn arc(&self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.shared.try_with(|c| c.arc(x, y, r, start, end, ccw))
    }

    #[wasm_bindgen(js_name = "arcTo")]
    pub fn arc_to(&self, x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Result<()> {
        self.shared.try_with(|c| c.arc_to(x1, y1, x2, y2, r))
    }

    #[wasm_bindgen(js_name = "ellipse")]
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.shared.try_with(|c| c.ellipse(x, y, rx, ry, rot, start, end, ccw))
    }

    #[wasm_bindgen(js_name = "rect")]
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.rect(x, y, w, h))
    }

    /// radii holds exactly four values: top-left, top-right, bottom-right, bottom-left.
    #[wasm_bindgen(js_name = "roundRect")]
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64, radii: Vec<f64>) -> Result<()> {
        let radii: [f64; 4] = radii.try_into().map_err(|_| {
            Error::make(Code("ERR_INVALID_ARGUMENT"), "roundRect expects four corner radii")
        })?;
        self.shared.try_with(|c| c.round_rect(x, y, w, h, radii))
    }

    #[wasm_bindgen(js_name = "fill")]
    pub fn fill(&self, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.fill(rule))
    }

    #[wasm_bindgen(js_name = "stroke")]
    pub fn stroke(&self) -> Result<()> {
        self.shared.with(|c| c.stroke())
    }

    #[wasm_bindgen(js_name = "clip")]
    pub fn clip(&self, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.clip(rule))
    }

    #[wasm_bindgen(js_name = "fillRect")]
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.fill_rect(x, y, w, h))
    }

    #[wasm_bindgen(js_name = "strokeRect")]
    pub fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.with(|c| c.stroke_rect(x, y, w, h))
    }

    #[wasm_bindgen(js_name = "addPage")]
    pub fn add_page(&self, width: Option<u32>, height: Option<u32>) -> Result<()> {
        self.shared.try_with(|c| c.add_page(width, height))
    }

    #[wasm_bindgen(js_name = "clearRect")]
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.shared.try_with(|c| c.try_clear_rect(x, y, w, h))
    }

    #[wasm_bindgen(js_name = "setImageSmoothingEnabled")]
    pub fn set_image_smoothing_enabled(&self, v: bool) -> Result<()> {
        self.shared.with(|c| c.set_image_smoothing_enabled(v))
    }

    #[wasm_bindgen(js_name = "imageSmoothingEnabled")]
    pub fn image_smoothing_enabled(&self) -> Result<bool> {
        self.shared.with(|c| c.image_smoothing_enabled())
    }

    #[wasm_bindgen(js_name = "setImageSmoothingQuality")]
    pub fn set_image_smoothing_quality(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_image_smoothing_quality(&v);
        })
    }

    #[wasm_bindgen(js_name = "imageSmoothingQuality")]
    pub fn image_smoothing_quality(&self) -> Result<String> {
        self.shared.with(|c| c.image_smoothing_quality().to_string())
    }

    #[wasm_bindgen(js_name = "drawBitmap")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bitmap(&self, bitmap: &NativeBitmap, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64) -> Result<()> {
        self.shared.with(|c| c.draw_image(&bitmap.inner, sx, sy, sw, sh, dx, dy, dw, dh))
    }

    /// The source canvas is copied first, so drawing a canvas onto itself works.
    #[wasm_bindgen(js_name = "drawCanvas")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_canvas(&self, source: &NativeCanvas, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64) -> Result<()> {
        let bitmap = source.bitmap()?;
        self.shared.with(|c| c.draw_image(&bitmap, sx, sy, sw, sh, dx, dy, dw, dh))
    }

    #[wasm_bindgen(js_name = "setFont")]
    pub fn set_font(&self, css: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_font(&css);
        })
    }

    #[wasm_bindgen(js_name = "font")]
    pub fn font(&self) -> Result<String> {
        self.shared.with(|c| c.font())
    }

    #[wasm_bindgen(js_name = "setTextAlign")]
    pub fn set_text_align(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_text_align(&v);
        })
    }

    #[wasm_bindgen(js_name = "textAlign")]
    pub fn text_align(&self) -> Result<String> {
        self.shared.with(|c| c.text_align().to_string())
    }

    #[wasm_bindgen(js_name = "setTextBaseline")]
    pub fn set_text_baseline(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_text_baseline(&v);
        })
    }

    #[wasm_bindgen(js_name = "textBaseline")]
    pub fn text_baseline(&self) -> Result<String> {
        self.shared.with(|c| c.text_baseline().to_string())
    }

    #[wasm_bindgen(js_name = "setDirection")]
    pub fn set_direction(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_direction(&v);
        })
    }

    #[wasm_bindgen(js_name = "direction")]
    pub fn direction(&self) -> Result<String> {
        self.shared.with(|c| c.direction().to_string())
    }

    #[wasm_bindgen(js_name = "setLetterSpacing")]
    pub fn set_letter_spacing(&self, px: f64) -> Result<()> {
        self.shared.with(|c| c.set_letter_spacing(px))
    }

    #[wasm_bindgen(js_name = "letterSpacing")]
    pub fn letter_spacing(&self) -> Result<f64> {
        self.shared.with(|c| c.letter_spacing())
    }

    #[wasm_bindgen(js_name = "setWordSpacing")]
    pub fn set_word_spacing(&self, px: f64) -> Result<()> {
        self.shared.with(|c| c.set_word_spacing(px))
    }

    #[wasm_bindgen(js_name = "wordSpacing")]
    pub fn word_spacing(&self) -> Result<f64> {
        self.shared.with(|c| c.word_spacing())
    }

    #[wasm_bindgen(js_name = "fillText")]
    pub fn fill_text(&self, text: String, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        self.shared.try_with(|c| c.fill_text(&text, x, y, max_width))
    }

    #[wasm_bindgen(js_name = "strokeText")]
    pub fn stroke_text(&self, text: String, x: f64, y: f64, max_width: Option<f64>) -> Result<()> {
        self.shared.try_with(|c| c.stroke_text(&text, x, y, max_width))
    }

    /// Returns width, actualBoundingBoxLeft, Right, fontBoundingBoxAscent, Descent,
    /// actualBoundingBoxAscent, Descent, emHeightAscent, Descent, hangingBaseline,
    /// alphabeticBaseline, ideographicBaseline, in that order.
    #[wasm_bindgen(js_name = "measureText")]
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

    #[wasm_bindgen(js_name = "setFillPattern")]
    pub fn set_fill_pattern(&self, pattern: &NativePattern) -> Result<()> {
        self.set_style(true, Style::Pattern(pattern.inner.clone()))
    }

    #[wasm_bindgen(js_name = "setStrokePattern")]
    pub fn set_stroke_pattern(&self, pattern: &NativePattern) -> Result<()> {
        self.set_style(false, Style::Pattern(pattern.inner.clone()))
    }

    #[wasm_bindgen(js_name = "fillPath")]
    pub fn fill_path(&self, path: &NativePath, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.fill_path(&path, rule))
    }

    #[wasm_bindgen(js_name = "strokePath")]
    pub fn stroke_path(&self, path: &NativePath) -> Result<()> {
        let path = path.snapshot();
        self.shared.with(|c| c.stroke_path(&path))
    }

    #[wasm_bindgen(js_name = "clipPath")]
    pub fn clip_path(&self, path: &NativePath, rule: String) -> Result<()> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.clip_path(&path, rule))
    }

    #[wasm_bindgen(js_name = "isPointInCurrentPath")]
    pub fn is_point_in_current_path(&self, x: f64, y: f64, rule: String) -> Result<bool> {
        let rule = fill_rule(&rule)?;
        self.shared.with(|c| c.is_point_in_current_path(x, y, rule))
    }

    #[wasm_bindgen(js_name = "isPointInPath")]
    pub fn is_point_in_path(&self, path: &NativePath, x: f64, y: f64, rule: String) -> Result<bool> {
        let rule = fill_rule(&rule)?;
        let path = path.snapshot();
        self.shared.with(|c| c.is_point_in_path(&path, x, y, rule))
    }

    #[wasm_bindgen(js_name = "isPointInCurrentStroke")]
    pub fn is_point_in_current_stroke(&self, x: f64, y: f64) -> Result<bool> {
        self.shared.with(|c| c.is_point_in_current_stroke(x, y))
    }

    #[wasm_bindgen(js_name = "isPointInStroke")]
    pub fn is_point_in_stroke(&self, path: &NativePath, x: f64, y: f64) -> Result<bool> {
        let path = path.snapshot();
        self.shared.with(|c| c.is_point_in_stroke(&path, x, y))
    }

    #[wasm_bindgen(js_name = "getImageData")]
    pub fn get_image_data(&self, sx: i32, sy: i32, sw: i32, sh: i32) -> Result<Uint8Array> {
        let data = self.shared.try_with(|c| c.get_image_data(sx, sy, sw, sh))?;
        Ok(Uint8Array::from(data.as_slice()))
    }

    #[wasm_bindgen(js_name = "putImageData")]
    #[allow(clippy::too_many_arguments)]
    pub fn put_image_data(
        &self,
        data: Vec<u8>,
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

    #[wasm_bindgen(js_name = "setShadowColor")]
    pub fn set_shadow_color(&self, v: String) -> Result<()> {
        self.shared.with(|c| {
            c.set_shadow_color(&v);
        })
    }

    #[wasm_bindgen(js_name = "shadowColor")]
    pub fn shadow_color(&self) -> Result<String> {
        self.shared.with(|c| c.shadow_color())
    }

    #[wasm_bindgen(js_name = "setShadowBlur")]
    pub fn set_shadow_blur(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_blur(v)?;
            c.set_shadow_blur(v);
            Ok(())
        })
    }

    #[wasm_bindgen(js_name = "shadowBlur")]
    pub fn shadow_blur(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_blur())
    }

    #[wasm_bindgen(js_name = "setShadowOffsetX")]
    pub fn set_shadow_offset_x(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_offset(v)?;
            c.set_shadow_offset_x(v);
            Ok(())
        })
    }

    #[wasm_bindgen(js_name = "shadowOffsetX")]
    pub fn shadow_offset_x(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_offset_x())
    }

    #[wasm_bindgen(js_name = "setShadowOffsetY")]
    pub fn set_shadow_offset_y(&self, v: f64) -> Result<()> {
        self.shared.try_with(|c| {
            c.check_shadow_offset(v)?;
            c.set_shadow_offset_y(v);
            Ok(())
        })
    }

    #[wasm_bindgen(js_name = "shadowOffsetY")]
    pub fn shadow_offset_y(&self) -> Result<f64> {
        self.shared.with(|c| c.shadow_offset_y())
    }

    /// Returns false when the text is not a supported filter list; the filter is left unchanged.
    #[wasm_bindgen(js_name = "setFilter")]
    pub fn set_filter(&self, v: String) -> Result<bool> {
        self.shared.try_with(|c| {
            c.check_filter(&v)?;
            Ok(c.set_filter(&v))
        })
    }

    #[wasm_bindgen(js_name = "filter")]
    pub fn filter(&self) -> Result<String> {
        self.shared.with(|c| c.filter().to_string())
    }
}
