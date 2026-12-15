use std::sync::{Arc, Mutex};

use tiny_skia::{FilterQuality, GradientStop, LinearGradient, Point, RadialGradient, Shader, SpreadMode, SweepGradient, Transform};

use crate::color::Rgba;
use crate::error::{Error, Result};
use crate::image_data::Bitmap;
use crate::matrix::Matrix;
use crate::path::Path;

#[derive(Clone, Debug)]
pub enum GradientKind {
    Linear { x0: f64, y0: f64, x1: f64, y1: f64 },
    Radial { x0: f64, y0: f64, r0: f64, x1: f64, y1: f64, r1: f64 },
    Conic { x: f64, y: f64, angle: f64 },
}

#[derive(Clone, Debug)]
pub struct Gradient {
    kind: GradientKind,
    stops: Vec<(f64, Rgba)>,
}

impl Gradient {
    pub fn linear(x0: f64, y0: f64, x1: f64, y1: f64) -> Result<Gradient> {
        require_finite(&[x0, y0, x1, y1])?;
        Ok(Gradient { kind: GradientKind::Linear { x0, y0, x1, y1 }, stops: Vec::new() })
    }

    pub fn radial(x0: f64, y0: f64, r0: f64, x1: f64, y1: f64, r1: f64) -> Result<Gradient> {
        require_finite(&[x0, y0, r0, x1, y1, r1])?;
        if r0 < 0.0 || r1 < 0.0 {
            return Err(Error::IndexSize("gradient radius must not be negative".into()));
        }
        Ok(Gradient { kind: GradientKind::Radial { x0, y0, r0, x1, y1, r1 }, stops: Vec::new() })
    }

    pub fn conic(angle: f64, x: f64, y: f64) -> Result<Gradient> {
        require_finite(&[angle, x, y])?;
        Ok(Gradient { kind: GradientKind::Conic { x, y, angle }, stops: Vec::new() })
    }

    pub fn add_color_stop(&mut self, offset: f64, color: &str) -> Result<()> {
        if !(0.0..=1.0).contains(&offset) {
            return Err(Error::IndexSize(format!("color stop offset {offset} is not between 0 and 1")));
        }
        let color = Rgba::parse(color)?;
        // Stops with equal offsets keep insertion order.
        let at = self.stops.partition_point(|(o, _)| *o <= offset);
        self.stops.insert(at, (offset, color));
        Ok(())
    }

    pub fn kind(&self) -> &GradientKind {
        &self.kind
    }

    pub fn stops(&self) -> &[(f64, Rgba)] {
        &self.stops
    }

    /// False when the gradient paints nothing: no stops, or all geometry collapsed to a point.
    pub fn paints(&self) -> bool {
        if self.stops.is_empty() {
            return false;
        }
        match self.kind {
            GradientKind::Linear { x0, y0, x1, y1 } => x0 != x1 || y0 != y1,
            GradientKind::Radial { x0, y0, r0, x1, y1, r1 } => x0 != x1 || y0 != y1 || r0 != r1,
            GradientKind::Conic { .. } => true,
        }
    }

    /// Builds the tiny-skia shader. `transform` maps gradient space to device space.
    /// Returns None when the gradient paints nothing.
    pub fn shader(&self, transform: Transform, alpha: f32) -> Option<Shader<'static>> {
        if self.stops.is_empty() {
            return None;
        }
        let stops: Vec<GradientStop> =
            self.stops.iter().map(|(o, c)| GradientStop::new(*o as f32, c.to_skia(alpha))).collect();
        let pt = |x: f64, y: f64| Point::from_xy(x as f32, y as f32);
        match self.kind {
            GradientKind::Linear { x0, y0, x1, y1 } => {
                if x0 == x1 && y0 == y1 {
                    return None;
                }
                LinearGradient::new(pt(x0, y0), pt(x1, y1), stops, SpreadMode::Pad, transform)
            }
            GradientKind::Radial { x0, y0, r0, x1, y1, r1 } => {
                if x0 == x1 && y0 == y1 && r0 == r1 {
                    return None;
                }
                RadialGradient::new(pt(x0, y0), r0 as f32, pt(x1, y1), r1 as f32, stops, SpreadMode::Pad, transform)
            }
            GradientKind::Conic { x, y, angle } => {
                let turn = Transform::from_rotate_at(angle.to_degrees() as f32, x as f32, y as f32);
                SweepGradient::new(pt(x, y), 0.0, 360.0, stops, SpreadMode::Pad, transform.pre_concat(turn))
            }
        }
    }
}

fn require_finite(values: &[f64]) -> Result<()> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidArgument("gradient parameters must be finite numbers".into()))
    }
}

/// Gradients are live objects: color stops added after the gradient was assigned as a
/// style still apply, so the context shares the gradient instead of copying it.
pub type SharedGradient = Arc<Mutex<Gradient>>;

/// A repeating image used as a fill or stroke style. The transform is shared, so
/// `setTransform` after assignment still applies.
#[derive(Debug)]
pub struct Pattern {
    bitmap: Arc<Bitmap>,
    repeat_x: bool,
    repeat_y: bool,
    transform: Mutex<Matrix>,
}

