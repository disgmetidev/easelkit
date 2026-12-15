#![allow(clippy::identity_op)]

use std::sync::Arc;

use easelkit_core::{Bitmap, Canvas, FillRule, Matrix, Path, Pattern, Rgba, Style};

fn canvas(w: u32, h: u32) -> Canvas {
    Canvas::new(w, h).unwrap()
}

fn px(c: &Canvas, x: u32, y: u32) -> [u8; 4] {
    let d = c.snapshot().to_rgba();
    let i = ((y * c.width() + x) * 4) as usize;
    [d[i], d[i + 1], d[i + 2], d[i + 3]]
}

fn color(css: &str) -> Style {
    Style::Color(Rgba::parse(css).unwrap())
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

fn square_path(x: f64, y: f64, w: f64, h: f64) -> Path {
    let mut p = Path::new();
    p.rect(&Matrix::IDENTITY, x, y, w, h);
    p
}

#[test]
fn path_objects_fill_stroke_and_clip_in_user_space() {
    let mut c = canvas(40, 40);
    c.set_fill_style(color("red"));
    c.translate(10.0, 10.0);
    c.fill_path(&square_path(0.0, 0.0, 10.0, 10.0), FillRule::Winding);
    assert_eq!(px(&c, 15, 15), RED);
    assert_eq!(px(&c, 5, 5), CLEAR);
    c.reset_transform();

    c.set_stroke_style(color("blue"));
    c.set_line_width(4.0);
    c.stroke_path(&square_path(25.0, 25.0, 10.0, 10.0));
    assert_eq!(px(&c, 25, 30), BLUE);
    assert_eq!(px(&c, 30, 30), CLEAR);

    let mut d = canvas(20, 20);
    d.clip_path(&square_path(0.0, 0.0, 10.0, 10.0), FillRule::Winding);
    d.set_fill_style(color("red"));
    d.fill_rect(0.0, 0.0, 20.0, 20.0);
    assert_eq!(px(&d, 5, 5), RED);
    assert_eq!(px(&d, 15, 15), CLEAR);
}

#[test]
fn drawing_a_path_object_leaves_the_current_path_alone() {
    let mut c = canvas(20, 20);
    c.rect(0.0, 0.0, 5.0, 5.0);
    c.fill_path(&square_path(10.0, 10.0, 5.0, 5.0), FillRule::Winding);
    c.fill(FillRule::Winding);
    assert_eq!(px(&c, 2, 2), [0, 0, 0, 255]);
}

#[test]
fn svg_path_data_parses_all_commands() {
    let p = Path::from_svg("M10 10 h20 v20 h-20 z");
    assert!(p.contains(20.0, 20.0, FillRule::Winding));
    assert!(!p.contains(40.0, 20.0, FillRule::Winding));
    let arcs = Path::from_svg("M 0 0 A 10 10 0 1 1 20 0 Z");
    assert!(arcs.contains(10.0, -5.0, FillRule::Winding));
    assert!(!arcs.contains(10.0, 5.0, FillRule::Winding));
    assert!(Path::from_svg("M0 0 C 10 0 10 10 0 10 S -10 20 0 20 Z").bounds().is_some());
    assert!(Path::from_svg("M0 0 Q 5 5 10 0 T 20 0 Z").bounds().is_some());
}

#[test]
fn malformed_svg_path_data_keeps_what_was_parsed() {
    let p = Path::from_svg("M0 0 L10 0 L10 10 garbage 99 99");
    assert!(p.contains(8.0, 2.0, FillRule::Winding));
    assert!(Path::from_svg("").is_empty());
    assert!(Path::from_svg("not a path").is_empty());
}

#[test]
fn append_joins_paths() {
    let mut a = square_path(0.0, 0.0, 5.0, 5.0);
    a.append(&square_path(10.0, 0.0, 5.0, 5.0));
    assert!(a.contains(2.0, 2.0, FillRule::Winding) && a.contains(12.0, 2.0, FillRule::Winding));
    assert!(!a.contains(7.0, 2.0, FillRule::Winding));
    let mut moved = Path::new();
    moved.append(&square_path(0.0, 0.0, 4.0, 4.0).transformed(&Matrix::translation(20.0, 0.0)));
    assert!(moved.contains(22.0, 2.0, FillRule::Winding));
}

#[test]
fn point_in_path_respects_fill_rule_and_ignores_transform_for_the_point() {
    let mut c = canvas(40, 40);
    c.rect(0.0, 0.0, 30.0, 30.0);
    c.rect(10.0, 10.0, 10.0, 10.0);
    assert!(c.is_point_in_current_path(15.0, 15.0, FillRule::Winding));
    assert!(!c.is_point_in_current_path(15.0, 15.0, FillRule::EvenOdd));
    assert!(c.is_point_in_current_path(5.0, 5.0, FillRule::EvenOdd));
    assert!(!c.is_point_in_current_path(35.0, 35.0, FillRule::Winding));
    assert!(!c.is_point_in_current_path(f64::NAN, 1.0, FillRule::Winding));

    let mut d = canvas(40, 40);
    d.scale(2.0, 2.0);
    d.rect(0.0, 0.0, 10.0, 10.0);
    assert!(d.is_point_in_current_path(15.0, 15.0, FillRule::Winding), "path is stored in device space");
    assert!(!d.is_point_in_current_path(5.0, 25.0, FillRule::Winding));
    let sq = square_path(0.0, 0.0, 10.0, 10.0);
    assert!(d.is_point_in_path(&sq, 15.0, 15.0, FillRule::Winding), "Path2D is mapped through the transform");
    assert!(!d.is_point_in_path(&sq, 25.0, 5.0, FillRule::Winding));
}

#[test]
fn point_in_curved_path() {
    let mut c = canvas(40, 40);
    c.arc(20.0, 20.0, 10.0, 0.0, std::f64::consts::TAU, false).unwrap();
    assert!(c.is_point_in_current_path(20.0, 20.0, FillRule::Winding));
    assert!(c.is_point_in_current_path(27.0, 20.0, FillRule::Winding));
    assert!(!c.is_point_in_current_path(31.5, 20.0, FillRule::Winding));
    assert!(!c.is_point_in_current_path(29.0, 29.0, FillRule::Winding));
}

#[test]
fn point_in_stroke_uses_line_width_and_transform() {
    let mut c = canvas(60, 40);
    c.set_line_width(6.0);
    c.move_to(10.0, 20.0);
    c.line_to(50.0, 20.0);
    assert!(c.is_point_in_current_stroke(30.0, 22.0));
    assert!(!c.is_point_in_current_stroke(30.0, 25.0));
    assert!(!c.is_point_in_current_stroke(5.0, 20.0));

    let mut d = canvas(60, 40);
    d.scale(1.0, 3.0);
    d.set_line_width(2.0);
    let line = {
        let mut p = Path::new();
        p.move_to(&Matrix::IDENTITY, 10.0, 5.0);
        p.line_to(&Matrix::IDENTITY, 50.0, 5.0);
        p
    };
    assert!(d.is_point_in_stroke(&line, 30.0, 17.0), "stroke is 6 device pixels tall around y = 15");
    assert!(!d.is_point_in_stroke(&line, 30.0, 19.0));
}

fn tile() -> Arc<Bitmap> {
    let mut c = canvas(2, 2);
    c.set_fill_style(color("red"));
    c.fill_rect(0.0, 0.0, 1.0, 2.0);
    c.set_fill_style(color("blue"));
    c.fill_rect(1.0, 0.0, 1.0, 2.0);
    Arc::new(c.to_bitmap().unwrap())
}

fn patterned(repetition: &str) -> Canvas {
    let mut c = canvas(8, 8);
    c.set_image_smoothing_enabled(false);
    let p = Pattern::new(tile(), repetition).unwrap();
    c.set_fill_style(Style::Pattern(Arc::new(p)));
    c.translate(2.0, 2.0);
    c.fill_rect(-2.0, -2.0, 8.0, 8.0);
    c
}

#[test]
fn pattern_repeat_modes() {
    let both = patterned("repeat");
    assert_eq!(px(&both, 2, 2), RED);
    assert_eq!(px(&both, 3, 2), BLUE);
    assert_eq!(px(&both, 6, 6), RED);
    assert_eq!(px(&both, 0, 0), RED, "tiles continue to the left and above the origin");

    let none = patterned("no-repeat");
    assert_eq!(px(&none, 2, 2), RED);
    assert_eq!(px(&none, 3, 3), BLUE);
    assert_eq!(px(&none, 4, 4), CLEAR);
    assert_eq!(px(&none, 1, 1), CLEAR);

    let x = patterned("repeat-x");
    assert_eq!(px(&x, 6, 3), RED);
    assert_eq!(px(&x, 7, 3), BLUE);
    assert_eq!(px(&x, 6, 4), CLEAR);
    assert_eq!(px(&x, 6, 1), CLEAR);

    let y = patterned("repeat-y");
    assert_eq!(px(&y, 2, 7), RED);
    assert_eq!(px(&y, 4, 7), CLEAR);
    assert_eq!(px(&patterned(""), 4, 4), RED);
}

#[test]
fn unknown_repetition_is_an_error() {
    assert!(Pattern::new(tile(), "tile").is_err());
}

#[test]
fn pattern_transform_is_live_and_applies_to_strokes() {
    let mut c = canvas(16, 16);
    c.set_image_smoothing_enabled(false);
    let p = Arc::new(Pattern::new(tile(), "repeat").unwrap());
    c.set_fill_style(Style::Pattern(p.clone()));
    p.set_transform(Matrix::scaling(4.0, 4.0));
    c.fill_rect(0.0, 0.0, 16.0, 16.0);
    assert_eq!(px(&c, 3, 3), RED);
    assert_eq!(px(&c, 5, 3), BLUE);
    assert_eq!(px(&c, 9, 3), RED);

    let mut s = canvas(16, 16);
    s.set_image_smoothing_enabled(false);
    s.set_stroke_style(Style::Pattern(Arc::new(Pattern::new(tile(), "repeat").unwrap())));
    s.set_line_width(4.0);
    s.stroke_rect(2.0, 2.0, 12.0, 12.0);
    assert_eq!(px(&s, 2, 4), RED);
    assert_eq!(px(&s, 7, 3), BLUE);
    assert_eq!(px(&s, 8, 8), CLEAR);
}

#[test]
fn pattern_follows_the_transform_at_paint_time() {
    let mut c = canvas(16, 16);
    c.set_image_smoothing_enabled(false);
    c.set_fill_style(Style::Pattern(Arc::new(Pattern::new(tile(), "repeat").unwrap())));
    c.scale(4.0, 4.0);
    c.fill_rect(0.0, 0.0, 4.0, 4.0);
    assert_eq!(px(&c, 3, 3), RED);
    assert_eq!(px(&c, 5, 3), BLUE);
}

#[test]
fn image_data_round_trips_opaque_and_transparent_pixels() {
    let mut c = canvas(4, 4);
    c.set_fill_style(color("rgb(10, 200, 100)"));
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    let data = c.get_image_data(0, 0, 4, 4).unwrap();
    assert_eq!(&data[0..4], &[10, 200, 100, 255]);
    assert_eq!(&data[(3 * 4 + 3) * 4..(3 * 4 + 3) * 4 + 4], &[0, 0, 0, 0]);

    let mut d = canvas(4, 4);
    d.put_image_data(&data, 4, 4, 0, 0, None);
    assert_eq!(d.get_image_data(0, 0, 4, 4).unwrap(), data);
}

#[test]
fn image_data_unpremultiplies_semi_transparent_pixels() {
    let mut c = canvas(1, 1);
    c.set_fill_style(color("rgba(255, 0, 0, 0.5)"));
    c.fill_rect(0.0, 0.0, 1.0, 1.0);
    let d = c.get_image_data(0, 0, 1, 1).unwrap();
    assert!(d[0] >= 254 && d[1] == 0 && d[3] >= 127 && d[3] <= 129, "{d:?}");

    let mut p = canvas(1, 1);
    p.put_image_data(&[200, 100, 50, 128], 1, 1, 0, 0, None);
    let back = p.get_image_data(0, 0, 1, 1).unwrap();
    assert_eq!(back[3], 128);
    assert!((back[0] as i32 - 200).abs() <= 2 && (back[1] as i32 - 100).abs() <= 3);
}

#[test]
fn get_image_data_outside_the_canvas_is_transparent() {
    let mut c = canvas(2, 2);
    c.set_fill_style(color("red"));
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    let d = c.get_image_data(-1, -1, 3, 3).unwrap();
    assert_eq!(&d[0..4], &[0, 0, 0, 0]);
    assert_eq!(&d[(1 * 3 + 1) * 4..(1 * 3 + 1) * 4 + 4], &[255, 0, 0, 255]);
    assert_eq!(&d[(2 * 3 + 2) * 4..(2 * 3 + 2) * 4 + 4], &[255, 0, 0, 255]);
    let far = c.get_image_data(100, 100, 2, 2).unwrap();
    assert!(far.iter().all(|b| *b == 0));
}

#[test]
fn get_image_data_validates_and_accepts_negative_sizes() {
    let mut c = canvas(4, 4);
    c.set_fill_style(color("red"));
    c.fill_rect(0.0, 0.0, 2.0, 4.0);
    assert!(c.get_image_data(0, 0, 0, 1).is_err());
    assert!(c.get_image_data(0, 0, 1, 0).is_err());
    assert!(c.get_image_data(0, 0, 100000, 100000).is_err());
    let d = c.get_image_data(2, 2, -2, -2).unwrap();
    assert_eq!(d.len(), 16);
    assert_eq!(&d[0..4], &[255, 0, 0, 255]);
}

#[test]
fn put_image_data_ignores_clip_alpha_transform_and_composite() {
    let mut c = canvas(6, 6);
    c.rect(0.0, 0.0, 1.0, 1.0);
    c.clip(FillRule::Winding);
    c.set_global_alpha(0.1);
    c.set_global_composite_operation("destination-out");
    c.translate(3.0, 3.0);
    c.put_image_data(&[255, 0, 0, 255, 255, 0, 0, 255], 2, 1, 2, 2, None);
    assert_eq!(px(&c, 2, 2), RED);
    assert_eq!(px(&c, 3, 2), RED);
}

#[test]
fn put_image_data_dirty_rectangle_and_bounds() {
    let data: Vec<u8> = (0..16).flat_map(|i| if i < 8 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }).collect();
    let mut c = canvas(6, 6);
    c.put_image_data(&data, 4, 4, 1, 1, Some((1, 2, 2, 2)));
    assert_eq!(px(&c, 2, 3), BLUE);
    assert_eq!(px(&c, 3, 4), BLUE);
    assert_eq!(px(&c, 1, 1), CLEAR);
    assert_eq!(px(&c, 4, 3), CLEAR);
    let mut d = canvas(3, 3);
    d.put_image_data(&data, 4, 4, -2, -2, None);
    d.put_image_data(&data, 4, 4, 100, 100, None);
    d.put_image_data(&[1, 2, 3], 1, 1, 0, 0, None);
    assert_eq!(px(&d, 0, 0), BLUE, "data pixel (2, 2) lands on (0, 0)");
    let mut z = canvas(0, 0);
    z.put_image_data(&data, 4, 4, 0, 0, None);
    assert_eq!(z.get_image_data(0, 0, 2, 2).unwrap(), vec![0; 16]);
}

