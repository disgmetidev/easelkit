#![allow(clippy::manual_range_contains)]

use std::sync::Once;

use easelkit_core::{Bitmap, Canvas, Error, FaceOverrides, Rgba, Style, fonts};

const FONT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/fixtures/fonts/");

fn setup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for file in ["DejaVuSans.ttf", "DejaVuSans-Bold.ttf", "DejaVuSans-Oblique.ttf"] {
            let data = std::fs::read(format!("{FONT_DIR}{file}")).unwrap();
            fonts().register(data, &FaceOverrides::default()).unwrap();
        }
    });
}

fn canvas(w: u32, h: u32) -> Canvas {
    setup();
    Canvas::new(w, h).unwrap()
}

fn rgba(c: &Canvas) -> Vec<u8> {
    c.snapshot().to_rgba()
}

fn alpha_at(data: &[u8], w: u32, x: u32, y: u32) -> u8 {
    data[((y * w + x) * 4 + 3) as usize]
}

/// Bounding box of pixels with alpha above the threshold: (min_x, min_y, max_x, max_y).
fn ink(c: &Canvas, threshold: u8) -> Option<(u32, u32, u32, u32)> {
    let data = rgba(c);
    let mut b: Option<(u32, u32, u32, u32)> = None;
    for y in 0..c.height() {
        for x in 0..c.width() {
            if alpha_at(&data, c.width(), x, y) > threshold {
                let e = b.get_or_insert((x, y, x, y));
                e.0 = e.0.min(x);
                e.1 = e.1.min(y);
                e.2 = e.2.max(x);
                e.3 = e.3.max(y);
            }
        }
    }
    b
}

#[test]
fn registering_reports_the_family_and_lists_faces() {
    setup();
    assert!(fonts().has_family("DejaVu Sans"));
    assert!(fonts().has_family("dejavu sans"));
    assert!(!fonts().has_family("Comic Sans"));
    let families = fonts().families();
    let (_, faces) = families.iter().find(|(n, _)| n == "DejaVu Sans").unwrap();
    assert!(faces.iter().any(|f| f.weight == 400 && f.style == "normal"));
    assert!(faces.iter().any(|f| f.weight == 700));
    assert!(faces.iter().any(|f| f.style == "oblique" || f.style == "italic"));
}

#[test]
fn invalid_font_data_is_an_error() {
    setup();
    let err = fonts().register(b"not a font".to_vec(), &FaceOverrides::default()).unwrap_err();
    assert!(matches!(err, Error::FontLoad(_)));
    assert_eq!(err.code(), "ERR_FONT_LOAD");
    assert!(fonts().register(Vec::new(), &FaceOverrides::default()).is_err());
}

#[test]
fn family_override_renames_the_face() {
    setup();
    let data = std::fs::read(format!("{FONT_DIR}DejaVuSans.ttf")).unwrap();
    let names = fonts()
        .register(data, &FaceOverrides { family: Some("Alias Sans".into()), weight: Some(300), italic: None })
        .unwrap();
    assert_eq!(names, vec!["Alias Sans"]);
    assert!(fonts().has_family("Alias Sans"));
    let mut c = canvas(60, 40);
    assert!(c.set_font("300 30px 'Alias Sans'"));
    assert!(c.measure_text("Hi").unwrap().width > 10.0);
}

#[test]
fn measure_text_matches_the_font_advances() {
    let mut c = canvas(10, 10);
    c.set_font("100px DejaVu Sans");
    // advances in a 2048 unit em: H 1540, e 1260, l 569, l 569, o 1253
    let expected = (1540.0 + 1260.0 + 569.0 + 569.0 + 1253.0) * 100.0 / 2048.0;
    let m = c.measure_text("Hello").unwrap();
    assert!((m.width - expected).abs() < 0.6, "width {} expected {}", m.width, expected);
}

