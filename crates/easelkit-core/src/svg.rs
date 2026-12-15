use tiny_skia::{Pixmap, Transform};
use usvg::fontdb;

use crate::error::{Error, Result};
use crate::font::{ExportedFace, library};
use crate::image_data::{Bitmap, MAX_DECODE_BYTES, MAX_DECODE_SIDE};

/// True when the data starts like an XML document that contains an svg element.
pub fn looks_like_svg(bytes: &[u8]) -> bool {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let start = bytes.iter().position(|b| !b.is_ascii_whitespace());
    if start.map(|i| bytes[i]) != Some(b'<') {
        return false;
    }
    let head = &bytes[..bytes.len().min(4096)];
    head.windows(4).any(|w| w == b"<svg")
}

/// Rasterizes an SVG document at its natural size. Only data URIs inside the document are
/// followed; files and URLs it references are not loaded. Text uses the registered fonts.
pub fn rasterize(bytes: &[u8]) -> Result<Bitmap> {
    let options = usvg::Options::default();
    let fonts = if contains(bytes, b"<text") { Some(font_database()) } else { None };
    let font_resolver = usvg::FontdbResolver::new(move || fonts.unwrap_or_default());
    let mut resolvers = usvg::Resolvers { font: &font_resolver, ..usvg::Resolvers::default() };
    resolvers.image_href.resolve_string = Box::new(|_, _, _| None);

    let tree = usvg::Tree::from_data(bytes, &options, &resolvers).map_err(|e| Error::Decode(format!("invalid SVG: {e}")))?;
    let size = tree.size();
    let (width, height) = (size.width().ceil(), size.height().ceil());
    if !(width >= 1.0 && height >= 1.0) {
        return Err(Error::Decode("the SVG has no size".into()));
    }
    if width > MAX_DECODE_SIDE as f32 || height > MAX_DECODE_SIDE as f32 || width as u64 * height as u64 * 4 > MAX_DECODE_BYTES {
        return Err(Error::Decode(format!("the SVG is too large ({width}x{height})")));
    }
    let mut pixmap = Pixmap::new(width as u32, height as u32).ok_or_else(|| Error::Decode("cannot allocate the SVG surface".into()))?;
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(Bitmap::from_pixmap(pixmap))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn font_database() -> fontdb::Database {
    let mut db = fontdb::Database::new();
    for face in library().export_faces() {
        db.push_face_info(face_info(face));
    }
    db
}

fn face_info(face: ExportedFace) -> fontdb::FaceInfo {
    let style = match face.style {
        "italic" => fontdb::Style::Italic,
        "oblique" => fontdb::Style::Oblique,
        _ => fontdb::Style::Normal,
    };
    let stretch = match face.stretch {
        1 => fontdb::Stretch::UltraCondensed,
        2 => fontdb::Stretch::ExtraCondensed,
        3 => fontdb::Stretch::Condensed,
        4 => fontdb::Stretch::SemiCondensed,
        6 => fontdb::Stretch::SemiExpanded,
        7 => fontdb::Stretch::Expanded,
        8 => fontdb::Stretch::ExtraExpanded,
        9 => fontdb::Stretch::UltraExpanded,
        _ => fontdb::Stretch::Normal,
    };
    fontdb::FaceInfo {
        id: fontdb::ID::dummy(),
        source: fontdb::Source::Binary(face.data),
        index: face.index,
        families: face.families.into_iter().map(|name| (name, fontdb::Language::English_UnitedStates)).collect(),
        post_script_name: face.post_script_name,
        style,
        weight: fontdb::Weight(face.weight),
        stretch,
        monospaced: face.monospaced,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED_SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="3"><rect width="2" height="3" fill="#ff0000"/></svg>"##;

    fn px(b: &Bitmap, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * b.width() + x) * 4) as usize;
        b.pixmap().data()[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn detects_svg_documents() {
        assert!(looks_like_svg(RED_SQUARE.as_bytes()));
        assert!(looks_like_svg(b"\xEF\xBB\xBF  \n<?xml version=\"1.0\"?><svg/>"));
        assert!(!looks_like_svg(b"\x89PNG\r\n"));
        assert!(!looks_like_svg(b"<html></html>"));
        assert!(!looks_like_svg(b""));
    }

    #[test]
    fn renders_at_natural_size() {
        let b = rasterize(RED_SQUARE.as_bytes()).unwrap();
        assert_eq!((b.width(), b.height()), (4, 3));
        assert_eq!(px(&b, 0, 0), [255, 0, 0, 255]);
        assert_eq!(px(&b, 3, 0)[3], 0);
    }

    #[test]
    fn decode_routes_svg() {
        let b = Bitmap::decode(RED_SQUARE.as_bytes()).unwrap();
        assert_eq!((b.width(), b.height()), (4, 3));
    }

    #[test]
    fn rejects_malformed_and_empty_documents() {
        assert!(matches!(rasterize(b"<svg"), Err(Error::Decode(_))));
        assert!(matches!(rasterize(b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"0\" height=\"5\"/>"), Err(Error::Decode(_))));
    }

    #[test]
    fn huge_documents_are_rejected() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="100000"/>"#;
        assert!(matches!(rasterize(svg.as_bytes()), Err(Error::Decode(_))));
    }

    #[test]
    fn local_files_are_not_loaded() {
        let dir = std::env::temp_dir().join(format!("easelkit-svg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("dot.png");
        let mut png_bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut png_bytes, 1, 1);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&[0, 0, 255, 255]).unwrap();
        std::fs::write(&file, png_bytes).unwrap();

        let href = file.to_string_lossy().replace('\\', "/");
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="2" height="2"><image xlink:href="{href}" width="2" height="2"/></svg>"#
        );
        let b = rasterize(svg.as_bytes()).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(px(&b, 1, 1)[3], 0);
    }

    #[test]
    fn embedded_data_uris_are_loaded() {
        let mut png_bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut png_bytes, 1, 1);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&[0, 0, 255, 255]).unwrap();
        let b64 = encode_base64(&png_bytes);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="2" height="2"><image xlink:href="data:image/png;base64,{b64}" width="2" height="2"/></svg>"#
        );
        let b = rasterize(svg.as_bytes()).unwrap();
        assert_eq!(px(&b, 1, 1), [0, 0, 255, 255]);
    }

    fn encode_base64(data: &[u8]) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in data.chunks(3) {
            let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (*b as u32) << (16 - 8 * i));
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }
}