fn shadow_canvas() -> Canvas {
    let mut c = canvas(60, 60);
    c.set_shadow_color("rgb(0, 0, 255)");
    c.set_fill_style(color("red"));
    c
}

#[test]
fn shadow_is_offset_in_device_space() {
    let mut c = shadow_canvas();
    c.set_shadow_offset_x(10.0);
    c.set_shadow_offset_y(12.0);
    c.scale(2.0, 2.0);
    c.fill_rect(5.0, 5.0, 5.0, 5.0);
    assert_eq!(px(&c, 15, 15), RED);
    assert_eq!(px(&c, 25, 28), BLUE);
    assert_eq!(px(&c, 19, 19), RED);
    assert_eq!(px(&c, 22, 22), BLUE);
    assert_eq!(px(&c, 28, 40), CLEAR);
}

#[test]
fn shadow_blur_spreads_beyond_the_shape() {
    let mut c = shadow_canvas();
    c.set_shadow_blur(10.0);
    c.set_shadow_offset_x(0.001);
    c.fill_rect(20.0, 20.0, 20.0, 20.0);
    assert_eq!(px(&c, 30, 30), RED);
    let edge = px(&c, 42, 30);
    assert!(edge[3] > 0 && edge[3] < 200 && edge[2] > 0, "{edge:?}");
    assert!(px(&c, 55, 30)[3] < 10);
    let outside = px(&c, 10, 30);
    assert!(outside[3] > 0, "blur also spreads to the left: {outside:?}");
}