#[test]
fn bold_is_wider_than_regular() {
    let mut c = canvas(10, 10);
    c.set_font("40px DejaVu Sans");
    let regular = c.measure_text("Bold text").unwrap().width;
    c.set_font("bold 40px DejaVu Sans");
    let bold = c.measure_text("Bold text").unwrap().width;
    assert!(bold > regular * 1.05, "{bold} vs {regular}");
}

#[test]
fn metrics_are_consistent() {
    let mut c = canvas(10, 10);
    c.set_font("50px DejaVu Sans");
    let m = c.measure_text("Hxg").unwrap();
    assert!(m.font_ascent > 40.0 && m.font_ascent < 60.0, "{}", m.font_ascent);
    assert!(m.font_descent > 5.0 && m.font_descent < 20.0);
    assert!(m.actual_ascent > 30.0 && m.actual_ascent <= m.font_ascent + 1.0);
    assert!(m.actual_descent > 5.0, "g has a descender: {}", m.actual_descent);
    assert!(m.actual_left <= 1.0 && m.actual_right > m.width - 5.0);
    assert_eq!(m.alphabetic_baseline, 0.0);
    assert!(m.hanging_baseline > 0.0 && m.ideographic_baseline < 0.0);
    let empty = c.measure_text("").unwrap();
    assert_eq!(empty.width, 0.0);
    assert_eq!(empty.actual_ascent, 0.0);
    assert!(empty.font_ascent > 0.0);
}

#[test]
fn metrics_follow_alignment_and_baseline() {
    let mut c = canvas(10, 10);
    c.set_font("50px DejaVu Sans");
    c.set_text_align("center");
    let m = c.measure_text("HHHH").unwrap();
    assert!((m.actual_left - m.width / 2.0).abs() < 6.0);
    assert!((m.actual_right - m.width / 2.0).abs() < 6.0);
    c.set_text_baseline("top");
    let t = c.measure_text("H").unwrap();
    assert!(t.alphabetic_baseline < -20.0, "alphabetic baseline sits below the top line: {}", t.alphabetic_baseline);
    assert!(t.actual_ascent < t.font_ascent);
}

#[test]
fn fill_text_draws_inside_the_expected_box() {
    let mut c = canvas(200, 100);
    c.set_font("60px DejaVu Sans");
    c.set_fill_style(Style::Color(Rgba::BLACK));
    c.fill_text("HI", 20.0, 80.0, None).unwrap();
    let (x0, y0, x1, y1) = ink(&c, 0).unwrap();
    assert!(x0 >= 20 && x0 <= 28, "left {x0}");
    let width = c.measure_text("HI").unwrap().width;
    assert!((x1 as f64) < 20.0 + width + 1.0);
    // cap height of DejaVu Sans is 0.729 em
    assert!((y1 as i32 - 79).abs() <= 1, "bottom {y1}");
    assert!((y0 as f64 - (80.0 - 0.729 * 60.0)).abs() < 2.5, "top {y0}");
}

#[test]
fn text_alignment() {
    let width_of = |align: &str| {
        let mut c = canvas(300, 80);
        c.set_font("40px DejaVu Sans");
        c.set_text_align(align);
        c.fill_text("HH", 150.0, 60.0, None).unwrap();
        let (x0, _, x1, _) = ink(&c, 0).unwrap();
        (x0, x1)
    };
    let (l0, l1) = width_of("left");
    let (c0, c1) = width_of("center");
    let (r0, r1) = width_of("right");
    let span = l1 - l0;
    assert!(l0 >= 150 && l0 < 158);
    assert!((c0 + c1) as i32 / 2 - 150 <= 6 && (c0 + c1) as i32 / 2 - 150 >= -6);
    assert!(r1 <= 150 && r1 >= 150 - 8);
    assert!((r1 - r0).abs_diff(span) <= 1 && (c1 - c0).abs_diff(span) <= 1);
}

