use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
    pub const TRANSPARENT: Rgba = Rgba { r: 0, g: 0, b: 0, a: 0 };

    pub fn parse(input: &str) -> Result<Rgba> {
        parse_css(input).ok_or_else(|| Error::InvalidColor(input.to_string()))
    }

    pub fn to_skia(self, alpha: f32) -> tiny_skia::Color {
        let a = (self.a as f32 / 255.0 * alpha).clamp(0.0, 1.0);
        tiny_skia::Color::from_rgba(self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, a)
            .unwrap_or(tiny_skia::Color::TRANSPARENT)
    }

    /// Serialization used by fillStyle/strokeStyle/shadowColor getters.
    pub fn to_css(self) -> String {
        if self.a == 255 {
            return format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b);
        }
        let exact = self.a as f64 / 255.0;
        let mut alpha = format!("{:.2}", exact);
        if (alpha.parse::<f64>().unwrap_or(0.0) * 255.0).round() as u8 != self.a {
            alpha = format!("{:.3}", exact);
        }
        let alpha = alpha.trim_end_matches('0').trim_end_matches('.');
        let alpha = if alpha.is_empty() { "0" } else { alpha };
        format!("rgba({}, {}, {}, {})", self.r, self.g, self.b, alpha)
    }
}

fn parse_css(input: &str) -> Option<Rgba> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex(hex);
    }
    if let Some(open) = s.find('(') {
        let body = s.get(open + 1..)?.strip_suffix(')')?;
        let args = split_args(body)?;
        return match s[..open].trim_end() {
            "rgb" | "rgba" => parse_rgb(&args),
            "hsl" | "hsla" => parse_hsl(&args),
            "hwb" => parse_hwb(&args),
            _ => None,
        };
    }
    if s == "transparent" {
        return Some(Rgba::TRANSPARENT);
    }
    named(&s)
}

fn parse_hex(hex: &str) -> Option<Rgba> {
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |i: usize| u8::from_str_radix(&hex[i..i + 1], 16).ok().map(|v| v * 17);
    let pair = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    match hex.len() {
        3 => Some(Rgba { r: digit(0)?, g: digit(1)?, b: digit(2)?, a: 255 }),
        4 => Some(Rgba { r: digit(0)?, g: digit(1)?, b: digit(2)?, a: digit(3)? }),
        6 => Some(Rgba { r: pair(0)?, g: pair(2)?, b: pair(4)?, a: 255 }),
        8 => Some(Rgba { r: pair(0)?, g: pair(2)?, b: pair(4)?, a: pair(6)? }),
        _ => None,
    }
}

// Accepts both "rgb(1, 2, 3, 0.5)" and "rgb(1 2 3 / 50%)". A '/' is only valid before the alpha.
fn split_args(body: &str) -> Option<Vec<&str>> {
    let body = body.trim();
    let mut parts: Vec<&str> = Vec::new();
    let mut seen_slash = false;
    for chunk in body.split(['/']) {
        let before = parts.len();
        parts.extend(chunk.split(|c: char| c == ',' || c.is_whitespace()).filter(|p| !p.is_empty()));
        if seen_slash && parts.len() - before != 1 {
            return None;
        }
        seen_slash = true;
    }
    if body.matches('/').count() > 1 || !(3..=4).contains(&parts.len()) {
        return None;
    }
    Some(parts)
}

enum Num {
    Plain(f64),
    Percent(f64),
}

fn number(s: &str) -> Option<Num> {
    if s == "none" {
        return Some(Num::Plain(0.0));
    }
    if let Some(p) = s.strip_suffix('%') {
        return p.parse::<f64>().ok().filter(|v| v.is_finite()).map(Num::Percent);
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite()).map(Num::Plain)
}

fn channel(s: &str) -> Option<u8> {
    let v = match number(s)? {
        Num::Plain(v) => v,
        Num::Percent(p) => p * 255.0 / 100.0,
    };
    Some(v.round().clamp(0.0, 255.0) as u8)
}

fn fraction(s: &str) -> Option<f64> {
    let v = match number(s)? {
        Num::Plain(v) => v,
        Num::Percent(p) => p / 100.0,
    };
    Some(v.clamp(0.0, 1.0))
}

fn alpha(args: &[&str]) -> Option<u8> {
    match args.get(3) {
        None => Some(255),
        Some(s) => fraction(s).map(|v| (v * 255.0).round() as u8),
    }
}

