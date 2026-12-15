use super::Canvas;
use crate::error::{Error, Result};

const MAX_IMAGE_DATA_BYTES: u64 = 1 << 30;

fn unpremultiply(c: u8, a: u8) -> u8 {
    ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8
}

fn premultiply(c: u8, a: u8) -> u8 {
    ((c as u32 * a as u32 + 127) / 255) as u8
}

impl Canvas {
    /// Returns the pixels of the rectangle as non-premultiplied RGBA. Parts outside the canvas
    /// are transparent black. Offsets and sizes are in device pixels.
    pub fn get_image_data(&self, sx: i32, sy: i32, sw: i32, sh: i32) -> Result<Vec<u8>> {
        self.require_raster("getImageData")?;
        if sw == 0 || sh == 0 {
            return Err(Error::IndexSize("getImageData needs a non-zero width and height".into()));
        }
        // A negative size selects the rectangle that ends at the given corner.
        let (x, w) = if sw < 0 { (sx.saturating_add(sw), sw.unsigned_abs()) } else { (sx, sw as u32) };
        let (y, h) = if sh < 0 { (sy.saturating_add(sh), sh.unsigned_abs()) } else { (sy, sh as u32) };
        if w as u64 * h as u64 * 4 > MAX_IMAGE_DATA_BYTES {
            return Err(Error::IndexSize(format!("getImageData region {w}x{h} is too large")));
        }
        let mut out = vec![0u8; w as usize * h as usize * 4];
        let Some(pixmap) = self.pixmap.as_ref() else { return Ok(out) };
        let (cw, ch) = (pixmap.width() as i64, pixmap.height() as i64);
        let data = pixmap.data();
        for row in 0..h as i64 {
            let py = y as i64 + row;
            if py < 0 || py >= ch {
                continue;
            }
            let from = (-(x as i64)).max(0);
            let to = (cw - x as i64).min(w as i64);
            for col in from..to {
                let i = ((py * cw + x as i64 + col) * 4) as usize;
                let o = ((row * w as i64 + col) * 4) as usize;
                let a = data[i + 3];
                if a == 255 {
                    out[o..o + 4].copy_from_slice(&data[i..i + 4]);
                } else if a != 0 {
                    for k in 0..3 {
                        out[o + k] = unpremultiply(data[i + k], a);
                    }
                    out[o + 3] = a;
                }
            }
        }
        Ok(out)
    }

    /// Replaces canvas pixels with the given non-premultiplied RGBA data. The transform, clip,
    /// alpha, shadow and composite operator do not apply. `dirty` is (x, y, w, h) inside the data.
    pub fn put_image_data(&mut self, data: &[u8], width: u32, height: u32, dx: i32, dy: i32, dirty: Option<(i32, i32, i32, i32)>) {
        if data.len() as u64 != width as u64 * height as u64 * 4 {
            return;
        }
        let (mut rx, mut ry, mut rw, mut rh) = dirty.unwrap_or((0, 0, width as i32, height as i32));
        if rw < 0 {
            rx = rx.saturating_add(rw);
            rw = rw.saturating_abs();
        }
        if rh < 0 {
            ry = ry.saturating_add(rh);
            rh = rh.saturating_abs();
        }
        let x0 = rx.max(0) as i64;
        let y0 = ry.max(0) as i64;
        let x1 = (rx as i64 + rw as i64).min(width as i64);
        let y1 = (ry as i64 + rh as i64).min(height as i64);
        let Some(pixmap) = self.pixmap.as_mut() else { return };
        let (cw, ch) = (pixmap.width() as i64, pixmap.height() as i64);
        let target = pixmap.data_mut();
        for row in y0..y1 {
            let ty = row + dy as i64;
            if ty < 0 || ty >= ch {
                continue;
            }
            for col in x0..x1 {
                let tx = col + dx as i64;
                if tx < 0 || tx >= cw {
                    continue;
                }
                let s = ((row * width as i64 + col) * 4) as usize;
                let t = ((ty * cw + tx) * 4) as usize;
                let a = data[s + 3];
                for k in 0..3 {
                    target[t + k] = premultiply(data[s + k], a);
                }
                target[t + 3] = a;
            }
        }
    }
}