#[test]
fn start_and_end_depend_on_direction() {
    let left_edge = |align: &str, dir: &str| {
        let mut c = canvas(300, 80);
        c.set_font("40px DejaVu Sans");
        c.set_direction(dir);
        c.set_text_align(align);
        c.fill_text("HH", 150.0, 60.0, None).unwrap();
        ink(&c, 0).unwrap().0
    };
    assert_eq!(left_edge("start", "ltr"), left_edge("left", "ltr"));
    assert_eq!(left_edge("end", "ltr"), left_edge("right", "ltr"));
    assert_eq!(left_edge("start", "rtl"), left_edge("right", "ltr"));
    assert_eq!(left_edge("end", "rtl"), left_edge("left", "ltr"));
}

#[test]
fn baselines_shift_the_text_vertically() {
    let bottom_of = |baseline: &str| {
        let mut c = canvas(100, 160);
        c.set_font("50px DejaVu Sans");
        c.set_text_baseline(baseline);
        c.fill_text("H", 10.0, 80.0, None).unwrap();
        ink(&c, 0).unwrap()
    };
    let alphabetic = bottom_of("alphabetic");
    let top = bottom_of("top");
    let bottom = bottom_of("bottom");
    let middle = bottom_of("middle");
    assert!(top.1 >= 80 - 3, "top baseline starts at the line: {top:?}");
    assert!(bottom.3 <= 80 + 1 && bottom.3 >= 80 - 14, "{bottom:?}");
    assert!(alphabetic.3 > bottom.3 - 1 && alphabetic.3 < top.3);
    assert!(middle.1 < top.1 && middle.3 > bottom.3);
}

#[test]
fn max_width_squeezes_the_text() {
    let mut c = canvas(300, 80);
    c.set_font("40px DejaVu Sans");
    let natural = c.measure_text("Squeeze me").unwrap().width;
    c.fill_text("Squeeze me", 10.0, 60.0, Some(natural / 2.0)).unwrap();
    let (x0, _, x1, _) = ink(&c, 0).unwrap();
    assert!((x1 - x0) as f64 <= natural / 2.0 + 1.0, "span {}", x1 - x0);

    let mut d = canvas(300, 80);
    d.set_font("40px DejaVu Sans");
    d.fill_text("Squeeze me", 10.0, 60.0, Some(natural * 3.0)).unwrap();
    let (y0, _, y1, _) = ink(&d, 0).unwrap();
    assert!((y1 - y0) as f64 > natural / 2.0);
}

#[test]
fn non_positive_or_nan_max_width_draws_nothing() {
    let mut c = canvas(100, 60);
    c.set_font("30px DejaVu Sans");
    c.fill_text("x", 10.0, 40.0, Some(0.0)).unwrap();
    c.fill_text("x", 10.0, 40.0, Some(-5.0)).unwrap();
    c.fill_text("x", 10.0, 40.0, Some(f64::NAN)).unwrap();
    c.fill_text("x", f64::NAN, 40.0, None).unwrap();
    assert!(ink(&c, 0).is_none());
}

#[test]
fn letter_and_word_spacing_change_the_width() {
    let mut c = canvas(10, 10);
    c.set_font("40px DejaVu Sans");
    let base = c.measure_text("a b c").unwrap().width;
    c.set_letter_spacing(5.0);
    let spaced = c.measure_text("a b c").unwrap().width;
    assert!((spaced - base - 25.0).abs() < 1.0, "{spaced} vs {base}");
    c.set_letter_spacing(0.0);
    c.set_word_spacing(10.0);
    let words = c.measure_text("a b c").unwrap().width;
    assert!((words - base - 20.0).abs() < 1.0, "{words} vs {base}");
}

#[test]
fn newlines_and_tabs_are_spaces() {
    let mut c = canvas(10, 10);
    c.set_font("30px DejaVu Sans");
    let spaced = c.measure_text("a b").unwrap().width;
    assert_eq!(c.measure_text("a\nb").unwrap().width, spaced);
    assert_eq!(c.measure_text("a\tb").unwrap().width, spaced);
}

#[test]
fn unknown_family_falls_back_to_a_registered_font() {
    let mut c = canvas(10, 10);
    c.set_font("40px DejaVu Sans");
    let reference = c.measure_text("Fallback").unwrap().width;
    c.set_font("40px 'No Such Family', serif");
    assert!((c.measure_text("Fallback").unwrap().width - reference).abs() < 0.01);
}

