use std::collections::HashMap;
use std::path::Path as FsPath;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use cosmic_text::fontdb::{self, Language};
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Stretch, Style, Weight};
use swash::scale::ScaleContext;
use swash::zeno::{Command, PathData};

use crate::error::{Error, Result};
use crate::fontspec::{FontSpec, FontStyle, is_generic_family};
use crate::path::{Point, Seg};

/// Glyph outline in font units, y axis pointing up.
pub struct Outline {
    pub segs: Vec<Seg>,
    pub bounds: [f64; 4],
}

pub struct PlacedGlyph {
    pub outline: Arc<Outline>,
    /// Identifies the glyph for caches; only meaningful together with `Shaped::generation`.
    pub font: fontdb::ID,
    pub glyph: u16,
    /// Pen position of the glyph origin in pixels, relative to the text origin. y grows downwards.
    pub x: f64,
    pub y: f64,
    /// Pixels per font unit.
    pub scale: f64,
}

pub struct Shaped {
    pub glyphs: Vec<PlacedGlyph>,
    /// Changes whenever the registered fonts change, which invalidates anything keyed by glyph.
    pub generation: u64,
    pub width: f64,
    pub rtl: bool,
    pub metrics: FontMetrics,
}

/// Vertical metrics of the primary font at the requested size, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct FontMetrics {
    pub ascent: f64,
    pub descent: f64,
    pub x_height: f64,
    pub cap_height: f64,
}

pub struct TextStyle<'a> {
    pub spec: &'a FontSpec,
    pub letter_spacing: f64,
    pub word_spacing: f64,
}

#[derive(Clone, Debug, Default)]
pub struct FaceOverrides {
    pub family: Option<String>,
    pub weight: Option<u16>,
    pub italic: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FaceDescription {
    pub weight: u16,
    pub style: &'static str,
    pub stretch: u8,
}

pub struct ExportedFace {
    pub data: Arc<Vec<u8>>,
    pub index: u32,
    pub families: Vec<String>,
    pub post_script_name: String,
    pub weight: u16,
    pub style: &'static str,
    pub stretch: u8,
    pub monospaced: bool,
}

pub struct Library {
    inner: Mutex<Inner>,
}

struct Inner {
    fs: FontSystem,
    scale: ScaleContext,
    outlines: HashMap<(fontdb::ID, u16), Option<Arc<Outline>>>,
    metrics: HashMap<fontdb::ID, (f64, FontMetrics)>,
    generation: u64,
}

fn new_font_system() -> FontSystem {
    FontSystem::new_with_locale_and_db("en-US".to_string(), fontdb::Database::new())
}

/// The font set shared by every canvas in the process.
pub fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| Library {
        inner: Mutex::new(Inner {
            fs: new_font_system(),
            scale: ScaleContext::new(),
            outlines: HashMap::new(),
            metrics: HashMap::new(),
            generation: 0,
        }),
    })
}

impl Inner {
    // Font ids are not reused, so cached outlines stay valid, but removed ids should go away.
    fn forget_caches(&mut self) {
        self.outlines.clear();
        self.metrics.clear();
        self.generation += 1;
    }

