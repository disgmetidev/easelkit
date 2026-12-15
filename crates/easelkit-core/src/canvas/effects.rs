use tiny_skia::{BlendMode, Mask, Pixmap, PixmapPaint, Stroke, Transform};

use super::Canvas;
use crate::filter;

pub(super) type DrawFn<'a> = dyn FnMut(&mut Pixmap, Transform, Option<&Mask>, BlendMode) + 'a;

/// More than this many layer pixels falls back to a canvas-sized layer.
const MAX_LAYER_PIXELS: i64 = 1 << 26;

struct Shadow {
    color: crate::color::Rgba,
    sigma: f64,
    dx: f64,
    dy: f64,
}

/// Device-space bounds of what a path draws, widened for stroking: (x0, y0, x1, y1).
pub(super) fn shape_bounds(path: &tiny_skia::Path, stroke: Option<&Stroke>, ts: Transform) -> Option<[f64; 4]> {
    let b = path.bounds();
    let mut pts = [
        tiny_skia::Point::from_xy(b.left(), b.top()),
        tiny_skia::Point::from_xy(b.right(), b.top()),
        tiny_skia::Point::from_xy(b.right(), b.bottom()),
        tiny_skia::Point::from_xy(b.left(), b.bottom()),
    ];
    ts.map_points(&mut pts);
    let mut out = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in pts {
        out[0] = out[0].min(p.x as f64);
        out[1] = out[1].min(p.y as f64);
        out[2] = out[2].max(p.x as f64);
        out[3] = out[3].max(p.y as f64);
    }
    if let Some(s) = stroke {
        let scale = (ts.sx.hypot(ts.ky)).max(ts.kx.hypot(ts.sy)) as f64;
        let grow = s.width as f64 / 2.0 * (s.miter_limit as f64).max(1.5) * scale + 2.0;
        out = [out[0] - grow, out[1] - grow, out[2] + grow, out[3] + grow];
    }
    out.iter().all(|v| v.is_finite()).then_some(out)
}

impl Canvas {
    fn shadow(&self) -> Option<Shadow> {
        let s = &self.state;
        if s.shadow_color.a == 0 || (s.shadow_blur == 0.0 && s.shadow_x == 0.0 && s.shadow_y == 0.0) {
            return None;
        }
        Some(Shadow { color: s.shadow_color, sigma: s.shadow_blur / 2.0, dx: s.shadow_x, dy: s.shadow_y })
    }

    /// Runs `draw` and composites the result with the current operator, clip, filter and shadow.
    /// `draw` receives the target, a translation to apply on top of its own transform, the mask
    /// and the blend mode it must use. `bounds` is where it can touch pixels, in device space.
    pub(super) fn render(&mut self, bounds: Option<[f64; 4]>, mask: Option<&Mask>, draw: &mut DrawFn) {
        let (cw, ch) = (self.width as i32, self.height as i32);
        let op = self.state.op;
        let shadow = self.shadow();
        let filters = self.state.filter.clone();
        let Some(pixmap) = self.pixmap.as_mut() else { return };

        if shadow.is_none() && filters.is_empty() && !op.affects_outside_shape() {
            draw(pixmap, Transform::identity(), mask, op.to_skia());
            return;
        }

        let fm = filter::margin(&filters);
        let reach = fm + shadow.as_ref().map_or(0.0, |s| s.dx.abs().max(s.dy.abs()) + s.sigma * 3.0 + 2.0);
        let (mut x0, mut y0, mut x1, mut y1) = (0, 0, cw, ch);
        if !op.affects_outside_shape() {
            let b = bounds.unwrap_or([0.0, 0.0, cw as f64, ch as f64]);
            x0 = (b[0] - fm).max(-reach).floor() as i32;
            y0 = (b[1] - fm).max(-reach).floor() as i32;
            x1 = (b[2] + fm).min(cw as f64 + reach).ceil() as i32;
            y1 = (b[3] + fm).min(ch as f64 + reach).ceil() as i32;
            if (x1 - x0) as i64 * (y1 - y0) as i64 > MAX_LAYER_PIXELS {
                (x0, y0, x1, y1) = (0, 0, cw, ch);
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let Some(mut layer) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else { return };
        draw(&mut layer, Transform::from_translate(-x0 as f32, -y0 as f32), None, BlendMode::SourceOver);
        filter::apply(&mut layer, &filters);

        let paint = PixmapPaint { blend_mode: op.to_skia(), ..PixmapPaint::default() };
        let under = shadow.and_then(|s| filter::shadow_of(&layer, x0, y0, s.dx, s.dy, s.sigma, s.color, [0, 0, cw, ch]));
        let plain = mask.is_none() && op.to_skia() == BlendMode::SourceOver;
        let mut put = |x: i32, y: i32, src: &Pixmap| {
            if plain {
                source_over(pixmap, x, y, src);
            } else {
                pixmap.draw_pixmap(x, y, src.as_ref(), &paint, Transform::identity(), mask);
            }
        };
        if let Some((sx, sy, pix)) = under {
            put(sx, sy, &pix);
        }
        put(x0, y0, &layer);
    }
}

/// Source-over of `src` at (x, y), matching the rounding of tiny-skia's 8-bit pipeline.
pub(super) fn source_over(dst: &mut Pixmap, x: i32, y: i32, src: &Pixmap) {
    let (dw, dh) = (dst.width() as i32, dst.height() as i32);
    let (sw, sh) = (src.width() as i32, src.height() as i32);
    let (x0, x1) = (x.max(0), (x + sw).min(dw));
    let (y0, y1) = (y.max(0), (y + sh).min(dh));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let n = (x1 - x0) as usize;
    let from = src.data().as_chunks::<4>().0;
    let to = dst.data_mut().as_chunks_mut::<4>().0;
    for row in y0..y1 {
        let s = &from[((row - y) * sw + (x0 - x)) as usize..][..n];
        let d = &mut to[(row * dw + x0) as usize..][..n];
        for (d, s) in d.iter_mut().zip(s) {
            match s[3] {
                0 => {}
                255 => *d = *s,
                a => {
                    let keep = 255 - a as u32;
                    for k in 0..4 {
                        d[k] = (s[k] as u32 + ((d[k] as u32 * keep + 255) >> 8)).min(255) as u8;
                    }
                }
            }
        }
    }
}