#[test]
fn invalid_font_strings_are_ignored() {
    let mut c = canvas(10, 10);
    assert!(c.set_font("bold 20px DejaVu Sans"));
    assert!(!c.set_font("nonsense"));
    assert_eq!(c.font(), "bold 20px \"DejaVu Sans\"");
    assert!(!c.set_text_align("middle"));
    assert!(!c.set_text_baseline("center"));
    assert!(!c.set_direction("up"));
    assert_eq!(c.text_align(), "start");
    assert_eq!(c.text_baseline(), "alphabetic");
    assert_eq!(c.direction(), "inherit");
}

#[test]
fn stroke_text_outlines_the_glyphs() {
    let mut c = canvas(120, 220);
    c.set_font("200px DejaVu Sans");
    c.set_line_width(2.0);
    c.stroke_text("l", 20.0, 180.0, None).unwrap();
    let data = rgba(&c);
    let (x0, _, x1, _) = ink(&c, 0).unwrap();
    let mid = (x0 + x1) / 2;
    assert_eq!(alpha_at(&data, 120, mid, 100), 0, "the inside of a stem stays empty");
    assert!(alpha_at(&data, 120, x0, 100) > 0 || alpha_at(&data, 120, x0 + 1, 100) > 0);
}

#[test]
fn text_follows_the_transform_and_style() {
    let mut c = canvas(200, 120);
    c.set_font("30px DejaVu Sans");
    c.fill_text("HH", 10.0, 50.0, None).unwrap();
    let small = ink(&c, 0).unwrap();
    let mut d = canvas(200, 120);
    d.set_font("30px DejaVu Sans");
    d.scale(2.0, 2.0);
    d.set_fill_style(Style::Color(Rgba::parse("red").unwrap()));
    d.fill_text("HH", 5.0, 25.0, None).unwrap();
    let big = ink(&d, 0).unwrap();
    assert!(((big.2 - big.0) as f64 / (small.2 - small.0) as f64 - 2.0).abs() < 0.1);
    let data = rgba(&d);
    let i = ((big.3 * 200 + big.0 + 3) * 4) as usize;
    assert_eq!(&data[i..i + 4], &[255, 0, 0, 255]);
}

#[test]
fn zero_size_text_and_zero_size_canvas() {
    let mut c = canvas(60, 40);
    c.set_font("0px DejaVu Sans");
    c.fill_text("x", 5.0, 20.0, None).unwrap();
    assert!(ink(&c, 0).is_none());
    let mut z = canvas(0, 0);
    z.set_font("20px DejaVu Sans");
    z.fill_text("x", 0.0, 0.0, None).unwrap();
}

fn png_2x2() -> Vec<u8> {
    let pixels = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255];
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, 2, 2);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(&pixels).unwrap();
    w.finish().unwrap();
    out
}

fn px(c: &Canvas, x: u32, y: u32) -> [u8; 4] {
    let d = rgba(c);
    let i = ((y * c.width() + x) * 4) as usize;
    [d[i], d[i + 1], d[i + 2], d[i + 3]]
}

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

#[test]
fn nearest_upscale_gives_exact_blocks() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(8, 8);
    c.set_image_smoothing_enabled(false);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 8.0, 8.0);
    assert_eq!(px(&c, 1, 1), RED);
    assert_eq!(px(&c, 6, 1), GREEN);
    assert_eq!(px(&c, 1, 6), BLUE);
    assert_eq!(px(&c, 6, 6), WHITE);
    assert_eq!(px(&c, 3, 3), RED);
    assert_eq!(px(&c, 4, 4), WHITE);
}

#[test]
fn one_to_one_draw_copies_pixels() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(4, 4);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0);
    assert_eq!(px(&c, 1, 1), RED);
    assert_eq!(px(&c, 2, 1), GREEN);
    assert_eq!(px(&c, 1, 2), BLUE);
    assert_eq!(px(&c, 2, 2), WHITE);
    assert_eq!(px(&c, 0, 0)[3], 0);
    assert_eq!(px(&c, 3, 3)[3], 0);
}

