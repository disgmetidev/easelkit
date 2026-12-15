use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageFormat {
    /// compression is 0 (store) to 9 (smallest).
    Png { compression: u8 },
    /// quality is 1 to 100.
    Jpeg { quality: u8 },
    /// Premultiplied RGBA, 8 bits per channel, as stored in memory.
    Raw,
}

/// Copy of the canvas pixels, premultiplied RGBA8. Safe to move to another thread.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Snapshot {
    pub fn encode(&self, format: ImageFormat) -> Result<Vec<u8>> {
        if self.width == 0 || self.height == 0 {
            return Err(Error::EmptyCanvas);
        }
        match format {
            ImageFormat::Png { compression } => self.png(compression),
            ImageFormat::Jpeg { quality } => self.jpeg(quality),
            ImageFormat::Raw => Ok(self.data.clone()),
        }
    }

    pub fn to_rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len());
        for px in self.data.as_chunks::<4>().0 {
            let a = px[3] as u32;
            if a == 0 || a == 255 {
                out.extend_from_slice(if a == 0 { &[0, 0, 0, 0] } else { px });
            } else {
                // round(c * 255 / a) with integer arithmetic
                let un = |c: u8| (((c as u32 * 255) + a / 2) / a).min(255) as u8;
                out.extend_from_slice(&[un(px[0]), un(px[1]), un(px[2]), px[3]]);
            }
        }
        out
    }

    fn png(&self, level: u8) -> Result<Vec<u8>> {
        let compression = match level {
            0 => png::Compression::NoCompression,
            1..=3 => png::Compression::Fast,
            4..=6 => png::Compression::Balanced,
            _ => png::Compression::High,
        };
        let rgba = self.to_rgba();
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(compression);
        let mut writer = encoder.write_header().map_err(|e| Error::Encode(e.to_string()))?;
        writer.write_image_data(&rgba).map_err(|e| Error::Encode(e.to_string()))?;
        writer.finish().map_err(|e| Error::Encode(e.to_string()))?;
        Ok(out)
    }

    // JPEG has no alpha. Compositing over black needs no division: the premultiplied
    // color channels already equal color * alpha.
    fn jpeg(&self, quality: u8) -> Result<Vec<u8>> {
        let (w, h) = match (u16::try_from(self.width), u16::try_from(self.height)) {
            (Ok(w), Ok(h)) => (w, h),
            _ => return Err(Error::Encode("JPEG supports at most 65535 pixels per side".into())),
        };
        let rgb: Vec<u8> = self.data.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let mut out = Vec::new();
        let encoder = jpeg_encoder::Encoder::new(&mut out, quality.clamp(1, 100));
        encoder.encode(&rgb, w, h, jpeg_encoder::ColorType::Rgb).map_err(|e| Error::Encode(e.to_string()))?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(data: Vec<u8>, width: u32, height: u32) -> Snapshot {
        Snapshot { width, height, data }
    }

    #[test]
    fn unpremultiply_rounds() {
        let s = snap(vec![128, 0, 0, 128, 0, 0, 0, 0, 10, 20, 30, 255], 3, 1);
        assert_eq!(s.to_rgba(), vec![255, 0, 0, 128, 0, 0, 0, 0, 10, 20, 30, 255]);
    }

    #[test]
    fn png_has_signature_and_roundtrips() {
        let s = snap(vec![255, 0, 0, 255, 0, 255, 0, 255], 2, 1);
        let bytes = s.encode(ImageFormat::Png { compression: 6 }).unwrap();
        assert_eq!(&bytes[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut buf).unwrap();
        assert_eq!(buf, vec![255, 0, 0, 255, 0, 255, 0, 255]);
    }

    #[test]
    fn jpeg_has_soi_marker() {
        let s = snap([255, 0, 0, 255].repeat(16 * 16), 16, 16);
        let bytes = s.encode(ImageFormat::Jpeg { quality: 80 }).unwrap();
        assert_eq!(&bytes[..2], &[0xff, 0xd8]);
    }

    #[test]
    fn empty_canvas_cannot_be_encoded() {
        let s = snap(Vec::new(), 0, 5);
        assert_eq!(s.encode(ImageFormat::Raw), Err(Error::EmptyCanvas));
    }

    #[test]
    fn raw_returns_stored_bytes() {
        let s = snap(vec![1, 2, 3, 4], 1, 1);
        assert_eq!(s.encode(ImageFormat::Raw).unwrap(), vec![1, 2, 3, 4]);
    }
}
