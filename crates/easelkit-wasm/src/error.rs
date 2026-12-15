use std::fmt::Display;

use easelkit_core as core;
use wasm_bindgen::prelude::*;

/// Value of the `code` property on the thrown JS error.
pub struct Code(pub &'static str);

/// Namespace for building JS errors; the Rust side only ever passes `JsValue` around.
pub struct Error;

pub type Result<T> = std::result::Result<T, JsValue>;

impl Error {
    pub fn make(code: Code, message: impl Display) -> JsValue {
        let err = js_sys::Error::new(&message.to_string());
        let _ = js_sys::Reflect::set(&err, &"code".into(), &code.0.into());
        err.into()
    }
}

pub fn from_core(e: core::Error) -> JsValue {
    Error::make(Code(e.code()), e)
}

pub fn disposed() -> JsValue {
    Error::make(Code("ERR_CANVAS_DISPOSED"), "the canvas was disposed and can no longer be used")
}