impl Pattern {
    /// `repetition` is one of repeat, repeat-x, repeat-y, no-repeat, or empty (same as repeat).
    pub fn new(bitmap: Arc<Bitmap>, repetition: &str) -> Result<Pattern> {
        let (repeat_x, repeat_y) = match repetition {
            "" | "repeat" => (true, true),
            "repeat-x" => (true, false),
            "repeat-y" => (false, true),
            "no-repeat" => (false, false),
            other => return Err(Error::InvalidArgument(format!("unknown pattern repetition {other:?}"))),
        };
        Ok(Pattern { bitmap, repeat_x, repeat_y, transform: Mutex::new(Matrix::IDENTITY) })
    }

    pub fn set_transform(&self, m: Matrix) {
        *self.transform.lock().unwrap_or_else(|e| e.into_inner()) = m;
    }

    pub fn transform(&self) -> Matrix {
        *self.transform.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The shader always repeats in both directions; the region outside the requested
    /// repetition is cut away with this device-space path, built for the given matrix.
    fn restriction(&self, ctm: &Matrix) -> Option<Path> {
        if self.repeat_x && self.repeat_y {
            return None;
        }
        const FAR: f64 = 1.0e7;
        let (w, h) = (self.bitmap.width() as f64, self.bitmap.height() as f64);
        let (x, width) = if self.repeat_x { (-FAR, 2.0 * FAR) } else { (0.0, w) };
        let (y, height) = if self.repeat_y { (-FAR, 2.0 * FAR) } else { (0.0, h) };
        let mut p = Path::new();
        p.rect(&ctm.mul(&self.transform()), x, y, width, height);
        Some(p)
    }
}

#[derive(Clone, Debug)]
pub enum Style {
    Color(Rgba),
    Gradient(SharedGradient),
    Pattern(Arc<Pattern>),
}

impl Style {
    /// `transform` maps style space to device space. `quality` is only used by patterns.
    pub fn shader(&self, transform: Transform, alpha: f32, quality: FilterQuality) -> Option<Shader<'_>> {
        match self {
            Style::Color(c) => Some(Shader::SolidColor(c.to_skia(alpha))),
            Style::Gradient(g) => g.lock().unwrap_or_else(|e| e.into_inner()).shader(transform, alpha),
            Style::Pattern(p) => {
                let t = p.transform().to_skia();
                Some(tiny_skia::Pattern::new(p.bitmap.pixmap().as_ref(), SpreadMode::Repeat, quality, alpha, transform.pre_concat(t)))
            }
        }
    }

    /// Device-space region the style paints, when it does not cover the whole plane.
    pub fn restriction(&self, ctm: &Matrix) -> Option<Path> {
        match self {
            Style::Pattern(p) => p.restriction(ctm),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_are_ordered_and_stable() {
        let mut g = Gradient::linear(0.0, 0.0, 10.0, 0.0).unwrap();
        g.add_color_stop(1.0, "blue").unwrap();
        g.add_color_stop(0.0, "red").unwrap();
        g.add_color_stop(0.5, "lime").unwrap();
        g.add_color_stop(0.5, "white").unwrap();
        let offsets: Vec<f64> = g.stops.iter().map(|s| s.0).collect();
        assert_eq!(offsets, vec![0.0, 0.5, 0.5, 1.0]);
        assert_eq!(g.stops[1].1, Rgba::parse("lime").unwrap());
        assert_eq!(g.stops[2].1, Rgba::parse("white").unwrap());
    }

    #[test]
    fn bad_stop_arguments_are_rejected() {
        let mut g = Gradient::linear(0.0, 0.0, 1.0, 1.0).unwrap();
        assert!(matches!(g.add_color_stop(1.5, "red"), Err(Error::IndexSize(_))));
        assert!(matches!(g.add_color_stop(f64::NAN, "red"), Err(Error::IndexSize(_))));
        assert!(matches!(g.add_color_stop(0.5, "nope"), Err(Error::InvalidColor(_))));
    }

    #[test]
    fn constructors_validate() {
        assert!(Gradient::linear(f64::NAN, 0.0, 1.0, 1.0).is_err());
        assert!(Gradient::radial(0.0, 0.0, -1.0, 0.0, 0.0, 1.0).is_err());
        assert!(Gradient::conic(0.0, f64::INFINITY, 0.0).is_err());
    }

    #[test]
    fn degenerate_gradients_paint_nothing() {
        let mut g = Gradient::linear(3.0, 3.0, 3.0, 3.0).unwrap();
        g.add_color_stop(0.0, "red").unwrap();
        g.add_color_stop(1.0, "blue").unwrap();
        assert!(g.shader(Transform::identity(), 1.0).is_none());
        let empty = Gradient::linear(0.0, 0.0, 1.0, 0.0).unwrap();
        assert!(empty.shader(Transform::identity(), 1.0).is_none());
    }
}
