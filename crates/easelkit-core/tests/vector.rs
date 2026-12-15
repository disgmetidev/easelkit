use std::sync::Once;

use easelkit_core::{Bitmap, Canvas, Error, FaceOverrides, FillRule, Gradient, PdfInfo, Style, VectorKind, fonts};
use std::sync::{Arc, Mutex};

const FONT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/fixtures/fonts/");

fn setup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let data = std::fs::read(format!("{FONT_DIR}DejaVuSans.ttf")).unwrap();
        fonts().register(data, &FaceOverrides::default()).unwrap();
    });
}

fn png_2x2() -> Vec<u8> {
    let pixels = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128];
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, 2, 2);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(&pixels).unwrap();
    w.finish().unwrap();
    out
}

fn gradient(g: Gradient, stops: &[(f64, &str)]) -> Style {
    let mut g = g;
    for (o, c) in stops {
        g.add_color_stop(*o, c).unwrap();
    }
    Style::Gradient(Arc::new(Mutex::new(g)))
}

fn color(css: &str) -> Style {
    Style::Color(easelkit_core::Rgba::parse(css).unwrap())
}

fn scene(c: &mut Canvas) {
    let img = Bitmap::decode(&png_2x2()).unwrap();

    c.set_fill_style(color("#2060c0"));
    c.fill_rect(5.0, 5.0, 40.0, 30.0);

    c.set_fill_style(gradient(Gradient::linear(50.0, 0.0, 95.0, 0.0).unwrap(), &[(0.0, "#ff0000"), (0.5, "#ffff00"), (1.0, "#00a000")]));
    c.fill_rect(50.0, 5.0, 45.0, 30.0);

    c.set_fill_style(gradient(
        Gradient::radial(25.0, 60.0, 2.0, 25.0, 60.0, 20.0).unwrap(),
        &[(0.0, "rgba(255,0,0,1)"), (1.0, "rgba(0,0,255,0)")],
    ));
    c.fill_rect(5.0, 40.0, 40.0, 40.0);

    c.save();
    c.begin_path();
    c.arc(75.0, 60.0, 18.0, 0.0, std::f64::consts::TAU, false).unwrap();
    c.clip(FillRule::Winding);
    c.set_fill_style(color("#ffa000"));
    c.fill_rect(50.0, 40.0, 50.0, 25.0);
    c.set_global_alpha(0.5);
    c.set_fill_style(color("#000000"));
    c.fill_rect(60.0, 55.0, 30.0, 30.0);
    c.restore();

    c.save();
    c.translate(100.0, 20.0);
    c.scale(1.5, 0.8);
    c.rotate(0.3);
    c.set_stroke_style(color("#800080"));
    c.set_line_width(4.0);
    c.set_line_dash(&[6.0, 3.0]);
    c.set_line_cap("round");
    c.begin_path();
    c.move_to(0.0, 0.0);
    c.line_to(30.0, 0.0);
    c.quadratic_curve_to(40.0, 20.0, 30.0, 40.0);
    c.stroke();
    c.restore();

    c.save();
    c.set_image_smoothing_enabled(false);
    c.set_global_alpha(0.8);
    c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, 110.0, 50.0, 30.0, 30.0);
    c.restore();

    c.begin_path();
    c.rect(150.0, 5.0, 30.0, 30.0);
    c.rect(158.0, 13.0, 14.0, 14.0);
    c.set_fill_style(color("#008080"));
    c.fill(FillRule::EvenOdd);
}

/// Mean absolute channel difference between two RGBA images of the same size.
fn difference(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x as f64 - *y as f64).abs()).sum::<f64>() / a.len() as f64
}

