use std::sync::Mutex;

use easelkit_core::{Matrix, Path};
use wasm_bindgen::prelude::*;

use crate::error::{self, Result};

#[wasm_bindgen(js_name = "NativePath")]
pub struct NativePath {
    pub(crate) inner: Mutex<Path>,
}

impl NativePath {
    pub(crate) fn snapshot(&self) -> Path {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn with<T>(&self, f: impl FnOnce(&mut Path) -> T) -> T {
        f(&mut self.inner.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

const ID: Matrix = Matrix::IDENTITY;

#[wasm_bindgen]
impl NativePath {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        NativePath { inner: Mutex::new(Path::new()) }
    }

    #[wasm_bindgen(js_name = "fromSvg")]
    pub fn from_svg(data: String) -> Self {
        NativePath { inner: Mutex::new(Path::from_svg(&data)) }
    }

    #[wasm_bindgen(js_name = "fromPath")]
    pub fn from_path(other: &NativePath) -> Self {
        NativePath { inner: Mutex::new(other.snapshot()) }
    }

    /// Appends `other` mapped through the matrix. A non-finite matrix does nothing.
    #[wasm_bindgen(js_name = "addPath")]
    #[allow(clippy::too_many_arguments)]
    pub fn add_path(&self, other: &NativePath, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        let m = Matrix::new(a, b, c, d, e, f);
        if !m.is_finite() {
            return;
        }
        let moved = other.snapshot().transformed(&m);
        self.with(|p| p.append(&moved));
    }

    #[wasm_bindgen(js_name = "closePath")]
    pub fn close_path(&self) {
        self.with(|p| p.close());
    }

    #[wasm_bindgen(js_name = "moveTo")]
    pub fn move_to(&self, x: f64, y: f64) {
        self.with(|p| p.move_to(&ID, x, y));
    }

    #[wasm_bindgen(js_name = "lineTo")]
    pub fn line_to(&self, x: f64, y: f64) {
        self.with(|p| p.line_to(&ID, x, y));
    }

    #[wasm_bindgen(js_name = "quadraticCurveTo")]
    pub fn quadratic_curve_to(&self, cx: f64, cy: f64, x: f64, y: f64) {
        self.with(|p| p.quad_to(&ID, cx, cy, x, y));
    }

    #[wasm_bindgen(js_name = "bezierCurveTo")]
    pub fn bezier_curve_to(&self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        self.with(|p| p.cubic_to(&ID, c1x, c1y, c2x, c2y, x, y));
    }

    #[wasm_bindgen(js_name = "arc")]
    pub fn arc(&self, x: f64, y: f64, r: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.with(|p| p.arc(&ID, x, y, r, start, end, ccw)).map_err(error::from_core)
    }

    #[wasm_bindgen(js_name = "arcTo")]
    pub fn arc_to(&self, x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Result<()> {
        self.with(|p| p.arc_to(&ID, x1, y1, x2, y2, r)).map_err(error::from_core)
    }

    #[wasm_bindgen(js_name = "ellipse")]
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, start: f64, end: f64, ccw: bool) -> Result<()> {
        self.with(|p| p.ellipse(&ID, x, y, rx, ry, rot, start, end, ccw)).map_err(error::from_core)
    }

    #[wasm_bindgen(js_name = "rect")]
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.with(|p| p.rect(&ID, x, y, w, h));
    }

    #[wasm_bindgen(js_name = "roundRect")]
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64, radii: Vec<f64>) -> Result<()> {
        let r: [f64; 4] = radii
            .try_into()
            .map_err(|_| error::Error::make(error::Code("ERR_INVALID_ARGUMENT"), "roundRect needs four radii"))?;
        self.with(|p| p.round_rect(&ID, x, y, w, h, r)).map_err(error::from_core)
    }
}
