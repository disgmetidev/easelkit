use easelkit_core as core;

/// Error status that napi exposes as the `code` property of the thrown JS error.
#[derive(Clone, Copy, Debug)]
pub struct Code(pub &'static str);

impl AsRef<str> for Code {
    fn as_ref(&self) -> &str {
        self.0
    }
}

pub type Error = napi::Error<Code>;
pub type Result<T> = std::result::Result<T, Error>;

pub fn from_core(e: core::Error) -> Error {
    Error::new(Code(e.code()), e)
}

pub fn disposed() -> Error {
    Error::new(Code("ERR_CANVAS_DISPOSED"), "the canvas was disposed and can no longer be used")
}
