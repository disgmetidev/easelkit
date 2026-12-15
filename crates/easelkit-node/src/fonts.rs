use std::path::Path;

use easelkit_core::{self as core, FaceOverrides};
use napi::bindgen_prelude::*;
use napi_derive::napi;

use crate::error::{self, Result};

#[napi(object)]
pub struct FontFaceInfo {
    pub weight: u32,
    pub style: String,
    pub stretch: u32,
}

#[napi(object)]
pub struct FontFamilyInfo {
    pub family: String,
    pub faces: Vec<FontFaceInfo>,
}

/// Registers every face in the font file. `family`, `weight` and `italic` override what the file declares.
#[napi]
pub fn register_font_data(data: Buffer, family: Option<String>, weight: Option<u32>, italic: Option<bool>) -> Result<Vec<String>> {
    let overrides = FaceOverrides { family, weight: weight.map(|w| w.clamp(1, 1000) as u16), italic };
    core::fonts().register(data.to_vec(), &overrides).map_err(error::from_core)
}

#[napi]
pub fn load_fonts_dir(path: String) -> u32 {
    core::fonts().load_dir(Path::new(&path)) as u32
}

#[napi]
pub fn load_system_fonts() -> u32 {
    core::fonts().load_system_fonts() as u32
}

#[napi]
pub fn clear_fonts() {
    core::fonts().clear();
}

#[napi]
pub fn has_font(family: String) -> bool {
    core::fonts().has_family(&family)
}

#[napi]
pub fn font_families() -> Vec<FontFamilyInfo> {
    core::fonts()
        .families()
        .into_iter()
        .map(|(family, faces)| FontFamilyInfo {
            family,
            faces: faces
                .into_iter()
                .map(|f| FontFaceInfo { weight: f.weight as u32, style: f.style.to_string(), stretch: f.stretch as u32 })
                .collect(),
        })
        .collect()
}
