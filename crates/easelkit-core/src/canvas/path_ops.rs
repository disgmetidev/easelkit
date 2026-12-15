use tiny_skia::FillRule;

use super::Canvas;
use crate::path::Path;

impl Canvas {
    /// Fills a path given in user space, such as a Path2D.
    pub fn fill_path(&mut self, path: &Path, rule: FillRule) {
        let device = path.transformed(&self.state.ctm);
        self.fill_device_path(&device, rule);
    }

    pub fn stroke_path(&mut self, path: &Path) {
        let device = path.transformed(&self.state.ctm);
        self.stroke_device_path(&device);
    }

    pub fn clip_path(&mut self, path: &Path, rule: FillRule) {
        let device = path.transformed(&self.state.ctm);
        self.clip_device_path(&device, rule);
    }

    /// The point is in canvas pixels and is not affected by the current transform.
    pub fn is_point_in_current_path(&self, x: f64, y: f64, rule: FillRule) -> bool {
        self.path.contains(x, y, rule)
    }

    pub fn is_point_in_path(&self, path: &Path, x: f64, y: f64, rule: FillRule) -> bool {
        path.transformed(&self.state.ctm).contains(x, y, rule)
    }

    pub fn is_point_in_current_stroke(&self, x: f64, y: f64) -> bool {
        self.stroke_contains(&self.path, x, y)
    }

    pub fn is_point_in_stroke(&self, path: &Path, x: f64, y: f64) -> bool {
        self.stroke_contains(&path.transformed(&self.state.ctm), x, y)
    }

    // `device` is in device space; the outline is built in user space so the line width follows the transform.
    fn stroke_contains(&self, device: &Path, x: f64, y: f64) -> bool {
        let ctm = self.state.ctm;
        let Some(inv) = ctm.invert() else { return false };
        let Some(skia) = device.transformed(&inv).to_skia() else { return false };
        let Some(outline) = skia.stroke(&self.skia_stroke(), 1.0) else { return false };
        Path::from_skia(&outline).transformed(&ctm).contains(x, y, FillRule::Winding)
    }
}
