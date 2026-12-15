use tiny_skia::{Pixmap, PixmapPaint, Transform};

use crate::blur::blur;
use crate::color::Rgba;

#[derive(Clone, Debug, PartialEq)]
pub enum FilterOp {
    Blur(f64),
    Brightness(f64),
    Contrast(f64),
    Grayscale(f64),
    Sepia(f64),
    Saturate(f64),
    HueRotate(f64),
    Invert(f64),
    Opacity(f64),
    DropShadow { dx: f64, dy: f64, blur: f64, color: Rgba },
}

/// Parses a CSS filter list. `none` gives an empty list. Returns None when the text is not a
/// valid list or uses something this engine cannot do (such as `url()`), so the caller can ignore it.
pub fn parse(text: &str) -> Option<Vec<FilterOp>> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("none") {
        return Some(Vec::new());
    }
    let mut ops = Vec::new();
    let mut rest = text;
    while !rest.trim().is_empty() {
        let open = rest.find('(')?;
        let name = rest[..open].trim().to_ascii_lowercase();
        let close = matching_paren(rest, open)?;
        let args = rest[open + 1..close].trim();
        rest = &rest[close + 1..];
        ops.push(parse_function(&name, args)?);
    }
    if ops.is_empty() { None } else { Some(ops) }
}