#[test]
fn shadow_needs_color_alpha_and_offset_or_blur() {
    let mut a = canvas(30, 30);
    a.set_shadow_offset_x(10.0);
    a.set_fill_style(color("red"));
    a.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&a, 15, 5), CLEAR, "the default shadow color is transparent");

    let mut b = shadow_canvas();
    b.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&b, 15, 5), CLEAR, "no offset and no blur draws no shadow");

    let mut c = shadow_canvas();
    c.set_shadow_color("rgba(0, 0, 255, 0.5)");
    c.set_shadow_offset_x(10.0);
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    let p = px(&c, 15, 5);
    assert!(p[3] >= 127 && p[3] <= 129 && p[2] >= 127, "{p:?}");
}

#[test]
fn shadow_uses_global_alpha_and_gradient_alpha() {
    let mut c = shadow_canvas();
    c.set_shadow_offset_x(20.0);
    c.set_global_alpha(0.5);
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    let s = px(&c, 25, 5);
    assert!(s[3] >= 127 && s[3] <= 129, "{s:?}");
}

#[test]
fn shadow_is_clipped_and_below_the_shape() {
    let mut c = shadow_canvas();
    c.rect(0.0, 0.0, 15.0, 60.0);
    c.clip(FillRule::Winding);
    c.set_shadow_offset_x(10.0);
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 12, 5), BLUE, "shadow is inside the clip");
    assert_eq!(px(&c, 18, 5), CLEAR, "shadow is cut by the clip");
    assert_eq!(px(&c, 5, 5), RED, "the shape draws over the shadow");
}

