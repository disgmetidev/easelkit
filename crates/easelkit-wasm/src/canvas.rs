use std::sync::{Arc, Mutex, MutexGuard};

use easelkit_core as core;
use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::prelude::*;

use crate::error::{self, Result};

/// Canvas storage shared between the canvas object and its contexts.
/// None means the canvas was disposed.
pub struct Shared(Mutex<Option<core::Canvas>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Option<core::Canvas>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn with<T>(&self, f: impl FnOnce(&mut core::Canvas) -> T) -> Result<T> {
        match self.lock().as_mut() {
            Some(canvas) => Ok(f(canvas)),
            None => Err(error::disposed()),
        }
    }

    pub fn try_with<T>(&self, f: impl FnOnce(&mut core::Canvas) -> core::Result<T>) -> Result<T> {
        self.with(f)?.map_err(error::from_core)
    }
}

fn image_format(format: &str, quality: f64, compression: u32) -> core::Result<core::ImageFormat> {
    match format {
        "png" => Ok(core::ImageFormat::Png { compression: compression.min(9) as u8 }),
        "jpeg" => Ok(core::ImageFormat::Jpeg { quality: (quality * 100.0).round().clamp(1.0, 100.0) as u8 }),
        "raw" => Ok(core::ImageFormat::Raw),
        other => Err(core::Error::UnsupportedFormat(other.to_string())),
    }
}

#[wasm_bindgen(js_name = "NativeCanvas")]
pub struct NativeCanvas {
    shared: Arc<Shared>,
}

impl NativeCanvas {
    /// Copy of the current pixels, taken under the lock and released before drawing elsewhere.
    pub(crate) fn bitmap(&self) -> Result<core::Bitmap> {
        self.shared.try_with(|c| c.to_bitmap())
    }
}

#[wasm_bindgen]
impl NativeCanvas {
    /// `kind` is "image" (the default), "svg" or "pdf".
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32, kind: Option<String>) -> Result<Self> {
        let canvas = match kind.as_deref() {
            None | Some("image") => core::Canvas::new(width, height),
            Some("svg") => core::Canvas::new_vector(width, height, core::VectorKind::Svg),
            Some("pdf") => core::Canvas::new_vector(width, height, core::VectorKind::Pdf),
            Some(other) => Err(core::Error::InvalidArgument(format!("unknown canvas type {other:?}"))),
        }
        .map_err(error::from_core)?;
        Ok(NativeCanvas { shared: Arc::new(Shared(Mutex::new(Some(canvas)))) })
    }

    #[wasm_bindgen(getter, js_name = "width")]
    pub fn width(&self) -> Result<u32> {
        self.shared.with(|c| c.width())
    }

    #[wasm_bindgen(getter, js_name = "height")]
    pub fn height(&self) -> Result<u32> {
        self.shared.with(|c| c.height())
    }

    #[wasm_bindgen(getter, js_name = "kind")]
    pub fn kind(&self) -> Result<String> {
        self.shared.with(|c| c.vector_kind().map_or("image", |k| k.name()).to_string())
    }

    #[wasm_bindgen(getter, js_name = "disposed")]
    pub fn disposed(&self) -> bool {
        self.shared.lock().is_none()
    }

    #[wasm_bindgen(js_name = "resize")]
    pub fn resize(&self, width: u32, height: u32) -> Result<()> {
        self.shared.try_with(|c| c.resize(width, height))
    }

    #[wasm_bindgen(js_name = "dispose")]
    pub fn dispose(&self) {
        *self.shared.lock() = None;
    }

    #[wasm_bindgen(js_name = "createContext")]
    pub fn create_context(&self) -> crate::context::NativeContext {
        crate::context::NativeContext::new(self.shared.clone())
    }

    #[wasm_bindgen(js_name = "encodeSync")]
    pub fn encode_sync(&self, format: String, quality: f64, compression: u32) -> Result<Uint8Array> {
        let format = image_format(&format, quality, compression).map_err(error::from_core)?;
        self.shared.try_with(|c| c.require_raster("encoding an image"))?;
        let snapshot = self.shared.with(|c| c.snapshot())?;
        snapshot.encode(format).map(|bytes| Uint8Array::from(bytes.as_slice())).map_err(error::from_core)
    }

    /// The pixels are copied when this is called, so later drawing does not change the result.
    /// Runs on the calling thread but still returns a promise, to match the Node binding.
    #[wasm_bindgen(js_name = "encode")]
    pub async fn encode(&self, format: String, quality: f64, compression: u32) -> Result<Uint8Array> {
        let format = image_format(&format, quality, compression).map_err(error::from_core)?;
        self.shared.try_with(|c| c.require_raster("encoding an image"))?;
        let snapshot = self.shared.with(|c| c.snapshot())?;
        snapshot
            .encode(format)
            .map(|bytes| Uint8Array::from(bytes.as_slice()))
            .map_err(|e| js_sys::Error::new(&format!("[{}] {}", e.code(), e)).into())
    }

    #[wasm_bindgen(js_name = "documentSync")]
    pub fn document_sync(&self, options: JsValue) -> Result<Uint8Array> {
        let doc = self.shared.try_with(|c| c.document())?;
        write_document(&doc, &pdf_info(&options)).map(|bytes| Uint8Array::from(bytes.as_slice())).map_err(error::from_core)
    }

    #[wasm_bindgen(js_name = "document")]
    pub async fn document(&self, options: JsValue) -> Result<Uint8Array> {
        let doc = self.shared.try_with(|c| c.document())?;
        write_document(&doc, &pdf_info(&options))
            .map(|bytes| Uint8Array::from(bytes.as_slice()))
            .map_err(|e| js_sys::Error::new(&format!("[{}] {}", e.code(), e)).into())
    }
}

/// Reads the PDF options object. Dates are milliseconds since the Unix epoch.
fn pdf_info(options: &JsValue) -> core::PdfInfo {
    let text = |key: &str| Reflect::get(options, &key.into()).ok().and_then(|v| v.as_string());
    let seconds = |key: &str| {
        Reflect::get(options, &key.into())
            .ok()
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite())
            .map(|ms| (ms / 1000.0).floor() as i64)
    };
    core::PdfInfo {
        title: text("title"),
        author: text("author"),
        subject: text("subject"),
        keywords: text("keywords"),
        creator: text("creator"),
        created: seconds("creationDate"),
        modified: seconds("modDate"),
    }
}

fn write_document(doc: &core::Document, info: &core::PdfInfo) -> core::Result<Vec<u8>> {
    match doc.kind() {
        core::VectorKind::Svg => doc.to_svg(),
        core::VectorKind::Pdf => doc.to_pdf(info),
    }
}