fn unpremultiplied(b: &Bitmap) -> Vec<u8> {
    let mut data = b.pixmap().data().to_vec();
    for px in data.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a != 0 && a != 255 {
            for ch in &mut px[..3] {
                *ch = ((*ch as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    data
}

#[test]
fn svg_output_renders_like_the_raster_canvas() {
    setup();
    let mut raster = Canvas::new(190, 90).unwrap();
    scene(&mut raster);
    let mut vector = Canvas::new_vector(190, 90, VectorKind::Svg).unwrap();
    scene(&mut vector);

    let svg = vector.document().unwrap().to_svg().unwrap();
    let text = String::from_utf8(svg.clone()).unwrap();
    assert!(text.starts_with("<svg "));
    assert!(text.contains("<linearGradient"));
    assert!(text.contains("<radialGradient"));
    assert!(text.contains("<clipPath"));
    assert!(text.contains("stroke-dasharray"));
    assert!(text.contains("fill-rule=\"evenodd\""));

    let back = Bitmap::decode(&svg).unwrap();
    assert_eq!((back.width(), back.height()), (190, 90));
    let want = raster.snapshot().to_rgba();
    let got = unpremultiplied(&back);
    let d = difference(&want, &got);
    assert!(d < 1.5, "svg and raster differ by {d} per channel on average");
}

#[test]
fn svg_text_is_written_as_outlines() {
    setup();
    let mut c = Canvas::new_vector(120, 40, VectorKind::Svg).unwrap();
    c.set_font("24px DejaVu Sans");
    c.fill_text("Hello", 4.0, 28.0, None).unwrap();
    let text = String::from_utf8(c.document().unwrap().to_svg().unwrap()).unwrap();
    assert!(!text.contains("<text"));
    assert!(text.contains("<path"));

    let mut raster = Canvas::new(120, 40).unwrap();
    raster.set_font("24px DejaVu Sans");
    raster.fill_text("Hello", 4.0, 28.0, None).unwrap();
    let back = Bitmap::decode(text.as_bytes()).unwrap();
    let d = difference(&raster.snapshot().to_rgba(), &unpremultiplied(&back));
    assert!(d < 1.0, "text differs by {d}");
}

#[test]
fn images_are_embedded_once() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = Canvas::new_vector(40, 40, VectorKind::Svg).unwrap();
    for i in 0..5 {
        c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, i as f64 * 8.0, 0.0, 8.0, 8.0);
    }
    let text = String::from_utf8(c.document().unwrap().to_svg().unwrap()).unwrap();
    assert_eq!(text.matches("data:image/png;base64").count(), 1);
    assert_eq!(text.matches("<use ").count(), 5);
}

#[test]
fn clear_rect_only_works_for_the_whole_page() {
    let mut c = Canvas::new_vector(20, 20, VectorKind::Svg).unwrap();
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert!(matches!(c.try_clear_rect(0.0, 0.0, 5.0, 5.0), Err(Error::NotImplemented(_))));
    c.try_clear_rect(0.0, 0.0, 20.0, 20.0).unwrap();
    let text = String::from_utf8(c.document().unwrap().to_svg().unwrap()).unwrap();
    assert!(!text.contains("<path"));
}

#[test]
fn unsupported_features_are_rejected() {
    let mut c = Canvas::new_vector(10, 10, VectorKind::Svg).unwrap();
    let conic = gradient(Gradient::conic(0.0, 5.0, 5.0).unwrap(), &[(0.0, "red"), (1.0, "blue")]);
    assert!(matches!(c.check_style(&conic), Err(Error::NotImplemented(_))));
    assert!(matches!(c.get_image_data(0, 0, 1, 1), Err(Error::NotImplemented(_))));
    assert!(matches!(c.to_bitmap(), Err(Error::NotImplemented(_))));
    assert!(matches!(c.add_page(None, None), Err(Error::NotImplemented(_))));

    let raster = Canvas::new(10, 10).unwrap();
    assert!(raster.check_style(&conic).is_ok());
    assert!(raster.document().is_err());
}

#[test]
fn resize_discards_the_recording() {
    let mut c = Canvas::new_vector(10, 10, VectorKind::Svg).unwrap();
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    c.resize(30, 20).unwrap();
    let text = String::from_utf8(c.document().unwrap().to_svg().unwrap()).unwrap();
    assert!(text.contains("width=\"30\" height=\"20\""));
    assert!(!text.contains("<path"));
}

#[test]
fn degenerate_paints_record_nothing() {
    let mut c = Canvas::new_vector(10, 10, VectorKind::Svg).unwrap();
    c.set_fill_style(color("rgba(0,0,0,0)"));
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    c.set_fill_style(gradient(Gradient::linear(1.0, 1.0, 1.0, 1.0).unwrap(), &[(0.0, "red"), (1.0, "blue")]));
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    c.set_fill_style(Style::Gradient(Arc::new(Mutex::new(Gradient::linear(0.0, 0.0, 5.0, 0.0).unwrap()))));
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    let text = String::from_utf8(c.document().unwrap().to_svg().unwrap()).unwrap();
    assert!(!text.contains("<path"));
}

#[test]
fn pdf_has_valid_structure() {
    setup();
    let mut c = Canvas::new_vector(190, 90, VectorKind::Pdf).unwrap();
    scene(&mut c);
    let info = PdfInfo {
        title: Some("Test title".into()),
        author: Some("Someone".into()),
        created: Some(1_700_000_000),
        ..PdfInfo::default()
    };
    let bytes = c.document().unwrap().to_pdf(&info).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.ends_with(b"%%EOF\n") || bytes.ends_with(b"%%EOF"));

    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    assert_eq!(doc.get_pages().len(), 1);
    let (_, page_id) = doc.get_pages().into_iter().next().unwrap();
    let page = doc.get_dictionary(page_id).unwrap();
    let media = page.get(b"MediaBox").unwrap().as_array().unwrap();
    assert_eq!(media[2].as_float().unwrap(), 190.0);
    assert_eq!(media[3].as_float().unwrap(), 90.0);

    let content = doc.get_page_content(page_id);
    let ops = lopdf::content::Content::decode(&content).unwrap();
    let names: Vec<&str> = ops.operations.iter().map(|o| o.operator.as_str()).collect();
    for needed in ["q", "Q", "cm", "f", "f*", "S", "W", "Do", "gs", "scn", "d"] {
        assert!(names.contains(&needed), "missing operator {needed}");
    }
    let depth = names.iter().fold(0i32, |d, n| match *n {
        "q" => d + 1,
        "Q" => d - 1,
        _ => d,
    });
    assert_eq!(depth, 0, "unbalanced q/Q");

    let info_id = doc.trailer.get(b"Info").unwrap().as_reference().unwrap();
    let info_dict = doc.get_dictionary(info_id).unwrap();
    assert!(info_dict.get(b"Title").is_ok());
    assert!(info_dict.get(b"CreationDate").is_ok());
}

#[test]
fn pdf_pages_can_differ_in_size() {
    let mut c = Canvas::new_vector(100, 50, VectorKind::Pdf).unwrap();
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    c.add_page(Some(30), Some(20)).unwrap();
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    c.add_page(None, None).unwrap();
    let bytes = c.document().unwrap().to_pdf(&PdfInfo::default()).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let sizes: Vec<(f32, f32)> = doc
        .get_pages()
        .values()
        .map(|id| {
            let m = doc.get_dictionary(*id).unwrap().get(b"MediaBox").unwrap().as_array().unwrap().clone();
            (m[2].as_float().unwrap(), m[3].as_float().unwrap())
        })
        .collect();
    assert_eq!(sizes, vec![(100.0, 50.0), (30.0, 20.0), (100.0, 50.0)]);
}

#[test]
fn pdf_rejects_empty_pages() {
    let c = Canvas::new_vector(0, 10, VectorKind::Pdf).unwrap();
    assert!(matches!(c.document().unwrap().to_pdf(&PdfInfo::default()), Err(Error::EmptyCanvas)));
}

#[test]
fn pdf_shares_images_between_draws() {
    let img = Bitmap::decode(&png_2x2()).unwrap();
    let mut c = Canvas::new_vector(40, 40, VectorKind::Pdf).unwrap();
    for i in 0..4 {
        c.draw_image(&img, 0.0, 0.0, 2.0, 2.0, i as f64 * 8.0, 0.0, 8.0, 8.0);
    }
    let bytes = c.document().unwrap().to_pdf(&PdfInfo::default()).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let images = doc
        .objects
        .values()
        .filter(|o| o.as_stream().map(|s| s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(b"Image")).unwrap_or(false))
        .count();
    // One image plus its soft mask, because the source has translucent pixels.
    assert_eq!(images, 2);
}


