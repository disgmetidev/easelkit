use std::io::Cursor;

use tiny_skia::{IntSize, Pixmap};

use crate::error::{Error, Result};

/// Decoded image, premultiplied RGBA8.
#[derive(Clone, Debug)]
pub struct Bitmap {
    pixmap: Pixmap,
}

pub(crate) const MAX_DECODE_SIDE: u32 = 32767;
pub(crate) const MAX_DECODE_BYTES: u64 = 1 << 30;

impl Bitmap {
    pub fn from_pixmap(pixmap: Pixmap) -> Bitmap {
        Bitmap { pixmap }
    }

    /// Decodes PNG, JPEG, GIF (first frame), WebP or SVG, detected from the content.
    pub fn decode(bytes: &[u8]) -> Result<Bitmap> {
        if crate::svg::looks_like_svg(bytes) {
            return crate::svg::rasterize(bytes);
        }
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_DECODE_SIDE);
        limits.max_image_height = Some(MAX_DECODE_SIDE);
        limits.max_alloc = Some(MAX_DECODE_BYTES);

        let mut reader = image::ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| Error::Decode(e.to_string()))?;
        reader.limits(limits);
        if reader.format().is_none() {
            return Err(Error::Decode("unrecognized image format (supported: PNG, JPEG, GIF, WebP, SVG)".into()));
        }
        let rgba = reader.decode().map_err(|e| Error::Decode(e.to_string()))?.into_rgba8();
        let (width, height) = rgba.dimensions();
        let mut data = rgba.into_raw();
        for px in data.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            if a != 255 {
                for c in &mut px[..3] {
                    *c = ((*c as u32 * a + 127) / 255) as u8;
                }
            }
        }
        let size = IntSize::from_wh(width, height).ok_or_else(|| Error::Decode("image has no pixels".into()))?;
        let pixmap = Pixmap::from_vec(data, size).ok_or_else(|| Error::Decode("invalid pixel buffer".into()))?;
        Ok(Bitmap { pixmap })
    }

    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }
}

/// Averages 2x2 blocks. Used to avoid aliasing when an image is drawn much smaller than its size.
pub(crate) fn halve(src: &Pixmap) -> Option<Pixmap> {
    let (w, h) = (src.width(), src.height());
    let (nw, nh) = (w.div_ceil(2), h.div_ceil(2));
    let mut out = Pixmap::new(nw, nh)?;
    let data = src.data();
    let dst = out.data_mut();
    for y in 0..nh {
        for x in 0..nw {
            let mut sum = [0u32; 4];
            for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let sx = (x * 2 + dx).min(w - 1);
                let sy = (y * 2 + dy).min(h - 1);
                let i = ((sy * w + sx) * 4) as usize;
                for c in 0..4 {
                    sum[c] += data[i + c] as u32;
                }
            }
            let o = ((y * nw + x) * 4) as usize;
            for c in 0..4 {
                dst[o + c] = ((sum[c] + 2) / 4) as u8;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png(rgba: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, 1, 1);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(&rgba).unwrap();
        w.finish().unwrap();
        out
    }

    #[test]
    fn decodes_and_premultiplies() {
        let b = Bitmap::decode(&tiny_png([200, 100, 50, 128])).unwrap();
        assert_eq!((b.width(), b.height()), (1, 1));
        assert_eq!(b.pixmap().data(), &[100, 50, 25, 128]);
    }

    #[test]
    fn rejects_garbage_and_truncated_data() {
        assert!(matches!(Bitmap::decode(b"hello world"), Err(Error::Decode(_))));
        assert!(matches!(Bitmap::decode(&[]), Err(Error::Decode(_))));
        let png = tiny_png([1, 2, 3, 255]);
        assert!(matches!(Bitmap::decode(&png[..png.len() / 2]), Err(Error::Decode(_))));
    }

    #[test]
    fn halve_averages_blocks() {
        let mut p = Pixmap::new(2, 2).unwrap();
        p.data_mut().copy_from_slice(&[0, 0, 0, 255, 100, 0, 0, 255, 100, 0, 0, 255, 200, 0, 0, 255]);
        let h = halve(&p).unwrap();
        assert_eq!((h.width(), h.height()), (1, 1));
        assert_eq!(h.data(), &[100, 0, 0, 255]);
    }

    #[test]
    fn halve_handles_odd_sizes() {
        let p = Pixmap::new(3, 5).unwrap();
        let h = halve(&p).unwrap();
        assert_eq!((h.width(), h.height()), (2, 3));
    }
}