    fn face_key(&self, spec: &FontSpec) -> Option<(String, bool)> {
        let db = self.fs.db();
        if db.is_empty() {
            return None;
        }
        let wanted_style = spec.style != FontStyle::Normal;
        let family_of = |face: &fontdb::FaceInfo| face.families.first().map(|(n, _)| n.clone());

        for name in &spec.families {
            if is_generic_family(name) {
                let mono = name.eq_ignore_ascii_case("monospace") || name.eq_ignore_ascii_case("ui-monospace");
                if let (true, Some(face)) = (mono, db.faces().find(|f| f.monospaced)) {
                    return family_of(face).map(|n| (n, true));
                }
                continue;
            }
            let found = db.faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)));
            if found {
                return Some((name.clone(), true));
            }
        }

        // No requested family is registered: use the registered face closest to the request.
        let best = db.faces().min_by_key(|f| {
            let style_penalty = u32::from((f.style != fontdb::Style::Normal) != wanted_style) * 1000;
            style_penalty + (f.weight.0 as i32 - spec.weight as i32).unsigned_abs()
        })?;
        family_of(best).map(|n| (n, false))
    }

    fn font_metrics(&mut self, id: fontdb::ID, weight: Weight) -> Option<(f64, FontMetrics)> {
        if let Some(m) = self.metrics.get(&id) {
            return Some(*m);
        }
        let font = self.fs.get_font(id, weight)?;
        let m = font.as_swash().metrics(&[]);
        let upem = m.units_per_em.max(1) as f64;
        let value = (
            upem,
            FontMetrics {
                ascent: m.ascent as f64 / upem,
                descent: m.descent as f64 / upem,
                x_height: m.x_height as f64 / upem,
                cap_height: m.cap_height as f64 / upem,
            },
        );
        self.metrics.insert(id, value);
        Some(value)
    }

    fn outline(&mut self, id: fontdb::ID, glyph: u16, weight: Weight) -> Option<(Arc<Outline>, f64)> {
        let font = self.fs.get_font(id, weight)?;
        let upem = font.as_swash().metrics(&[]).units_per_em.max(1);
        if let Some(cached) = self.outlines.get(&(id, glyph)) {
            return cached.clone().map(|o| (o, upem as f64));
        }
        let built = {
            let mut scaler = self.scale.builder(font.as_swash()).size(upem as f32).hint(false).build();
            scaler.scale_outline(glyph).map(|o| Arc::new(convert_outline(&o)))
        };
        self.outlines.insert((id, glyph), built.clone());
        built.map(|o| (o, upem as f64))
    }
}

fn convert_outline(o: &swash::scale::outline::Outline) -> Outline {
    let pt = |v: swash::zeno::Vector| Point::new(v.x as f64, v.y as f64);
    let mut segs = Vec::new();
    for cmd in o.path().commands() {
        segs.push(match cmd {
            Command::MoveTo(p) => Seg::Move(pt(p)),
            Command::LineTo(p) => Seg::Line(pt(p)),
            Command::QuadTo(c, p) => Seg::Quad(pt(c), pt(p)),
            Command::CurveTo(a, b, p) => Seg::Cubic(pt(a), pt(b), pt(p)),
            Command::Close => Seg::Close,
        });
    }
    let b = o.bounds();
    Outline { segs, bounds: [b.min.x as f64, b.min.y as f64, b.max.x as f64, b.max.y as f64] }
}

fn style_name(s: fontdb::Style) -> &'static str {
    match s {
        fontdb::Style::Normal => "normal",
        fontdb::Style::Italic => "italic",
        fontdb::Style::Oblique => "oblique",
    }
}

fn stretch_index(s: fontdb::Stretch) -> u8 {
    match s {
        fontdb::Stretch::UltraCondensed => 1,
        fontdb::Stretch::ExtraCondensed => 2,
        fontdb::Stretch::Condensed => 3,
        fontdb::Stretch::SemiCondensed => 4,
        fontdb::Stretch::Normal => 5,
        fontdb::Stretch::SemiExpanded => 6,
        fontdb::Stretch::Expanded => 7,
        fontdb::Stretch::ExtraExpanded => 8,
        fontdb::Stretch::UltraExpanded => 9,
    }
}

fn fontdb_stretch(i: u8) -> fontdb::Stretch {
    match i {
        1 => fontdb::Stretch::UltraCondensed,
        2 => fontdb::Stretch::ExtraCondensed,
        3 => fontdb::Stretch::Condensed,
        4 => fontdb::Stretch::SemiCondensed,
        6 => fontdb::Stretch::SemiExpanded,
        7 => fontdb::Stretch::Expanded,
        8 => fontdb::Stretch::ExtraExpanded,
        9 => fontdb::Stretch::UltraExpanded,
        _ => fontdb::Stretch::Normal,
    }
}

fn cosmic_stretch(i: u8) -> Stretch {
    match i {
        1 => Stretch::UltraCondensed,
        2 => Stretch::ExtraCondensed,
        3 => Stretch::Condensed,
        4 => Stretch::SemiCondensed,
        6 => Stretch::SemiExpanded,
        7 => Stretch::Expanded,
        8 => Stretch::ExtraExpanded,
        9 => Stretch::UltraExpanded,
        _ => Stretch::Normal,
    }
}