fn parse_rgb(args: &[&str]) -> Option<Rgba> {
    Some(Rgba { r: channel(args[0])?, g: channel(args[1])?, b: channel(args[2])?, a: alpha(args)? })
}

fn hue(s: &str) -> Option<f64> {
    let (value, scale) = if let Some(v) = s.strip_suffix("deg") {
        (v, 1.0)
    } else if let Some(v) = s.strip_suffix("grad") {
        (v, 0.9)
    } else if let Some(v) = s.strip_suffix("rad") {
        (v, 180.0 / std::f64::consts::PI)
    } else if let Some(v) = s.strip_suffix("turn") {
        (v, 360.0)
    } else if s == "none" {
        return Some(0.0);
    } else {
        (s, 1.0)
    };
    let deg = value.parse::<f64>().ok().filter(|v| v.is_finite())? * scale;
    Some(deg.rem_euclid(360.0))
}

fn percent_or_plain(s: &str) -> Option<f64> {
    match number(s)? {
        Num::Plain(v) => Some((v / 100.0).clamp(0.0, 1.0)),
        Num::Percent(p) => Some((p / 100.0).clamp(0.0, 1.0)),
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let at = |t: f64| {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let h = h / 360.0;
    (at(h + 1.0 / 3.0), at(h), at(h - 1.0 / 3.0))
}

fn to_u8(v: f64) -> u8 {
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

fn parse_hsl(args: &[&str]) -> Option<Rgba> {
    let h = hue(args[0])?;
    let s = percent_or_plain(args[1])?;
    let l = percent_or_plain(args[2])?;
    let (r, g, b) = hsl_to_rgb(h, s, l);
    Some(Rgba { r: to_u8(r), g: to_u8(g), b: to_u8(b), a: alpha(args)? })
}

fn parse_hwb(args: &[&str]) -> Option<Rgba> {
    let h = hue(args[0])?;
    let w = percent_or_plain(args[1])?;
    let bl = percent_or_plain(args[2])?;
    if w + bl >= 1.0 {
        let gray = w / (w + bl);
        let v = to_u8(gray);
        return Some(Rgba { r: v, g: v, b: v, a: alpha(args)? });
    }
    let (r, g, b) = hsl_to_rgb(h, 1.0, 0.5);
    let scale = 1.0 - w - bl;
    let mix = |c: f64| c * scale + w;
    Some(Rgba { r: to_u8(mix(r)), g: to_u8(mix(g)), b: to_u8(mix(b)), a: alpha(args)? })
}

fn named(name: &str) -> Option<Rgba> {
    let idx = NAMED.binary_search_by(|(n, _)| (*n).cmp(name)).ok()?;
    let v = NAMED[idx].1;
    Some(Rgba { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8, a: 255 })
}

// Sorted by name for binary search.
static NAMED: &[(&str, u32)] = &[
    ("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4),
    ("azure", 0xf0ffff), ("beige", 0xf5f5dc), ("bisque", 0xffe4c4), ("black", 0x000000),
    ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff), ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a),
    ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00), ("chocolate", 0xd2691e),
    ("coral", 0xff7f50), ("cornflowerblue", 0x6495ed), ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c),
    ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b), ("darkgoldenrod", 0xb8860b),
    ("darkgray", 0xa9a9a9), ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b),
    ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f), ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc),
    ("darkred", 0x8b0000), ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f), ("darkslateblue", 0x483d8b),
    ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f), ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3),
    ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff), ("dimgray", 0x696969), ("dimgrey", 0x696969),
    ("dodgerblue", 0x1e90ff), ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22),
    ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc), ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700),
    ("goldenrod", 0xdaa520), ("gray", 0x808080), ("green", 0x008000), ("greenyellow", 0xadff2f),
    ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa),
    ("lavenderblush", 0xfff0f5), ("lawngreen", 0x7cfc00), ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6),
    ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff), ("lightgoldenrodyellow", 0xfafad2), ("lightgray", 0xd3d3d3),
    ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1), ("lightsalmon", 0xffa07a),
    ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa), ("lightslategray", 0x778899), ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xb0c4de), ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32),
    ("linen", 0xfaf0e6), ("magenta", 0xff00ff), ("maroon", 0x800000), ("mediumaquamarine", 0x66cdaa),
    ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3), ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371),
    ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc), ("mediumvioletred", 0xc71585),
    ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5),
    ("navajowhite", 0xffdead), ("navy", 0x000080), ("oldlace", 0xfdf5e6), ("olive", 0x808000),
    ("olivedrab", 0x6b8e23), ("orange", 0xffa500), ("orangered", 0xff4500), ("orchid", 0xda70d6),
    ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98), ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093),
    ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9), ("peru", 0xcd853f), ("pink", 0xffc0cb),
    ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6), ("purple", 0x800080), ("rebeccapurple", 0x663399),
    ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513),
    ("salmon", 0xfa8072), ("sandybrown", 0xf4a460), ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee),
    ("sienna", 0xa0522d), ("silver", 0xc0c0c0), ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd),
    ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa), ("springgreen", 0x00ff7f),
    ("steelblue", 0x4682b4), ("tan", 0xd2b48c), ("teal", 0x008080), ("thistle", 0xd8bfd8),
    ("tomato", 0xff6347), ("turquoise", 0x40e0d0), ("violet", 0xee82ee), ("wheat", 0xf5deb3),
    ("white", 0xffffff), ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Option<(u8, u8, u8, u8)> {
        Rgba::parse(s).ok().map(|c| (c.r, c.g, c.b, c.a))
    }

    #[test]
    fn named_table_is_sorted_and_complete() {
        assert!(NAMED.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(NAMED.len(), 148);
    }

    #[test]
    fn hex_forms() {
        assert_eq!(p("#f00"), Some((255, 0, 0, 255)));
        assert_eq!(p("#f008"), Some((255, 0, 0, 136)));
        assert_eq!(p("#336699"), Some((51, 102, 153, 255)));
        assert_eq!(p("#33669980"), Some((51, 102, 153, 128)));
        assert_eq!(p("#12345"), None);
        assert_eq!(p("#ggg"), None);
    }

    #[test]
    fn rgb_forms() {
        assert_eq!(p("rgb(10, 20, 30)"), Some((10, 20, 30, 255)));
        assert_eq!(p("rgba(10, 20, 30, 0.5)"), Some((10, 20, 30, 128)));
        assert_eq!(p("rgb(10 20 30 / 50%)"), Some((10, 20, 30, 128)));
        assert_eq!(p("rgb(100%, 0%, 50%)"), Some((255, 0, 128, 255)));
        assert_eq!(p("rgb(300, -5, 0)"), Some((255, 0, 0, 255)));
        assert_eq!(p("rgb(1, 2)"), None);
        assert_eq!(p("rgb(1, 2, 3"), None);
    }

    #[test]
    fn hsl_forms() {
        assert_eq!(p("hsl(0, 100%, 50%)"), Some((255, 0, 0, 255)));
        assert_eq!(p("hsl(120deg 100% 25%)"), Some((0, 128, 0, 255)));
        assert_eq!(p("hsla(240, 100%, 50%, 0.25)"), Some((0, 0, 255, 64)));
        assert_eq!(p("hsl(0.5turn, 100%, 50%)"), Some((0, 255, 255, 255)));
    }

    #[test]
    fn hwb_forms() {
        assert_eq!(p("hwb(0 0% 0%)"), Some((255, 0, 0, 255)));
        assert_eq!(p("hwb(0 100% 0%)"), Some((255, 255, 255, 255)));
    }

    #[test]
    fn keywords() {
        assert_eq!(p("Red"), Some((255, 0, 0, 255)));
        assert_eq!(p("  rebeccapurple "), Some((102, 51, 153, 255)));
        assert_eq!(p("transparent"), Some((0, 0, 0, 0)));
        assert_eq!(p("notacolor"), None);
        assert_eq!(p(""), None);
    }

    #[test]
    fn serialization() {
        assert_eq!(Rgba::parse("red").unwrap().to_css(), "#ff0000");
        assert_eq!(Rgba::parse("rgba(0,0,0,0.5)").unwrap().to_css(), "rgba(0, 0, 0, 0.5)");
        assert_eq!(Rgba::parse("rgba(0,0,0,0)").unwrap().to_css(), "rgba(0, 0, 0, 0)");
        assert_eq!(Rgba { r: 1, g: 2, b: 3, a: 1 }.to_css(), "rgba(1, 2, 3, 0.004)");
    }
}
