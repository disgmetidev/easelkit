/// A parsed CSS font shorthand, as accepted by the `font` property of the 2D context.
#[derive(Clone, Debug, PartialEq)]
pub struct FontSpec {
    pub style: FontStyle,
    pub weight: u16,
    /// 1 (ultra-condensed) to 9 (ultra-expanded), 5 is normal.
    pub stretch: u8,
    /// Size in CSS pixels.
    pub size: f64,
    pub families: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Italic,
    Oblique,
}

const EM_PX: f64 = 16.0;

const STRETCH: [&str; 9] = [
    "ultra-condensed",
    "extra-condensed",
    "condensed",
    "semi-condensed",
    "normal",
    "semi-expanded",
    "expanded",
    "extra-expanded",
    "ultra-expanded",
];

impl Default for FontSpec {
    fn default() -> Self {
        FontSpec {
            style: FontStyle::Normal,
            weight: 400,
            stretch: 5,
            size: 10.0,
            families: vec!["sans-serif".to_string()],
        }
    }
}

impl FontSpec {
    pub fn parse(input: &str) -> Option<FontSpec> {
        let mut spec = FontSpec::default();
        let mut rest = input.trim();
        loop {
            let (token, after) = split_token(rest)?;
            let lower = token.to_ascii_lowercase();
            match lower.as_str() {
                "normal" => {}
                "italic" => spec.style = FontStyle::Italic,
                "oblique" => spec.style = FontStyle::Oblique,
                "bold" | "bolder" => spec.weight = 700,
                "lighter" => spec.weight = 100,
                other if STRETCH.contains(&other) => {
                    spec.stretch = STRETCH.iter().position(|s| *s == other)? as u8 + 1;
                }
                other if other.parse::<f64>().is_ok() => {
                    let w: f64 = other.parse().ok()?;
                    if !(1.0..=1000.0).contains(&w) {
                        return None;
                    }
                    spec.weight = w.round() as u16;
                }
                _ => {
                    let size_part = lower.split('/').next()?;
                    spec.size = parse_size(size_part)?;
                    spec.families = parse_families(after)?;
                    return Some(spec);
                }
            }
            rest = after;
        }
    }

    pub fn to_css(&self) -> String {
        let mut out = String::new();
        match self.style {
            FontStyle::Normal => {}
            FontStyle::Italic => out.push_str("italic "),
            FontStyle::Oblique => out.push_str("oblique "),
        }
        if self.stretch != 5 {
            out.push_str(STRETCH[self.stretch as usize - 1]);
            out.push(' ');
        }
        match self.weight {
            400 => {}
            700 => out.push_str("bold "),
            w => out.push_str(&format!("{w} ")),
        }
        let size = format!("{:.4}", self.size);
        let size = size.trim_end_matches('0').trim_end_matches('.');
        out.push_str(&format!("{size}px "));
        let families: Vec<String> = self.families.iter().map(|f| quote_family(f)).collect();
        out.push_str(&families.join(", "));
        out
    }
}

fn split_token(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if s.is_empty() {
        return None;
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    Some((&s[..end], s[end..].trim_start()))
}

fn parse_size(s: &str) -> Option<f64> {
    let keyword = match s {
        "xx-small" => Some(9.0),
        "x-small" => Some(10.0),
        "small" => Some(13.0),
        "medium" => Some(16.0),
        "large" => Some(18.0),
        "x-large" => Some(24.0),
        "xx-large" => Some(32.0),
        "xxx-large" => Some(48.0),
        _ => None,
    };
    if keyword.is_some() {
        return keyword;
    }
    let split = s.find(|c: char| c.is_ascii_alphabetic() || c == '%')?;
    let (num, unit) = s.split_at(split);
    let n: f64 = num.parse().ok().filter(|v: &f64| v.is_finite() && *v >= 0.0)?;
    let factor = match unit {
        "px" => 1.0,
        "pt" => 4.0 / 3.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        "q" => 96.0 / 101.6,
        "em" | "rem" => EM_PX,
        "%" => EM_PX / 100.0,
        _ => return None,
    };
    Some(n * factor)
}

fn parse_families(s: &str) -> Option<Vec<String>> {
    let mut families = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"') | (None, '\'') => quote = Some(c),
            (None, ',') => {
                families.push(finish_family(&current)?);
                current.clear();
            }
            (None, c) => current.push(c),
        }
    }
    if quote.is_some() {
        return None;
    }
    families.push(finish_family(&current)?);
    Some(families)
}

fn finish_family(raw: &str) -> Option<String> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    (!name.is_empty()).then_some(name)
}

const GENERIC: [&str; 8] = ["serif", "sans-serif", "monospace", "cursive", "fantasy", "system-ui", "ui-serif", "ui-monospace"];

pub fn is_generic_family(name: &str) -> bool {
    GENERIC.iter().any(|g| g.eq_ignore_ascii_case(name))
}

fn quote_family(name: &str) -> String {
    let plain = !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !name.chars().next().is_some_and(|c| c.is_ascii_digit());
    if plain || is_generic_family(name) {
        name.to_string()
    } else {
        format!("\"{}\"", name.replace('"', "\\\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_size_and_family() {
        let f = FontSpec::parse("20px Arial").unwrap();
        assert_eq!(f.size, 20.0);
        assert_eq!(f.families, vec!["Arial"]);
        assert_eq!(f.weight, 400);
        assert_eq!(f.style, FontStyle::Normal);
    }

    #[test]
    fn parses_style_weight_and_family_list() {
        let f = FontSpec::parse("italic bold 12pt 'Open Sans', \"Fira Code\", sans-serif").unwrap();
        assert_eq!(f.style, FontStyle::Italic);
        assert_eq!(f.weight, 700);
        assert!((f.size - 16.0).abs() < 1e-9);
        assert_eq!(f.families, vec!["Open Sans", "Fira Code", "sans-serif"]);
    }

    #[test]
    fn numeric_weight_stretch_and_line_height() {
        let f = FontSpec::parse("300 condensed 14px/1.5 serif").unwrap();
        assert_eq!(f.weight, 300);
        assert_eq!(f.stretch, 3);
        assert_eq!(f.size, 14.0);
    }

    #[test]
    fn relative_and_keyword_sizes() {
        assert_eq!(FontSpec::parse("2em serif").unwrap().size, 32.0);
        assert_eq!(FontSpec::parse("50% serif").unwrap().size, 8.0);
        assert_eq!(FontSpec::parse("large serif").unwrap().size, 18.0);
    }

    #[test]
    fn rejects_invalid_values() {
        for bad in ["", "bold", "20px", "20 Arial", "-5px Arial", "20xx Arial", "2000 12px a", "12px 'unterminated", "12px a,,b"] {
            assert!(FontSpec::parse(bad).is_none(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn serialization_normalizes() {
        assert_eq!(FontSpec::parse("bold 20px Arial").unwrap().to_css(), "bold 20px Arial");
        assert_eq!(
            FontSpec::parse("italic 700 12pt 'Open Sans', serif").unwrap().to_css(),
            "italic bold 16px \"Open Sans\", serif"
        );
        assert_eq!(FontSpec::default().to_css(), "10px sans-serif");
    }
}
