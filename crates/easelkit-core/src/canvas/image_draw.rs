use tiny_skia::{FillRule, Pattern, Pixmap, SpreadMode, Transform};

use super::Canvas;
use crate::image_data::{Bitmap, halve};
use crate::matrix::Matrix;
use crate::path::Path;

impl Canvas {
    /// Draws the source rectangle (sx, sy, sw, sh) of `src` into the destination rectangle
    /// (dx, dy, dw, dh) of user space. Negative sizes flip the image.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_image(&mut self, src: &Bitmap, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64) {
        let all = [sx, sy, sw, sh, dx, dy, dw, dh];
        if all.iter().any(|v| !v.is_finite()) || sw == 0.0 || sh == 0.0 || dw == 0.0 || dh == 0.0 {
            return;
        }
        if self.pixmap.is_none() && self.recorder.is_none() {
            return;
        }
        let (iw, ih) = (src.width() as f64, src.height() as f64);

        // Part of the source rectangle that lies inside the image.
        let cx0 = sx.min(sx + sw).max(0.0);
        let cx1 = sx.max(sx + sw).min(iw);
        let cy0 = sy.min(sy + sh).max(0.0);
        let cy1 = sy.max(sy + sh).min(ih);
        if cx0 >= cx1 || cy0 >= cy1 {
            return;
        }

        // Source to destination mapping; the destination shrinks with the clipped source.
        let (kx, ky) = (dw / sw, dh / sh);
        let to_dx = |x: f64| dx + (x - sx) * kx;
        let to_dy = |y: f64| dy + (y - sy) * ky;
        let (rx0, rx1) = (to_dx(cx0).min(to_dx(cx1)), to_dx(cx0).max(to_dx(cx1)));
        let (ry0, ry1) = (to_dy(cy0).min(to_dy(cy1)), to_dy(cy0).max(to_dy(cy1)));

        let (ix0, iy0) = (cx0.floor() as u32, cy0.floor() as u32);
        let (ix1, iy1) = ((cx1.ceil() as u32).min(src.width()), (cy1.ceil() as u32).min(src.height()));
        let whole = (ix0, iy0, ix1, iy1) == (0, 0, src.width(), src.height());
        let mut owned: Option<Pixmap> = if whole {
            None
        } else {
            match crop(src.pixmap(), ix0, iy0, ix1 - ix0, iy1 - iy0) {
                Some(p) => Some(p),
                None => return,
            }
        };
        if self.recorder.is_some() {
            let bitmap = match owned {
                Some(p) => std::sync::Arc::new(Bitmap::from_pixmap(p)),
                None => std::sync::Arc::new(src.clone()),
            };
            self.record_image(bitmap, [ix0, iy0], [sx, sy, kx, ky, dx, dy], (rx0, ry0, rx1, ry1));
            return;
        }
        let base = {
            let p = owned.as_ref().unwrap_or(src.pixmap());
            (p.width() as f64, p.height() as f64)
        };

        // Without mipmaps a large reduction would alias, so average down first.
        if self.state.smoothing {
            let ctm = self.state.ctm;
            let mut scale_x = ctm.a.hypot(ctm.b) * kx.abs();
            let mut scale_y = ctm.c.hypot(ctm.d) * ky.abs();
            while scale_x < 0.5 && scale_y < 0.5 {
                let next = {
                    let p = owned.as_ref().unwrap_or(src.pixmap());
                    if p.width() < 2 || p.height() < 2 {
                        break;
                    }
                    halve(p)
                };
                match next {
                    Some(h) => owned = Some(h),
                    None => break,
                }
                scale_x *= 2.0;
                scale_y *= 2.0;
            }
        }
        let image = owned.as_ref().unwrap_or(src.pixmap());
        self.paint_image(image, base, [ix0, iy0], [sx, sy, kx, ky, dx, dy], (rx0, ry0, rx1, ry1));
    }

    // `image` may be a reduced copy of a region of `base` size; the transform compensates.
    fn paint_image(&mut self, image: &Pixmap, base: (f64, f64), origin: [u32; 2], map: [f64; 6], rect: (f64, f64, f64, f64)) {
        let [sx, sy, kx, ky, dx, dy] = map;
        let fx = image.width() as f64 / base.0;
        let fy = image.height() as f64 / base.1;
        let user = Matrix::new(
            kx / fx,
            0.0,
            0.0,
            ky / fy,
            dx + (origin[0] as f64 - sx) * kx,
            dy + (origin[1] as f64 - sy) * ky,
        );
        let to_device = self.state.ctm.mul(&user).to_skia();
        let quality = self.pattern_quality();
        let shader = Pattern::new(image.as_ref(), SpreadMode::Pad, quality, self.state.alpha as f32, to_device);

        let mut shape = Path::new();
        shape.rect(&self.state.ctm, rect.0, rect.1, rect.2 - rect.0, rect.3 - rect.1);
        let Some(skia) = shape.to_skia() else { return };
        self.paint(&skia, None, FillRule::Winding, shader, Transform::identity(), None);
    }
}

fn crop(src: &Pixmap, x: u32, y: u32, w: u32, h: u32) -> Option<Pixmap> {
    let mut out = Pixmap::new(w, h)?;
    let stride = src.width() as usize * 4;
    let row = w as usize * 4;
    for r in 0..h as usize {
        let from = (y as usize + r) * stride + x as usize * 4;
        out.data_mut()[r * row..(r + 1) * row].copy_from_slice(&src.data()[from..from + row]);
    }
    Some(out)
}
