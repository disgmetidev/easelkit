use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum Error {
    #[error("canvas size {width}x{height} is out of range (max side {max_side}, max area {max_area})")]
    InvalidSize {
        width: u32,
        height: u32,
        max_side: u32,
        max_area: u64,
    },
    #[error("cannot encode a canvas with zero width or height")]
    EmptyCanvas,
    #[error("invalid color: {0:?}")]
    InvalidColor(String),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("value is outside the allowed range: {0}")]
    IndexSize(String),
    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("encoding failed: {0}")]
    Encode(String),
    #[error("cannot decode image: {0}")]
    Decode(String),
    #[error("cannot load font: {0}")]
    FontLoad(String),
    #[error("no fonts are registered; register one with registerFont/GlobalFonts or load system fonts")]
    NoFonts,
    #[error("not implemented: {0}")]
    NotImplemented(String),
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::InvalidSize { .. } => "ERR_INVALID_SIZE",
            Error::EmptyCanvas => "ERR_EMPTY_CANVAS",
            Error::InvalidColor(_) => "ERR_INVALID_COLOR",
            Error::InvalidArgument(_) => "ERR_INVALID_ARGUMENT",
            Error::IndexSize(_) => "ERR_INDEX_SIZE",
            Error::UnsupportedFormat(_) => "ERR_UNSUPPORTED_FORMAT",
            Error::Encode(_) => "ERR_ENCODE",
            Error::Decode(_) => "ERR_IMAGE_DECODE",
            Error::FontLoad(_) => "ERR_FONT_LOAD",
            Error::NoFonts => "ERR_NO_FONTS",
            Error::NotImplemented(_) => "ERR_NOT_IMPLEMENTED",
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
