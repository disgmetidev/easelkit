use tiny_skia::BlendMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeOp {
    SourceOver,
    SourceIn,
    SourceOut,
    SourceAtop,
    DestinationOver,
    DestinationIn,
    DestinationOut,
    DestinationAtop,
    Lighter,
    Copy,
    Xor,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

const NAMES: [(&str, CompositeOp); 26] = [
    ("source-over", CompositeOp::SourceOver),
    ("source-in", CompositeOp::SourceIn),
    ("source-out", CompositeOp::SourceOut),
    ("source-atop", CompositeOp::SourceAtop),
    ("destination-over", CompositeOp::DestinationOver),
    ("destination-in", CompositeOp::DestinationIn),
    ("destination-out", CompositeOp::DestinationOut),
    ("destination-atop", CompositeOp::DestinationAtop),
    ("lighter", CompositeOp::Lighter),
    ("copy", CompositeOp::Copy),
    ("xor", CompositeOp::Xor),
    ("multiply", CompositeOp::Multiply),
    ("screen", CompositeOp::Screen),
    ("overlay", CompositeOp::Overlay),
    ("darken", CompositeOp::Darken),
    ("lighten", CompositeOp::Lighten),
    ("color-dodge", CompositeOp::ColorDodge),
    ("color-burn", CompositeOp::ColorBurn),
    ("hard-light", CompositeOp::HardLight),
    ("soft-light", CompositeOp::SoftLight),
    ("difference", CompositeOp::Difference),
    ("exclusion", CompositeOp::Exclusion),
    ("hue", CompositeOp::Hue),
    ("saturation", CompositeOp::Saturation),
    ("color", CompositeOp::Color),
    ("luminosity", CompositeOp::Luminosity),
];

impl CompositeOp {
    pub fn parse(name: &str) -> Option<CompositeOp> {
        NAMES.iter().find(|(n, _)| *n == name).map(|(_, op)| *op)
    }

    pub fn name(self) -> &'static str {
        NAMES.iter().find(|(_, op)| *op == self).map(|(n, _)| *n).unwrap_or("source-over")
    }

    pub fn to_skia(self) -> BlendMode {
        match self {
            CompositeOp::SourceOver => BlendMode::SourceOver,
            CompositeOp::SourceIn => BlendMode::SourceIn,
            CompositeOp::SourceOut => BlendMode::SourceOut,
            CompositeOp::SourceAtop => BlendMode::SourceAtop,
            CompositeOp::DestinationOver => BlendMode::DestinationOver,
            CompositeOp::DestinationIn => BlendMode::DestinationIn,
            CompositeOp::DestinationOut => BlendMode::DestinationOut,
            CompositeOp::DestinationAtop => BlendMode::DestinationAtop,
            CompositeOp::Lighter => BlendMode::Plus,
            CompositeOp::Copy => BlendMode::Source,
            CompositeOp::Xor => BlendMode::Xor,
            CompositeOp::Multiply => BlendMode::Multiply,
            CompositeOp::Screen => BlendMode::Screen,
            CompositeOp::Overlay => BlendMode::Overlay,
            CompositeOp::Darken => BlendMode::Darken,
            CompositeOp::Lighten => BlendMode::Lighten,
            CompositeOp::ColorDodge => BlendMode::ColorDodge,
            CompositeOp::ColorBurn => BlendMode::ColorBurn,
            CompositeOp::HardLight => BlendMode::HardLight,
            CompositeOp::SoftLight => BlendMode::SoftLight,
            CompositeOp::Difference => BlendMode::Difference,
            CompositeOp::Exclusion => BlendMode::Exclusion,
            CompositeOp::Hue => BlendMode::Hue,
            CompositeOp::Saturation => BlendMode::Saturation,
            CompositeOp::Color => BlendMode::Color,
            CompositeOp::Luminosity => BlendMode::Luminosity,
        }
    }

    /// These operators change destination pixels even where the source is transparent,
    /// so a shape cannot be composited only inside its own coverage.
    pub fn affects_outside_shape(self) -> bool {
        matches!(
            self,
            CompositeOp::SourceIn
                | CompositeOp::SourceOut
                | CompositeOp::DestinationIn
                | CompositeOp::DestinationAtop
                | CompositeOp::Copy
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_roundtrip() {
        for (name, op) in NAMES {
            assert_eq!(CompositeOp::parse(name), Some(op));
            assert_eq!(op.name(), name);
        }
    }

    #[test]
    fn unknown_name_is_rejected() {
        assert_eq!(CompositeOp::parse("Source-Over"), None);
        assert_eq!(CompositeOp::parse("plus-lighter"), None);
    }
}