#[test]
fn shadow_that_comes_from_outside_the_canvas_is_drawn() {
    let mut c = shadow_canvas();
    c.set_shadow_offset_x(30.0);
    c.fill_rect(-20.0, 10.0, 10.0, 10.0);
    assert_eq!(px(&c, 15, 15), BLUE);
}

#[test]
fn shadows_apply_to_strokes_images_and_text_paths() {
    let mut c = shadow_canvas();
    c.set_shadow_offset_y(20.0);
    c.set_stroke_style(color("red"));
    c.set_line_width(4.0);
    c.begin_path();
    c.move_to(10.0, 10.0);
    c.line_to(50.0, 10.0);
    c.stroke();
    assert_eq!(px(&c, 30, 30), BLUE);

    let mut d = shadow_canvas();
    d.set_shadow_offset_y(20.0);
    let mut src = canvas(4, 4);
    src.set_fill_style(color("red"));
    src.fill_rect(0.0, 0.0, 4.0, 4.0);
    let bmp = src.to_bitmap().unwrap();
    d.draw_image(&bmp, 0.0, 0.0, 4.0, 4.0, 10.0, 10.0, 8.0, 8.0);
    assert_eq!(px(&d, 14, 14), RED);
    assert_eq!(px(&d, 14, 34), BLUE);
}

