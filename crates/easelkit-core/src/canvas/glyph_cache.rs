use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use cosmic_text::fontdb;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

use crate::font::PlacedGlyph;
use crate::path::Seg;

/// Coverage of one glyph rasterized at a fixed size and subpixel offset.
/// `left` and `top` locate the first pixel relative to the glyph origin on the baseline.
pub(super) struct GlyphMask {
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
}

#[derive(Hash, PartialEq, Eq)]
struct Key {
    generation: u64,
    font: fontdb::ID,
    glyph: u16,
    size_bits: u32,
    sub_x: u8,
    sub_y: u8,
}

/// Subpixel positions per pixel, in each direction.
pub(super) const SUBPIXELS: u8 = 4;
const MAX_ENTRIES: usize = 8192;

type Cache = Mutex<HashMap<Key, Option<Arc<GlyphMask>>>>;

fn cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// `size` is pixels per font unit after the canvas transform. None means the glyph draws nothing.
pub(super) fn mask(generation: u64, glyph: &PlacedGlyph, size: f32, sub: (u8, u8)) -> Option<Arc<GlyphMask>> {
    let key = Key { generation, font: glyph.font, glyph: glyph.glyph, size_bits: size.to_bits(), sub_x: sub.0, sub_y: sub.1 };
    let mut map = cache().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(hit) = map.get(&key) {
        return hit.clone();
    }
    if map.len() >= MAX_ENTRIES {
        map.clear();
    }
    let built = rasterize(glyph, size, sub.0 as f32 / SUBPIXELS as f32, sub.1 as f32 / SUBPIXELS as f32).map(Arc::new);
    map.insert(key, built.clone());
    built
}

fn rasterize(glyph: &PlacedGlyph, size: f32, off_x: f32, off_y: f32) -> Option<GlyphMask> {
    let mut b = PathBuilder::new();
    let pt = |p: crate::path::Point| (off_x + p.x as f32 * size, off_y - p.y as f32 * size);
    for seg in &glyph.outline.segs {
        match *seg {
            Seg::Move(p) => {
                let (x, y) = pt(p);
                b.move_to(x, y);
            }
            Seg::Line(p) => {
                let (x, y) = pt(p);
                b.line_to(x, y);
            }
            Seg::Quad(c, p) => {
                let ((cx, cy), (x, y)) = (pt(c), pt(p));
                b.quad_to(cx, cy, x, y);
            }
            Seg::Cubic(c1, c2, p) => {
                let ((ax, ay), (bx, by), (x, y)) = (pt(c1), pt(c2), pt(p));
                b.cubic_to(ax, ay, bx, by, x, y);
            }
            Seg::Close => b.close(),
        }
    }
    let path = b.finish()?;
    let bounds = path.bounds();
    let left = bounds.left().floor() as i32;
    let top = bounds.top().floor() as i32;
    let width = (bounds.right().ceil() as i32 - left).max(1) as u32;
    let height = (bounds.bottom().ceil() as i32 - top).max(1) as u32;
    let mut pixmap = Pixmap::new(width, height)?;
    let mut paint = Paint::default();
    paint.set_color(Color::BLACK);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::from_translate(-left as f32, -top as f32), None);
    let alpha = pixmap.data().as_chunks::<4>().0.iter().map(|px| px[3]).collect();
    Some(GlyphMask { left, top, width: width as usize, height: height as usize, alpha })
}