impl Library {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Registers every face found in `data`. Returns the family names that became available.
    pub fn register(&self, data: Vec<u8>, overrides: &FaceOverrides) -> Result<Vec<String>> {
        let mut inner = self.lock();
        let db = inner.fs.db_mut();
        let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(data)));
        if ids.is_empty() {
            return Err(Error::FontLoad("the data is not a TrueType, OpenType or font collection file".into()));
        }
        let mut families = Vec::new();
        for id in ids {
            let mut info = match db.face(id) {
                Some(info) => info.clone(),
                None => continue,
            };
            if overrides.family.is_some() || overrides.weight.is_some() || overrides.italic.is_some() {
                db.remove_face(id);
                if let Some(family) = &overrides.family {
                    info.families = vec![(family.clone(), Language::English_UnitedStates)];
                }
                if let Some(weight) = overrides.weight {
                    info.weight = fontdb::Weight(weight);
                }
                if let Some(italic) = overrides.italic {
                    info.style = if italic { fontdb::Style::Italic } else { fontdb::Style::Normal };
                }
                db.push_face_info(info.clone());
            }
            match info.families.first() {
                Some((name, _)) if !families.contains(name) => families.push(name.clone()),
                _ => {}
            }
        }
        inner.forget_caches();
        Ok(families)
    }

    pub fn load_dir(&self, dir: &FsPath) -> usize {
        let mut inner = self.lock();
        let before = inner.fs.db().len();
        inner.fs.db_mut().load_fonts_dir(dir);
        inner.forget_caches();
        inner.fs.db().len() - before
    }

    pub fn load_system_fonts(&self) -> usize {
        let mut inner = self.lock();
        let before = inner.fs.db().len();
        inner.fs.db_mut().load_system_fonts();
        inner.forget_caches();
        inner.fs.db().len() - before
    }

    pub fn clear(&self) {
        let mut inner = self.lock();
        inner.fs = new_font_system();
        inner.forget_caches();
    }

    /// Owned copies of every registered face, for engines that keep their own font database.
    /// Faces from the same file share one buffer.
    pub fn export_faces(&self) -> Vec<ExportedFace> {
        let inner = self.lock();
        let db = inner.fs.db();
        let mut buffers: HashMap<usize, Arc<Vec<u8>>> = HashMap::new();
        let mut out = Vec::new();
        for face in db.faces() {
            let Some((data, index)) = db.with_face_data(face.id, |data, index| {
                let shared = buffers.entry(data.as_ptr() as usize).or_insert_with(|| Arc::new(data.to_vec()));
                (shared.clone(), index)
            }) else {
                continue;
            };
            out.push(ExportedFace {
                data,
                index,
                families: face.families.iter().map(|(n, _)| n.clone()).collect(),
                post_script_name: face.post_script_name.clone(),
                weight: face.weight.0,
                style: style_name(face.style),
                stretch: stretch_index(face.stretch),
                monospaced: face.monospaced,
            });
        }
        out
    }

    pub fn has_family(&self, name: &str) -> bool {
        let inner = self.lock();
        inner.fs.db().faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)))
    }

    /// Registered families with the faces available for each, sorted by name.
    pub fn families(&self) -> Vec<(String, Vec<FaceDescription>)> {
        let inner = self.lock();
        let mut map: std::collections::BTreeMap<String, Vec<FaceDescription>> = Default::default();
        for face in inner.fs.db().faces() {
            let Some((name, _)) = face.families.first() else { continue };
            let desc = FaceDescription {
                weight: face.weight.0,
                style: style_name(face.style),
                stretch: stretch_index(face.stretch),
            };
            let entry = map.entry(name.clone()).or_default();
            if !entry.contains(&desc) {
                entry.push(desc);
            }
        }
        for faces in map.values_mut() {
            faces.sort_by_key(|f| (f.weight, f.style));
        }
        map.into_iter().collect()
    }

    pub fn font_metrics(&self, spec: &FontSpec) -> Result<FontMetrics> {
        let mut inner = self.lock();
        let (family, id, weight) = Self::primary(&mut inner, spec)?;
        let _ = family;
        let (_, m) = inner.font_metrics(id, weight).ok_or(Error::NoFonts)?;
        Ok(scale_metrics(m, spec.size))
    }

    fn attrs_for<'a>(spec: &FontSpec, family: &'a str, letter_spacing: f64) -> Attrs<'a> {
        let mut attrs = Attrs::new()
            .family(Family::Name(family))
            .weight(Weight(spec.weight))
            .stretch(cosmic_stretch(spec.stretch))
            .style(match spec.style {
                FontStyle::Normal => Style::Normal,
                FontStyle::Italic => Style::Italic,
                FontStyle::Oblique => Style::Oblique,
            });
        if letter_spacing != 0.0 && spec.size > 0.0 {
            attrs = attrs.letter_spacing((letter_spacing / spec.size) as f32);
        }
        attrs
    }

    fn primary(inner: &mut Inner, spec: &FontSpec) -> Result<(String, fontdb::ID, Weight)> {
        let (family, _) = inner.face_key(spec).ok_or(Error::NoFonts)?;
        let weight = Weight(spec.weight);
        let style = match spec.style {
            FontStyle::Normal => fontdb::Style::Normal,
            FontStyle::Italic => fontdb::Style::Italic,
            FontStyle::Oblique => fontdb::Style::Oblique,
        };
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(&family)],
            weight: fontdb::Weight(spec.weight),
            stretch: fontdb_stretch(spec.stretch),
            style,
        };
        let id = inner.fs.db().query(&query).ok_or(Error::NoFonts)?;
        Ok((family, id, weight))
    }

    /// Shapes a single line. Line breaks and tabs count as spaces.
    pub fn shape(&self, text: &str, style: &TextStyle<'_>) -> Result<Shaped> {
        let spec = style.spec;
        let mut inner = self.lock();
        let (family, primary_id, primary_weight) = Self::primary(&mut inner, spec)?;
        let (_, base) = inner.font_metrics(primary_id, primary_weight).ok_or(Error::NoFonts)?;
        let metrics = scale_metrics(base, spec.size);
        let text: String = text.chars().map(|c| if c.is_ascii_whitespace() { ' ' } else { c }).collect();
        if text.is_empty() || spec.size <= 0.0 {
            return Ok(Shaped { glyphs: Vec::new(), generation: inner.generation, width: 0.0, rtl: false, metrics });
        }

        let attrs = Self::attrs_for(spec, &family, style.letter_spacing);
        let size = spec.size as f32;
        let mut buffer = Buffer::new(&mut inner.fs, Metrics::new(size, size * 1.2));
        buffer.set_size(None, None);
        buffer.set_text(&text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut inner.fs, false);

        let mut placed = Vec::new();
        let mut width = 0.0f64;
        let mut rtl = false;
        let mut extra = 0.0f64;
        for run in buffer.layout_runs() {
            rtl = run.rtl;
            width = width.max(run.line_w as f64);
            for g in run.glyphs {
                if style.word_spacing != 0.0 && text.get(g.start..g.end) == Some(" ") {
                    extra += style.word_spacing;
                    continue;
                }
                let Some((outline, upem)) = inner.outline(g.font_id, g.glyph_id, g.font_weight) else { continue };
                let size = g.font_size as f64;
                placed.push(PlacedGlyph {
                    outline,
                    font: g.font_id,
                    glyph: g.glyph_id,
                    x: g.x as f64 + size * g.x_offset as f64 + extra,
                    y: g.y as f64 - size * g.y_offset as f64,
                    scale: size / upem,
                });
            }
        }
        let spaces = if style.word_spacing != 0.0 { text.matches(' ').count() as f64 } else { 0.0 };
        Ok(Shaped { glyphs: placed, generation: inner.generation, width: width + spaces * style.word_spacing, rtl, metrics })
    }
}

fn scale_metrics(m: FontMetrics, size: f64) -> FontMetrics {
    FontMetrics {
        ascent: m.ascent * size,
        descent: m.descent * size,
        x_height: m.x_height * size,
        cap_height: m.cap_height * size,
    }
}