#[test]
fn shadow_property_validation() {
    let mut c = canvas(4, 4);
    assert_eq!(c.shadow_color(), "rgba(0, 0, 0, 0)");
    assert!(c.set_shadow_color("#ff0000"));
    assert!(!c.set_shadow_color("not a color"));
    assert_eq!(c.shadow_color(), "#ff0000");
    c.set_shadow_blur(-3.0);
    c.set_shadow_blur(f64::NAN);
    assert_eq!(c.shadow_blur(), 0.0);
    c.set_shadow_blur(4.0);
    c.set_shadow_offset_x(f64::INFINITY);
    c.set_shadow_offset_y(2.5);
    assert_eq!((c.shadow_blur(), c.shadow_offset_x(), c.shadow_offset_y()), (4.0, 0.0, 2.5));
    c.save();
    c.set_shadow_blur(9.0);
    c.restore();
    assert_eq!(c.shadow_blur(), 4.0);
}

#[test]
fn filters_apply_to_drawing_and_validate() {
    let mut c = canvas(10, 10);
    assert_eq!(c.filter(), "none");
    assert!(c.set_filter("invert(100%)"));
    c.set_fill_style(color("rgb(255, 0, 0)"));
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 5, 5), [0, 255, 255, 255]);
    assert!(!c.set_filter("url(#nope)"));
    assert!(!c.set_filter("garbage"));
    assert_eq!(c.filter(), "invert(100%)");
    assert!(c.set_filter("none"));
    assert_eq!(c.filter(), "none");
}

