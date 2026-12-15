use std::sync::Arc;

use easelkit_core as core;
use wasm_bindgen::prelude::*;


#[wasm_bindgen(js_name = "NativeBitmap")]
pub struct NativeBitmap {
    pub(crate) inner: Arc<core::Bitmap>,
}

#[wasm_bindgen]
impl NativeBitmap {
    #[wasm_bindgen(getter, js_name = "width")]
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    #[wasm_bindgen(getter, js_name = "height")]
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    /// Decodes on the calling thread; there are no threads to hand the work to in the browser build.
    /// The error message carries the code as a "[ERR_CODE] message" prefix, as the Node binding does.
    #[wasm_bindgen(js_name = "decode")]
    pub async fn decode(data: Vec<u8>) -> std::result::Result<NativeBitmap, JsValue> {
        core::Bitmap::decode(&data)
            .map(|bitmap| NativeBitmap { inner: Arc::new(bitmap) })
            .map_err(|e| js_sys::Error::new(&format!("[{}] {}", e.code(), e)).into())
    }
}

