use easelkit_core::{self as core, FaceOverrides};
use js_sys::{Array, Object, Reflect};
use wasm_bindgen::prelude::*;

use crate::error::{self, Result};

/// Registers every face in the font file. `family`, `weight` and `italic` override what the file declares.
#[wasm_bindgen(js_name = "registerFontData")]
pub fn register_font_data(data: Vec<u8>, family: Option<String>, weight: Option<u32>, italic: Option<bool>) -> Result<Vec<String>> {
    let overrides = FaceOverrides { family, weight: weight.map(|w| w.clamp(1, 1000) as u16), italic };
    core::fonts().register(data, &overrides).map_err(error::from_core)
}

#[wasm_bindgen(js_name = "clearFonts")]
pub fn clear_fonts() {
    core::fonts().clear();
}

#[wasm_bindgen(js_name = "hasFont")]
pub fn has_font(family: String) -> bool {
    core::fonts().has_family(&family)
}

/// Array of { family, faces: [{ weight, style, stretch }] }.
#[wasm_bindgen(js_name = "fontFamilies")]
pub fn font_families() -> Array {
    let set = |obj: &Object, key: &str, value: JsValue| {
        let _ = Reflect::set(obj, &key.into(), &value);
    };
    core::fonts()
        .families()
        .into_iter()
        .map(|(family, faces)| {
            let entry = Object::new();
            let list: Array = faces
                .into_iter()
                .map(|f| {
                    let face = Object::new();
                    set(&face, "weight", f.weight.into());
                    set(&face, "style", f.style.to_string().into());
                    set(&face, "stretch", (f.stretch as u32).into());
                    JsValue::from(face)
                })
                .collect();
            set(&entry, "family", family.into());
            set(&entry, "faces", list.into());
            JsValue::from(entry)
        })
        .collect()
}
