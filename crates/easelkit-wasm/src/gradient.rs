use std::sync::{Arc, Mutex};

use easelkit_core as core;
use wasm_bindgen::prelude::*;

use crate::error::{self, Result};

#[wasm_bindgen(js_name = "NativeGradient")]
pub struct NativeGradient {
    pub(crate) inner: core::SharedGradient,
}

#[wasm_bindgen]
impl NativeGradient {
    #[wasm_bindgen(js_name = "linear")]
    pub fn linear(x0: f64, y0: f64, x1: f64, y1: f64) -> Result<Self> {
        let g = core::Gradient::linear(x0, y0, x1, y1).map_err(error::from_core)?;
        Ok(NativeGradient { inner: Arc::new(Mutex::new(g)) })
    }

    #[wasm_bindgen(js_name = "radial")]
    pub fn radial(x0: f64, y0: f64, r0: f64, x1: f64, y1: f64, r1: f64) -> Result<Self> {
        let g = core::Gradient::radial(x0, y0, r0, x1, y1, r1).map_err(error::from_core)?;
        Ok(NativeGradient { inner: Arc::new(Mutex::new(g)) })
    }

    #[wasm_bindgen(js_name = "conic")]
    pub fn conic(angle: f64, x: f64, y: f64) -> Result<Self> {
        let g = core::Gradient::conic(angle, x, y).map_err(error::from_core)?;
        Ok(NativeGradient { inner: Arc::new(Mutex::new(g)) })
    }

    #[wasm_bindgen(js_name = "addColorStop")]
    pub fn add_color_stop(&self, offset: f64, color: String) -> Result<()> {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.add_color_stop(offset, &color).map_err(error::from_core)
    }
}
