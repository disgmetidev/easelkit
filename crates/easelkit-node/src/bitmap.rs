use std::sync::Arc;

use easelkit_core as core;
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(js_name = "NativeBitmap")]
pub struct NativeBitmap {
    pub(crate) inner: Arc<core::Bitmap>,
}

#[napi]
impl NativeBitmap {
    #[napi(getter)]
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    #[napi(getter)]
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    /// Decodes on the thread pool. Errors carry their code as a "[ERR_CODE] message" prefix.
    #[napi]
    pub fn decode(data: Buffer) -> AsyncTask<DecodeTask> {
        AsyncTask::new(DecodeTask { data: data.to_vec() })
    }
}

pub struct DecodeTask {
    data: Vec<u8>,
}

#[napi]
impl Task for DecodeTask {
    type Output = core::Bitmap;
    type JsValue = NativeBitmap;

    fn compute(&mut self) -> napi::Result<Self::Output> {
        core::Bitmap::decode(&self.data)
            .map_err(|e| napi::Error::new(napi::Status::GenericFailure, format!("[{}] {}", e.code(), e)))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> napi::Result<Self::JsValue> {
        Ok(NativeBitmap { inner: Arc::new(output) })
    }
}