#[test]
fn source_rectangle_crops() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(4, 4);
    c.set_image_smoothing_enabled(false);
    c.draw_image(&img, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 4.0, 4.0);
    assert_eq!(px(&c, 1, 1), GREEN);
    assert_eq!(px(&c, 2, 3), WHITE);
    assert_eq!(px(&c, 0, 3), WHITE);
}

#[test]
fn negative_destination_width_mirrors() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(4, 2);
    c.set_image_smoothing_enabled(false);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 4.0, 0.0, -4.0, 2.0);
    assert_eq!(px(&c, 0, 0), GREEN);
    assert_eq!(px(&c, 3, 0), RED);
}

#[test]
fn source_outside_the_image_shrinks_the_destination() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(8, 4);
    c.set_image_smoothing_enabled(false);
    // source x from -2 to 2 maps to 0..8, only the half that overlaps the image is drawn
    c.draw_image(&img, -2.0, 0.0, 4.0, 2.0, 0.0, 0.0, 8.0, 4.0);
    assert_eq!(px(&c, 1, 1)[3], 0);
    assert_eq!(px(&c, 3, 1)[3], 0);
    assert_eq!(px(&c, 5, 1), RED);
    assert_eq!(px(&c, 7, 1), GREEN);
    let mut none = canvas(8, 4);
    none.draw_image(&img, 5.0, 5.0, 2.0, 2.0, 0.0, 0.0, 8.0, 4.0);
    assert!(rgba(&none).iter().all(|b| *b == 0));
}

#[test]
fn degenerate_arguments_draw_nothing() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(4, 4);
    c.draw_image(&img, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 4.0, 4.0);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 0.0, 4.0);
    c.draw_image(&img, f64::NAN, 0.0, 2.0, 2.0, 0.0, 0.0, 4.0, 4.0);
    assert!(rgba(&c).iter().all(|b| *b == 0));
}

#[test]
fn alpha_clip_and_composite_apply_to_images() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = canvas(4, 4);
    c.set_image_smoothing_enabled(false);
    c.set_global_alpha(0.5);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 4.0, 4.0);
    let p = px(&c, 0, 0);
    assert!(p[3] >= 127 && p[3] <= 129, "{p:?}");

    let mut d = canvas(4, 4);
    d.set_image_smoothing_enabled(false);
    d.rect(0.0, 0.0, 2.0, 4.0);
    d.clip(easelkit_core::FillRule::Winding);
    d.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 4.0, 4.0);
    assert_eq!(px(&d, 1, 1), RED);
    assert_eq!(px(&d, 3, 1)[3], 0);

    let mut e = canvas(4, 4);
    e.set_image_smoothing_enabled(false);
    e.set_global_composite_operation("copy");
    e.set_fill_style(Style::Color(Rgba::BLACK));
    e.fill_rect(0.0, 0.0, 4.0, 4.0);
    e.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 2.0, 2.0);
    assert_eq!(px(&e, 3, 3)[3], 0, "copy clears outside the drawn rectangle");
}

#[test]
fn smoothing_blends_neighbours_and_nearest_does_not() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut smooth = canvas(16, 16);
    smooth.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 16.0, 16.0);
    let mid = px(&smooth, 8, 3);
    assert!(mid[0] > 20 && mid[0] < 235 && mid[1] > 20 && mid[1] < 235, "{mid:?}");
    let mut sharp = canvas(16, 16);
    sharp.set_image_smoothing_enabled(false);
    sharp.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 16.0, 16.0);
    let p = px(&sharp, 8, 3);
    assert!(p == RED || p == GREEN, "{p:?}");
    assert!(smooth.set_image_smoothing_quality("high"));
    assert!(!smooth.set_image_smoothing_quality("best"));
    assert_eq!(smooth.image_smoothing_quality(), "high");
}

