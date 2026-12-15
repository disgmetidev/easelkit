use std::sync::{Arc, Mutex, MutexGuard};

use easelkit_core as core;
use napi::bindgen_prelude::*;
use napi_derive::napi;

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

#[napi(js_name = "NativeCanvas")]
pub struct NativeCanvas {
    shared: Arc<Shared>,
}

impl NativeCanvas {
    /// Copy of the current pixels, taken under the lock and released before drawing elsewhere.
    pub(crate) fn bitmap(&self) -> Result<core::Bitmap> {
        self.shared.try_with(|c| c.to_bitmap())
    }
}

#[napi]
impl NativeCanvas {
    /// `kind` is "image" (the default), "svg" or "pdf".
    #[napi(constructor)]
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

    #[napi(getter)]
    pub fn width(&self) -> Result<u32> {
        self.shared.with(|c| c.width())
    }

    #[napi(getter)]
    pub fn height(&self) -> Result<u32> {
        self.shared.with(|c| c.height())
    }

    #[napi(getter)]
    pub fn kind(&self) -> Result<String> {
        self.shared.with(|c| c.vector_kind().map_or("image", |k| k.name()).to_string())
    }

    #[napi(getter)]
    pub fn disposed(&self) -> bool {
        self.shared.lock().is_none()
    }

    #[napi]
    pub fn resize(&self, width: u32, height: u32) -> Result<()> {
        self.shared.try_with(|c| c.resize(width, height))
    }

    #[napi]
    pub fn dispose(&self) {
        *self.shared.lock() = None;
    }

    #[napi]
    pub fn create_context(&self) -> crate::context::NativeContext {
        crate::context::NativeContext::new(self.shared.clone())
    }

    #[napi]
    pub fn encode_sync(&self, format: String, quality: f64, compression: u32) -> Result<Buffer> {
        let format = image_format(&format, quality, compression).map_err(error::from_core)?;
        self.shared.try_with(|c| c.require_raster("encoding an image"))?;
        let snapshot = self.shared.with(|c| c.snapshot())?;
        snapshot.encode(format).map(Buffer::from).map_err(error::from_core)
    }

    /// The pixels are copied when this is called, so later drawing does not change the result.
    #[napi]
    pub fn encode(&self, format: String, quality: f64, compression: u32) -> Result<AsyncTask<EncodeTask>> {
        let format = image_format(&format, quality, compression).map_err(error::from_core)?;
        self.shared.try_with(|c| c.require_raster("encoding an image"))?;
        let snapshot = self.shared.with(|c| c.snapshot())?;
        Ok(AsyncTask::new(EncodeTask { snapshot, format }))
    }

    /// The SVG or PDF document for a vector canvas, written on the calling thread.
    #[napi]
    pub fn document_sync(&self, options: Option<PdfOptions>) -> Result<Buffer> {
        let doc = self.shared.try_with(|c| c.document())?;
        write_document(&doc, &options.unwrap_or_default().into_info()).map(Buffer::from).map_err(error::from_core)
    }

    /// Same as documentSync, written on the thread pool from a copy taken now.
    #[napi]
    pub fn document(&self, options: Option<PdfOptions>) -> Result<AsyncTask<DocumentTask>> {
        let doc = self.shared.try_with(|c| c.document())?;
        Ok(AsyncTask::new(DocumentTask { doc, info: options.unwrap_or_default().into_info() }))
    }
}

pub struct EncodeTask {
    snapshot: core::Snapshot,
    format: core::ImageFormat,
}

#[napi]
impl Task for EncodeTask {
    type Output = Vec<u8>;
    type JsValue = Buffer;

    // The JS layer reads the code back from the "[ERR_CODE] message" prefix.
    fn compute(&mut self) -> napi::Result<Self::Output> {
        self.snapshot
            .encode(self.format)
            .map_err(|e| napi::Error::new(napi::Status::GenericFailure, format!("[{}] {}", e.code(), e)))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> napi::Result<Self::JsValue> {
        Ok(output.into())
    }
}

/// PDF metadata. Dates are milliseconds since the Unix epoch, like Date.getTime().
#[napi(object)]
#[derive(Default)]
pub struct PdfOptions {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub creation_date: Option<f64>,
    pub mod_date: Option<f64>,
}

impl PdfOptions {
    fn into_info(self) -> core::PdfInfo {
        let seconds = |ms: Option<f64>| ms.filter(|v| v.is_finite()).map(|v| (v / 1000.0).floor() as i64);
        core::PdfInfo {
            title: self.title,
            author: self.author,
            subject: self.subject,
            keywords: self.keywords,
            creator: self.creator,
            created: seconds(self.creation_date),
            modified: seconds(self.mod_date),
        }
    }
}

fn write_document(doc: &core::Document, info: &core::PdfInfo) -> core::Result<Vec<u8>> {
    match doc.kind() {
        core::VectorKind::Svg => doc.to_svg(),
        core::VectorKind::Pdf => doc.to_pdf(info),
    }
}

pub struct DocumentTask {
    doc: core::Document,
    info: core::PdfInfo,
}

#[napi]
impl Task for DocumentTask {
    type Output = Vec<u8>;
    type JsValue = Buffer;

    fn compute(&mut self) -> napi::Result<Self::Output> {
        write_document(&self.doc, &self.info)
            .map_err(|e| napi::Error::new(napi::Status::GenericFailure, format!("[{}] {}", e.code(), e)))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> napi::Result<Self::JsValue> {
        Ok(output.into())
    }
}
