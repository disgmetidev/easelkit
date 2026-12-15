use std::sync::Arc;

use easelkit_core as core;
use wasm_bindgen::prelude::*;

use crate::bitmap::NativeBitmap;
use crate::canvas::NativeCanvas;
use crate::error::{self, Result};

#[wasm_bindgen(js_name = "NativePattern")]
pub struct NativePattern {
    pub(crate) inner: Arc<core::Pattern>,
}

#[wasm_bindgen]
impl NativePattern {
    #[wasm_bindgen(js_name = "fromBitmap")]
    pub fn from_bitmap(bitmap: &NativeBitmap, repetition: String) -> Result<Self> {
        let p = core::Pattern::new(bitmap.inner.clone(), &repetition).map_err(error::from_core)?;
        Ok(NativePattern { inner: Arc::new(p) })
    }

    /// The canvas is copied, so later drawing on it does not change the pattern.
    #[wasm_bindgen(js_name = "fromCanvas")]
    pub fn from_canvas(canvas: &NativeCanvas, repetition: String) -> Result<Self> {
        let bitmap = canvas.bitmap()?;
        let p = core::Pattern::new(Arc::new(bitmap), &repetition).map_err(error::from_core)?;
        Ok(NativePattern { inner: Arc::new(p) })
    }

    #[wasm_bindgen(js_name = "setTransform")]
    pub fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        let m = core::Matrix::new(a, b, c, d, e, f);
        if m.is_finite() {
            self.inner.set_transform(m);
        }
    }
}