#[test]
fn large_reductions_average_instead_of_aliasing() {
    let mut source = canvas(64, 64);
    source.set_fill_style(Style::Color(Rgba::BLACK));
    for y in 0..64 {
        for x in 0..64 {
            if (x + y) % 2 == 0 {
                source.fill_rect(x as f64, y as f64, 1.0, 1.0);
            }
        }
    }
    let bitmap = source.to_bitmap().unwrap();
    let mut c = canvas(8, 8);
    c.draw_image(&bitmap, 0.0, 0.0, 64.0, 64.0, 0.0, 0.0, 8.0, 8.0);
    let p = px(&c, 4, 4);
    assert!(p[3] > 110 && p[3] < 146, "checkerboard should average to half coverage, got {p:?}");
}

#[test]
fn canvas_can_be_a_source() {
    let mut a = canvas(4, 4);
    a.set_fill_style(Style::Color(Rgba::parse("red").unwrap()));
    a.fill_rect(0.0, 0.0, 4.0, 4.0);
    let bitmap = a.to_bitmap().unwrap();
    let mut b = canvas(10, 10);
    b.draw_image(&bitmap, 0.0, 0.0, 4.0, 4.0, 3.0, 3.0, 4.0, 4.0);
    assert_eq!(px(&b, 4, 4), RED);
    assert_eq!(px(&b, 1, 1)[3], 0);
    assert!(canvas(0, 5).to_bitmap().is_err());
}

#[test]
fn jpeg_gif_and_webp_decode() {
    let mut source = canvas(16, 16);
    source.set_fill_style(Style::Color(Rgba::parse("rgb(200, 30, 30)").unwrap()));
    source.fill_rect(0.0, 0.0, 16.0, 16.0);
    let jpeg = source.snapshot().encode(easelkit_core::ImageFormat::Jpeg { quality: 95 }).unwrap();
    let b = Bitmap::decode(&jpeg).unwrap();
    assert_eq!((b.width(), b.height()), (16, 16));
    let d = b.pixmap().data();
    assert!((d[0] as i32 - 200).abs() < 8 && (d[1] as i32 - 30).abs() < 8);

    let gif = b64("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7");
    let g = Bitmap::decode(&gif).unwrap();
    assert_eq!((g.width(), g.height()), (1, 1));

    let webp = b64("UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==");
    let w = Bitmap::decode(&webp).unwrap();
    assert_eq!((w.width(), w.height()), (1, 1));
}

fn b64(s: &str) -> Vec<u8> {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes().filter(|c| *c != b'=') {
        acc = (acc << 6) | T.iter().position(|t| *t == c).unwrap() as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

#[test]
fn svg_text_uses_registered_fonts() {
    setup();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="30"><text x="2" y="22" font-family="DejaVu Sans" font-size="20">Hi</text></svg>"#;
    let img = Bitmap::decode(svg.as_bytes()).unwrap();
    assert_eq!((img.width(), img.height()), (80, 30));
    assert!(img.pixmap().data().as_chunks::<4>().0.iter().any(|p| p[3] > 200));
}

#[test]
fn cached_glyph_path_stays_close_to_outline_fill() {
    let draw = |tilt: f64| {
        let mut c = canvas(300, 60);
        c.set_font("28px DejaVu Sans");
        c.set_fill_style(Style::Color(Rgba::BLACK));
        // A rotation this small leaves the pixels alone but sends the text down the outline path.
        c.rotate(tilt);
        c.fill_text("Glyph cache 0123", 10.3, 40.4, None).unwrap();
        rgba(&c)
    };
    let (fast, exact) = (draw(0.0), draw(1e-12));
    let total: u64 = fast.iter().zip(&exact).map(|(a, b)| a.abs_diff(*b) as u64).sum();
    let ink: u64 = exact.iter().map(|v| *v as u64).sum();
    assert!(ink > 0);
    assert!((total as f64) < ink as f64 * 0.25, "difference {total} against ink {ink}");
}