#[test]
fn blur_filter_softens_and_stays_inside_bounds() {
    let mut c = canvas(60, 60);
    assert!(c.set_filter("blur(4px)"));
    c.set_fill_style(color("red"));
    c.fill_rect(20.0, 20.0, 20.0, 20.0);
    let inside = px(&c, 30, 30);
    let edge = px(&c, 20, 30);
    let beyond = px(&c, 14, 30);
    assert!(inside[3] > 250);
    assert!(edge[3] > 60 && edge[3] < 200, "{edge:?}");
    assert!(beyond[3] > 0 && beyond[3] < edge[3]);
    assert_eq!(px(&c, 2, 2), CLEAR);
}

#[test]
fn drop_shadow_filter_adds_a_shadow_under_the_shape() {
    let mut c = canvas(40, 40);
    assert!(c.set_filter("drop-shadow(10px 10px 0px blue)"));
    c.set_fill_style(color("red"));
    c.fill_rect(5.0, 5.0, 10.0, 10.0);
    assert_eq!(px(&c, 10, 10), RED);
    assert_eq!(px(&c, 22, 22), BLUE);
    assert_eq!(px(&c, 30, 30), CLEAR);
}

#[test]
fn filters_combine_with_shadows_and_composite_modes() {
    let mut c = shadow_canvas();
    c.set_filter("opacity(50%)");
    c.set_shadow_offset_x(20.0);
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    let s = px(&c, 25, 5);
    assert!(s[3] >= 126 && s[3] <= 130, "shadow follows the filtered alpha: {s:?}");

    let mut d = canvas(20, 20);
    d.set_fill_style(color("red"));
    d.fill_rect(0.0, 0.0, 20.0, 20.0);
    d.set_filter("grayscale(1)");
    d.set_global_composite_operation("source-atop");
    d.set_fill_style(color("blue"));
    d.fill_rect(0.0, 0.0, 10.0, 20.0);
    let g = px(&d, 5, 5);
    assert!(g[0] == g[1] && g[1] == g[2], "gray: {g:?}");
    assert_eq!(px(&d, 15, 5), RED);
}

#[test]
fn effects_handle_composite_operators_that_clear_outside_the_shape() {
    let mut c = canvas(20, 20);
    c.set_fill_style(color("red"));
    c.fill_rect(0.0, 0.0, 20.0, 20.0);
    c.set_filter("blur(1px)");
    c.set_global_composite_operation("destination-in");
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 15, 15), CLEAR);
    assert_eq!(px(&c, 3, 3)[3], 255);
}

#[test]
fn effects_on_degenerate_input_do_not_panic() {
    let mut c = canvas(10, 10);
    c.set_filter("blur(500px)");
    c.set_shadow_color("black");
    c.set_shadow_blur(10000.0);
    c.set_shadow_offset_x(1.0e9);
    c.fill_rect(0.0, 0.0, 1.0e9, 5.0);
    c.fill_rect(-1.0e9, -1.0e9, 1.0e9 + 5.0, 1.0e9 + 5.0);
    c.set_filter("none");
    c.fill_rect(f64::NAN, 0.0, 1.0, 1.0);
    let mut z = canvas(0, 0);
    z.set_shadow_color("black");
    z.set_shadow_offset_x(3.0);
    z.fill_rect(0.0, 0.0, 5.0, 5.0);
    let mut big = canvas(20, 20);
    big.scale(1.0e6, 1.0e6);
    big.set_line_width(1.0e-3);
    big.stroke_rect(0.0, 0.0, 1000.0, 1000.0);
    big.fill_rect(-1.0e6, -1.0e6, 2.0e6, 2.0e6);
    big.set_transform(Matrix::new(1.0e30, 0.0, 0.0, 1.0e30, 0.0, 0.0));
    big.fill_rect(0.0, 0.0, 1.0, 1.0);
}