fn matching_paren(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in s.char_indices().skip_while(|(i, _)| *i < open) {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn number(s: &str) -> Option<f64> {
    let v: f64 = s.parse().ok()?;
    v.is_finite().then_some(v)
}

fn amount(s: &str) -> Option<f64> {
    match s.strip_suffix('%') {
        Some(p) => number(p).map(|v| v / 100.0),
        None => number(s),
    }
}

fn length(s: &str) -> Option<f64> {
    match s.strip_suffix("px") {
        Some(p) => number(p),
        None if s == "0" => Some(0.0),
        None => None,
    }
}

fn angle(s: &str) -> Option<f64> {
    let s = s.to_ascii_lowercase();
    if let Some(v) = s.strip_suffix("deg") {
        number(v)
    } else if let Some(v) = s.strip_suffix("grad") {
        number(v).map(|g| g * 0.9)
    } else if let Some(v) = s.strip_suffix("rad") {
        number(v).map(f64::to_degrees)
    } else if let Some(v) = s.strip_suffix("turn") {
        number(v).map(|t| t * 360.0)
    } else if s == "0" {
        Some(0.0)
    } else {
        None
    }
}

fn parse_function(name: &str, args: &str) -> Option<FilterOp> {
    let amount_arg = |default: f64| -> Option<f64> {
        if args.is_empty() { Some(default) } else { amount(args).filter(|v| *v >= 0.0) }
    };
    Some(match name {
        "blur" => FilterOp::Blur(if args.is_empty() { 0.0 } else { length(args).filter(|v| *v >= 0.0)? }),
        "brightness" => FilterOp::Brightness(amount_arg(1.0)?),
        "contrast" => FilterOp::Contrast(amount_arg(1.0)?),
        "grayscale" => FilterOp::Grayscale(amount_arg(1.0)?.min(1.0)),
        "sepia" => FilterOp::Sepia(amount_arg(1.0)?.min(1.0)),
        "saturate" => FilterOp::Saturate(amount_arg(1.0)?),
        "invert" => FilterOp::Invert(amount_arg(1.0)?.min(1.0)),
        "opacity" => FilterOp::Opacity(amount_arg(1.0)?.min(1.0)),
        "hue-rotate" => FilterOp::HueRotate(if args.is_empty() { 0.0 } else { angle(args)? }),
        "drop-shadow" => parse_drop_shadow(args)?,
        _ => return None,
    })
}

fn parse_drop_shadow(args: &str) -> Option<FilterOp> {
    let mut lengths = Vec::new();
    let mut color: Option<Rgba> = None;
    // Colors may contain spaces inside parentheses, so split only at depth zero.
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, c) in args.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => {
                if start < i {
                    parts.push(&args[start..i]);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < args.len() {
        parts.push(&args[start..]);
    }
    for part in parts {
        if let Some(l) = length(part) {
            lengths.push(l);
        } else if color.is_none() {
            color = Some(Rgba::parse(part).ok()?);
        } else {
            return None;
        }
    }
    match lengths.as_slice() {
        [dx, dy] => Some((*dx, *dy, 0.0)),
        [dx, dy, b] if *b >= 0.0 => Some((*dx, *dy, *b)),
        _ => None,
    }
    .map(|(dx, dy, blur)| FilterOp::DropShadow { dx, dy, blur, color: color.unwrap_or(Rgba::BLACK) })
}

/// How far the filter can spread pixels beyond the source bounds, in pixels.
pub fn margin(ops: &[FilterOp]) -> f64 {
    ops.iter()
        .map(|op| match op {
            FilterOp::Blur(s) => s * 3.0 + 2.0,
            FilterOp::DropShadow { dx, dy, blur, .. } => dx.abs().max(dy.abs()) + blur * 3.0 + 2.0,
            _ => 0.0,
        })
        .sum()
}

pub fn apply(layer: &mut Pixmap, ops: &[FilterOp]) {
    for op in ops {
        match op {
            FilterOp::Blur(sigma) => {
                let (w, h) = (layer.width() as usize, layer.height() as usize);
                blur(layer.data_mut(), w, h, 4, *sigma);
            }
            FilterOp::DropShadow { dx, dy, blur, color } => drop_shadow(layer, *dx, *dy, *blur, *color),
            _ => color_op(layer, op),
        }
    }
}

fn color_op(layer: &mut Pixmap, op: &FilterOp) {
    let f = |v: f32| v.clamp(0.0, 1.0);
    for px in layer.data_mut().as_chunks_mut::<4>().0 {
        let a = px[3] as f32 / 255.0;
        if a == 0.0 && !matches!(op, FilterOp::Brightness(_) | FilterOp::Contrast(_) | FilterOp::Invert(_)) {
            continue;
        }
        let (mut r, mut g, mut b) = if a > 0.0 {
            (px[0] as f32 / 255.0 / a, px[1] as f32 / 255.0 / a, px[2] as f32 / 255.0 / a)
        } else {
            (0.0, 0.0, 0.0)
        };
        let mut a = a;
        match *op {
            FilterOp::Brightness(k) => {
                let k = k as f32;
                (r, g, b) = (f(r * k), f(g * k), f(b * k));
            }
            FilterOp::Contrast(k) => {
                let k = k as f32;
                let o = -0.5 * k + 0.5;
                (r, g, b) = (f(r * k + o), f(g * k + o), f(b * k + o));
            }
            FilterOp::Invert(k) => {
                let k = k as f32;
                (r, g, b) = (f(k * (1.0 - r) + (1.0 - k) * r), f(k * (1.0 - g) + (1.0 - k) * g), f(k * (1.0 - b) + (1.0 - k) * b));
            }
            FilterOp::Opacity(k) => a *= k as f32,
            FilterOp::Grayscale(k) => {
                let s = 1.0 - k as f32;
                let m = [
                    0.2126 + 0.7874 * s, 0.7152 - 0.7152 * s, 0.0722 - 0.0722 * s,
                    0.2126 - 0.2126 * s, 0.7152 + 0.2848 * s, 0.0722 - 0.0722 * s,
                    0.2126 - 0.2126 * s, 0.7152 - 0.7152 * s, 0.0722 + 0.9278 * s,
                ];
                (r, g, b) = matrix(&m, r, g, b);
            }
            FilterOp::Sepia(k) => {
                let s = 1.0 - k as f32;
                let m = [
                    0.393 + 0.607 * s, 0.769 - 0.769 * s, 0.189 - 0.189 * s,
                    0.349 - 0.349 * s, 0.686 + 0.314 * s, 0.168 - 0.168 * s,
                    0.272 - 0.272 * s, 0.534 - 0.534 * s, 0.131 + 0.869 * s,
                ];
                (r, g, b) = matrix(&m, r, g, b);
            }
            FilterOp::Saturate(k) => {
                let s = k as f32;
                let m = [
                    0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s,
                    0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s,
                    0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s,
                ];
                (r, g, b) = matrix(&m, r, g, b);
            }
            FilterOp::HueRotate(deg) => {
                let (sin, cos) = (deg.to_radians() as f32).sin_cos();
                let m = [
                    0.213 + cos * 0.787 - sin * 0.213, 0.715 - cos * 0.715 - sin * 0.715, 0.072 - cos * 0.072 + sin * 0.928,
                    0.213 - cos * 0.213 + sin * 0.143, 0.715 + cos * 0.285 + sin * 0.140, 0.072 - cos * 0.072 - sin * 0.283,
                    0.213 - cos * 0.213 - sin * 0.787, 0.715 - cos * 0.715 + sin * 0.715, 0.072 + cos * 0.928 + sin * 0.072,
                ];
                (r, g, b) = matrix(&m, r, g, b);
            }
            FilterOp::Blur(_) | FilterOp::DropShadow { .. } => return,
        }
        let a = a.clamp(0.0, 1.0);
        px[0] = (r * a * 255.0 + 0.5) as u8;
        px[1] = (g * a * 255.0 + 0.5) as u8;
        px[2] = (b * a * 255.0 + 0.5) as u8;
        px[3] = (a * 255.0 + 0.5) as u8;
    }
}

fn matrix(m: &[f32; 9], r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let c = |v: f32| v.clamp(0.0, 1.0);
    (
        c(m[0] * r + m[1] * g + m[2] * b),
        c(m[3] * r + m[4] * g + m[5] * b),
        c(m[6] * r + m[7] * g + m[8] * b),
    )
}

fn drop_shadow(layer: &mut Pixmap, dx: f64, dy: f64, blur_px: f64, color: Rgba) {
    let (w, h) = (layer.width() as i32, layer.height() as i32);
    let Some((x, y, shadow)) = shadow_of(layer, 0, 0, dx, dy, blur_px / 2.0, color, [0, 0, w, h]) else { return };
    let Some(mut out) = Pixmap::new(layer.width(), layer.height()) else { return };
    out.draw_pixmap(x, y, shadow.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    out.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    *layer = out;
}

/// Copies the layer onto an empty pixmap at a whole pixel offset, dropping what falls outside.
fn shadow_copy(dst: &mut Pixmap, layer: &Pixmap, tx: i32, ty: i32) {
    let (dw, dh) = (dst.width() as i32, dst.height() as i32);
    let (lw, lh) = (layer.width() as i32, layer.height() as i32);
    let (x0, x1) = (tx.max(0), (tx + lw).min(dw));
    let (y0, y1) = (ty.max(0), (ty + lh).min(dh));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let n = (x1 - x0) as usize * 4;
    let src = layer.data();
    let out = dst.data_mut();
    for y in y0..y1 {
        let from = ((y - ty) * lw + (x0 - tx)) as usize * 4;
        let to = (y * dw + x0) as usize * 4;
        out[to..to + n].copy_from_slice(&src[from..from + n]);
    }
}

/// Builds the blurred, tinted shadow of `layer`, which sits at (ox, oy) in the target space.
/// The result is clipped to `limit` (x0, y0, x1, y1) widened by the blur reach, and its position
/// in the target space is returned with it.
pub fn shadow_of(
    layer: &Pixmap,
    ox: i32,
    oy: i32,
    dx: f64,
    dy: f64,
    sigma: f64,
    color: Rgba,
    limit: [i32; 4],
) -> Option<(i32, i32, Pixmap)> {
    let pad = if sigma > 0.0 { (sigma * 3.0).ceil() as i32 + 1 } else { 0 };
    let (lw, lh) = (layer.width() as i32, layer.height() as i32);
    let x0 = ((ox as f64 + dx).floor() as i32 - pad).max(limit[0] - pad);
    let y0 = ((oy as f64 + dy).floor() as i32 - pad).max(limit[1] - pad);
    let x1 = ((ox as f64 + dx).ceil() as i32 + lw + pad).min(limit[2] + pad);
    let y1 = ((oy as f64 + dy).ceil() as i32 + lh + pad).min(limit[3] + pad);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut shadow = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32)?;
    let tx = (ox as f64 + dx - x0 as f64) as f32;
    let ty = (oy as f64 + dy - y0 as f64) as f32;
    let fractional = tx.fract() != 0.0 || ty.fract() != 0.0;
    if !fractional {
        shadow_copy(&mut shadow, layer, tx as i32, ty as i32);
    } else {
        let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..PixmapPaint::default() };
        shadow.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::from_translate(tx, ty), None);
    }

    let (w, h) = (shadow.width() as usize, shadow.height() as usize);
    let mut alpha: Vec<u8> = shadow.data().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
    blur(&mut alpha, w, h, 1, sigma);
    let tint: Vec<[u8; 4]> = (0..=255u32)
        .map(|a| {
            let a = (a * color.a as u32 + 127) / 255;
            let c = |v: u8| ((v as u32 * a + 127) / 255) as u8;
            [c(color.r), c(color.g), c(color.b), a as u8]
        })
        .collect();
    for (px, a) in shadow.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(alpha) {
        *px = tint[a as usize];
    }
    Some((x0, y0, shadow))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lists_and_none() {
        assert_eq!(parse("none"), Some(vec![]));
        assert_eq!(parse("blur(2px) brightness(150%)"), Some(vec![FilterOp::Blur(2.0), FilterOp::Brightness(1.5)]));
        assert_eq!(parse("  GRAYSCALE( 0.5 )"), Some(vec![FilterOp::Grayscale(0.5)]));
        assert_eq!(parse("hue-rotate(0.5turn)"), Some(vec![FilterOp::HueRotate(180.0)]));
        assert_eq!(parse("invert()"), Some(vec![FilterOp::Invert(1.0)]));
        assert_eq!(parse("sepia(3)"), Some(vec![FilterOp::Sepia(1.0)]));
    }

    #[test]
    fn rejects_invalid_and_unsupported() {
        for bad in ["", "blur", "blur(2)", "blur(-1px)", "brightness(-1)", "url(#f)", "bogus(1)", "blur(2px) nonsense", "hue-rotate(10)"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_drop_shadow() {
        assert_eq!(
            parse("drop-shadow(2px 3px 4px red)"),
            Some(vec![FilterOp::DropShadow { dx: 2.0, dy: 3.0, blur: 4.0, color: Rgba::parse("red").unwrap() }])
        );
        assert_eq!(
            parse("drop-shadow(rgba(0, 0, 0, 0.5) 1px 1px)"),
            Some(vec![FilterOp::DropShadow { dx: 1.0, dy: 1.0, blur: 0.0, color: Rgba::parse("rgba(0,0,0,0.5)").unwrap() }])
        );
        assert_eq!(parse("drop-shadow(1px)"), None);
    }

    fn solid(r: u8, g: u8, b: u8, a: u8) -> Pixmap {
        let mut p = Pixmap::new(1, 1).unwrap();
        let pm = |c: u8| ((c as u32 * a as u32 + 127) / 255) as u8;
        p.data_mut().copy_from_slice(&[pm(r), pm(g), pm(b), a]);
        p
    }

    #[test]
    fn color_filters() {
        let mut p = solid(100, 150, 200, 255);
        apply(&mut p, &[FilterOp::Invert(1.0)]);
        assert_eq!(p.data(), &[155, 105, 55, 255]);
        let mut p = solid(100, 150, 200, 255);
        apply(&mut p, &[FilterOp::Grayscale(1.0)]);
        let d = p.data();
        assert!(d[0] == d[1] && d[1] == d[2] && (d[0] as i32 - 141).abs() <= 2, "{d:?}");
        let mut p = solid(100, 100, 100, 255);
        apply(&mut p, &[FilterOp::Brightness(2.0)]);
        assert_eq!(p.data()[0], 200);
        let mut p = solid(100, 100, 100, 255);
        apply(&mut p, &[FilterOp::Opacity(0.5)]);
        assert_eq!(p.data()[3], 128);
        let mut p = solid(255, 0, 0, 255);
        apply(&mut p, &[FilterOp::HueRotate(120.0)]);
        assert!(p.data()[1] > p.data()[0], "red rotated by 120 degrees turns toward green: {:?}", p.data());
        let mut p = solid(10, 20, 30, 0);
        apply(&mut p, &[FilterOp::Saturate(3.0), FilterOp::Sepia(1.0)]);
        assert_eq!(p.data(), &[0, 0, 0, 0]);
    }

    #[test]
    fn blur_filter_spreads_alpha() {
        let mut p = Pixmap::new(21, 21).unwrap();
        p.data_mut()[(10 * 21 + 10) * 4 + 3] = 255;
        apply(&mut p, &[FilterOp::Blur(2.0)]);
        assert!(p.data()[(10 * 21 + 12) * 4 + 3] > 0);
    }

    #[test]
    fn margin_covers_blur_and_offset() {
        assert_eq!(margin(&[]), 0.0);
        assert!(margin(&[FilterOp::Blur(4.0)]) >= 12.0);
        assert!(margin(&[FilterOp::DropShadow { dx: 10.0, dy: -20.0, blur: 0.0, color: Rgba::BLACK }]) >= 20.0);
    }
}
