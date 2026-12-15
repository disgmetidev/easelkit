#![allow(clippy::too_many_arguments)]

mod blur;
mod canvas;
mod color;
mod composite;
mod encode;
mod error;
mod filter;
mod font;
mod fontspec;
mod image_data;
mod matrix;
mod path;
mod style;
mod svg;
mod vector;

pub use canvas::{Canvas, Direction, LineCap, LineJoin, MAX_AREA, MAX_SIDE, SmoothingQuality, TextAlign, TextBaseline, TextMetrics};
pub use color::Rgba;
pub use composite::CompositeOp;
pub use encode::{ImageFormat, Snapshot};
pub use error::{Error, Result};
pub use font::{FaceDescription, FaceOverrides, FontMetrics, Library as FontLibrary, Outline, PlacedGlyph, Shaped, TextStyle, library as fonts};
pub use fontspec::{FontSpec, FontStyle};
pub use image_data::Bitmap;
pub use matrix::Matrix;
pub use path::{Path, Point, Seg};
pub use style::{Gradient, GradientKind, Pattern, SharedGradient, Style};
pub use tiny_skia::FillRule;
pub use vector::{Document, PdfInfo, VectorKind};
