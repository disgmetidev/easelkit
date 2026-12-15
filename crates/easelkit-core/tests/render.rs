use std::sync::{Arc, Mutex};

use easelkit_core::{Canvas, Error, FillRule, Gradient, Matrix, Rgba, Style};

fn px(c: &Canvas, x: u32, y: u32) -> [u8; 4] {
    let s = c.snapshot().to_rgba();
    let i = ((y * c.width() + x) * 4) as usize;
    [s[i], s[i + 1], s[i + 2], s[i + 3]]
}

fn color(c: &mut Canvas, css: &str) {
    c.set_fill_style(Style::Color(Rgba::parse(css).unwrap()));
}

fn near(a: [u8; 4], b: [u8; 4], tol: u8) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| x.abs_diff(*y) <= tol)
}

#[test]
fn fill_rect_is_exact_inside_and_empty_outside() {
    let mut c = Canvas::new(10, 10).unwrap();
    color(&mut c, "red");
    c.fill_rect(2.0, 2.0, 4.0, 4.0);
    assert_eq!(px(&c, 3, 3), [255, 0, 0, 255]);
    assert_eq!(px(&c, 1, 3), [0, 0, 0, 0]);
    assert_eq!(px(&c, 6, 3), [0, 0, 0, 0]);
}

#[test]
fn global_alpha_blends_over_background() {
    let mut c = Canvas::new(4, 4).unwrap();
    color(&mut c, "white");
    c.fill_rect(0.0, 0.0, 4.0, 4.0);
    c.set_global_alpha(0.5);
    color(&mut c, "black");
    c.fill_rect(0.0, 0.0, 4.0, 4.0);
    assert!(near(px(&c, 1, 1), [127, 127, 127, 255], 1));
}

#[test]
fn invalid_global_alpha_is_ignored() {
    let mut c = Canvas::new(2, 2).unwrap();
    c.set_global_alpha(0.25);
    c.set_global_alpha(2.0);
    c.set_global_alpha(f64::NAN);
    assert_eq!(c.global_alpha(), 0.25);
}

#[test]
fn destination_out_erases() {
    let mut c = Canvas::new(8, 8).unwrap();
    color(&mut c, "blue");
    c.fill_rect(0.0, 0.0, 8.0, 8.0);
    assert!(c.set_global_composite_operation("destination-out"));
    c.fill_rect(2.0, 2.0, 4.0, 4.0);
    assert_eq!(px(&c, 3, 3)[3], 0);
    assert_eq!(px(&c, 0, 0), [0, 0, 255, 255]);
}

#[test]
fn copy_clears_everything_outside_the_shape() {
    let mut c = Canvas::new(8, 8).unwrap();
    color(&mut c, "blue");
    c.fill_rect(0.0, 0.0, 8.0, 8.0);
    c.set_global_composite_operation("copy");
    color(&mut c, "red");
    c.fill_rect(2.0, 2.0, 2.0, 2.0);
    assert_eq!(px(&c, 2, 2), [255, 0, 0, 255]);
    assert_eq!(px(&c, 6, 6), [0, 0, 0, 0]);
}

#[test]
fn source_in_keeps_only_the_overlap() {
    let mut c = Canvas::new(8, 8).unwrap();
    color(&mut c, "blue");
    c.fill_rect(0.0, 0.0, 4.0, 8.0);
    c.set_global_composite_operation("source-in");
    color(&mut c, "red");
    c.fill_rect(2.0, 0.0, 4.0, 8.0);
    assert_eq!(px(&c, 3, 4), [255, 0, 0, 255]);
    assert_eq!(px(&c, 1, 4)[3], 0);
    assert_eq!(px(&c, 5, 4)[3], 0);
}

#[test]
fn lighter_adds_channels() {
    let mut c = Canvas::new(2, 2).unwrap();
    color(&mut c, "rgb(100, 0, 0)");
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    c.set_global_composite_operation("lighter");
    color(&mut c, "rgb(100, 50, 0)");
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    assert_eq!(px(&c, 0, 0), [200, 50, 0, 255]);
}

#[test]
fn multiply_blend() {
    let mut c = Canvas::new(2, 2).unwrap();
    color(&mut c, "rgb(255, 128, 0)");
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    c.set_global_composite_operation("multiply");
    color(&mut c, "rgb(128, 128, 128)");
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    assert!(near(px(&c, 0, 0), [128, 64, 0, 255], 1));
}

#[test]
fn unknown_composite_name_keeps_previous() {
    let mut c = Canvas::new(2, 2).unwrap();
    assert!(c.set_global_composite_operation("multiply"));
    assert!(!c.set_global_composite_operation("bogus"));
    assert_eq!(c.global_composite_operation(), "multiply");
}

#[test]
fn clip_limits_drawing_and_restore_lifts_it() {
    let mut c = Canvas::new(10, 10).unwrap();
    c.save();
    c.rect(0.0, 0.0, 5.0, 10.0);
    c.clip(FillRule::Winding);
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 2, 5), [255, 0, 0, 255]);
    assert_eq!(px(&c, 7, 5)[3], 0);
    c.restore();
    // the fill style set inside save() is gone too, so this is the default black
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 7, 5), [0, 0, 0, 255]);
}

#[test]
fn clip_with_empty_path_clips_everything() {
    let mut c = Canvas::new(4, 4).unwrap();
    c.begin_path();
    c.clip(FillRule::Winding);
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 4.0, 4.0);
    assert_eq!(px(&c, 1, 1)[3], 0);
}

#[test]
fn clips_intersect() {
    let mut c = Canvas::new(10, 10).unwrap();
    c.rect(0.0, 0.0, 6.0, 10.0);
    c.clip(FillRule::Winding);
    c.begin_path();
    c.rect(4.0, 0.0, 6.0, 10.0);
    c.clip(FillRule::Winding);
    color(&mut c, "lime");
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 5, 5)[3], 255);
    assert_eq!(px(&c, 2, 5)[3], 0);
    assert_eq!(px(&c, 8, 5)[3], 0);
}

#[test]
fn restore_brings_back_style_and_transform() {
    let mut c = Canvas::new(10, 10).unwrap();
    color(&mut c, "red");
    c.save();
    color(&mut c, "blue");
    c.translate(5.0, 0.0);
    c.restore();
    assert_eq!(c.get_transform(), Matrix::IDENTITY);
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    assert_eq!(px(&c, 0, 0), [255, 0, 0, 255]);
    c.restore();
}

#[test]
fn transforms_compose_in_call_order() {
    let mut c = Canvas::new(20, 20).unwrap();
    c.translate(10.0, 0.0);
    c.scale(2.0, 2.0);
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 3.0, 3.0);
    assert_eq!(px(&c, 12, 3), [255, 0, 0, 255]);
    assert_eq!(px(&c, 9, 3)[3], 0);
    assert_eq!(px(&c, 17, 3)[3], 0);
}

#[test]
fn path_keeps_the_matrix_it_was_built_with() {
    let mut c = Canvas::new(20, 20).unwrap();
    c.rect(0.0, 0.0, 5.0, 5.0);
    c.translate(10.0, 10.0);
    color(&mut c, "red");
    c.fill(FillRule::Winding);
    assert_eq!(px(&c, 2, 2), [255, 0, 0, 255]);
    assert_eq!(px(&c, 12, 12)[3], 0);
}

#[test]
fn singular_transform_draws_nothing() {
    let mut c = Canvas::new(10, 10).unwrap();
    c.scale(0.0, 1.0);
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    c.set_line_width(4.0);
    c.stroke_rect(1.0, 1.0, 5.0, 5.0);
    assert!(c.snapshot().data.iter().all(|b| *b == 0));
}

#[test]
fn stroke_width_follows_the_transform() {
    let mut c = Canvas::new(40, 20).unwrap();
    c.scale(4.0, 1.0);
    c.set_stroke_style(Style::Color(Rgba::parse("black").unwrap()));
    c.set_line_width(2.0);
    c.begin_path();
    c.move_to(5.0, 0.0);
    c.line_to(5.0, 20.0);
    c.stroke();
    // 2 user units * 4 horizontal scale = 8 device pixels centered on x = 20
    assert_eq!(px(&c, 16, 10)[3], 255);
    assert_eq!(px(&c, 23, 10)[3], 255);
    assert_eq!(px(&c, 14, 10)[3], 0);
    assert_eq!(px(&c, 25, 10)[3], 0);
}

#[test]
fn dashed_line_has_gaps() {
    let mut c = Canvas::new(40, 10).unwrap();
    c.set_line_width(4.0);
    c.set_line_dash(&[10.0, 10.0]);
    c.begin_path();
    c.move_to(0.0, 5.0);
    c.line_to(40.0, 5.0);
    c.stroke();
    assert_eq!(px(&c, 5, 5)[3], 255);
    assert_eq!(px(&c, 15, 5)[3], 0);
    assert_eq!(px(&c, 25, 5)[3], 255);
}

#[test]
fn odd_dash_lists_are_repeated_and_bad_ones_ignored() {
    let mut c = Canvas::new(2, 2).unwrap();
    c.set_line_dash(&[3.0, 1.0, 2.0]);
    assert_eq!(c.line_dash(), &[3.0, 1.0, 2.0, 3.0, 1.0, 2.0]);
    c.set_line_dash(&[-1.0, 2.0]);
    assert_eq!(c.line_dash().len(), 6);
    c.set_line_dash(&[]);
    assert!(c.line_dash().is_empty());
}

#[test]
fn line_cap_square_extends_the_line() {
    let mut c = Canvas::new(30, 10).unwrap();
    c.set_line_width(6.0);
    assert!(c.set_line_cap("square"));
    c.begin_path();
    c.move_to(10.0, 5.0);
    c.line_to(20.0, 5.0);
    c.stroke();
    assert_eq!(px(&c, 8, 5)[3], 255);
    assert_eq!(px(&c, 21, 5)[3], 255);
    assert_eq!(px(&c, 6, 5)[3], 0);
}

#[test]
fn linear_gradient_interpolates() {
    let mut c = Canvas::new(100, 10).unwrap();
    let mut g = Gradient::linear(0.0, 0.0, 100.0, 0.0).unwrap();
    g.add_color_stop(0.0, "red").unwrap();
    g.add_color_stop(1.0, "blue").unwrap();
    c.set_fill_style(Style::Gradient(Arc::new(Mutex::new(g))));
    c.fill_rect(0.0, 0.0, 100.0, 10.0);
    assert!(near(px(&c, 1, 5), [252, 0, 3, 255], 6));
    assert!(near(px(&c, 50, 5), [127, 0, 128, 255], 6));
    assert!(near(px(&c, 98, 5), [3, 0, 252, 255], 6));
}

#[test]
fn gradient_follows_the_transform_at_fill_time() {
    let mut c = Canvas::new(100, 10).unwrap();
    let mut g = Gradient::linear(0.0, 0.0, 10.0, 0.0).unwrap();
    g.add_color_stop(0.0, "black").unwrap();
    g.add_color_stop(1.0, "white").unwrap();
    c.set_fill_style(Style::Gradient(Arc::new(Mutex::new(g))));
    c.scale(10.0, 1.0);
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert!(px(&c, 90, 5)[0] > 220);
    assert!(px(&c, 10, 5)[0] < 40);
}

#[test]
fn radial_gradient_center_and_edge() {
    let mut c = Canvas::new(40, 40).unwrap();
    let mut g = Gradient::radial(20.0, 20.0, 0.0, 20.0, 20.0, 20.0).unwrap();
    g.add_color_stop(0.0, "white").unwrap();
    g.add_color_stop(1.0, "black").unwrap();
    c.set_fill_style(Style::Gradient(Arc::new(Mutex::new(g))));
    c.fill_rect(0.0, 0.0, 40.0, 40.0);
    assert!(px(&c, 20, 20)[0] > 240);
    assert!(px(&c, 38, 20)[0] < 30);
}

#[test]
fn conic_gradient_starts_at_the_requested_angle() {
    let mut c = Canvas::new(40, 40).unwrap();
    let mut g = Gradient::conic(0.0, 20.0, 20.0).unwrap();
    g.add_color_stop(0.0, "red").unwrap();
    g.add_color_stop(0.5, "red").unwrap();
    g.add_color_stop(0.5, "blue").unwrap();
    g.add_color_stop(1.0, "blue").unwrap();
    c.set_fill_style(Style::Gradient(Arc::new(Mutex::new(g))));
    c.fill_rect(0.0, 0.0, 40.0, 40.0);
    // angle 0 points right and grows clockwise (towards +y), so the lower half is first
    assert_eq!(px(&c, 20, 35), [255, 0, 0, 255]);
    assert_eq!(px(&c, 20, 5), [0, 0, 255, 255]);
}

#[test]
fn clear_rect_ignores_alpha_and_composite() {
    let mut c = Canvas::new(8, 8).unwrap();
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 8.0, 8.0);
    c.set_global_alpha(0.1);
    c.set_global_composite_operation("multiply");
    c.clear_rect(2.0, 2.0, 4.0, 4.0);
    assert_eq!(px(&c, 3, 3), [0, 0, 0, 0]);
    assert_eq!(px(&c, 0, 0), [255, 0, 0, 255]);
}

#[test]
fn stroke_rect_and_even_odd() {
    let mut c = Canvas::new(20, 20).unwrap();
    c.rect(0.0, 0.0, 20.0, 20.0);
    c.rect(5.0, 5.0, 10.0, 10.0);
    color(&mut c, "red");
    c.fill(FillRule::EvenOdd);
    assert_eq!(px(&c, 10, 10)[3], 0);
    assert_eq!(px(&c, 2, 2)[3], 255);
    c.fill(FillRule::Winding);
    assert_eq!(px(&c, 10, 10)[3], 255);
}

#[test]
fn circle_fill_is_antialiased() {
    let mut c = Canvas::new(20, 20).unwrap();
    c.arc(10.0, 10.0, 8.0, 0.0, std::f64::consts::TAU, false).unwrap();
    color(&mut c, "black");
    c.fill(FillRule::Winding);
    assert_eq!(px(&c, 10, 10)[3], 255);
    assert_eq!(px(&c, 0, 0)[3], 0);
    let edge = px(&c, 3, 5)[3];
    assert!(edge > 0 && edge < 255, "edge alpha {edge}");
}

#[test]
fn zero_sized_canvas_accepts_calls() {
    let mut c = Canvas::new(0, 10).unwrap();
    color(&mut c, "red");
    c.fill_rect(0.0, 0.0, 5.0, 5.0);
    c.rect(0.0, 0.0, 5.0, 5.0);
    c.clip(FillRule::Winding);
    c.stroke();
    assert!(c.snapshot().data.is_empty());
}

#[test]
fn oversized_canvas_is_rejected() {
    assert!(matches!(Canvas::new(40000, 10), Err(Error::InvalidSize { .. })));
    assert!(matches!(Canvas::new(20000, 20000), Err(Error::InvalidSize { .. })));
    assert!(matches!(Canvas::new(u32::MAX, u32::MAX), Err(Error::InvalidSize { .. })));
}

#[test]
fn resize_resets_pixels_and_state() {
    let mut c = Canvas::new(4, 4).unwrap();
    color(&mut c, "red");
    c.set_global_alpha(0.3);
    c.translate(2.0, 2.0);
    c.fill_rect(0.0, 0.0, 2.0, 2.0);
    c.resize(6, 6).unwrap();
    assert_eq!(c.width(), 6);
    assert_eq!(c.global_alpha(), 1.0);
    assert_eq!(c.get_transform(), Matrix::IDENTITY);
    assert!(c.snapshot().data.iter().all(|b| *b == 0));
    assert!(c.resize(100000, 1).is_err());
    assert_eq!(c.width(), 6);
}

#[test]
fn arc_to_rounded_corner_is_filled() {
    let mut c = Canvas::new(30, 30).unwrap();
    c.begin_path();
    c.move_to(5.0, 5.0);
    c.line_to(25.0, 5.0);
    c.arc_to(25.0, 25.0, 5.0, 25.0, 10.0).unwrap();
    c.line_to(5.0, 25.0);
    c.close_path();
    color(&mut c, "black");
    c.fill(FillRule::Winding);
    assert_eq!(px(&c, 15, 15)[3], 255);
    // the rounded bottom right corner leaves its outer corner empty
    assert_eq!(px(&c, 24, 24)[3], 0);
    assert_eq!(px(&c, 6, 24)[3], 255);
}

#[test]
fn stops_added_after_assignment_still_apply() {
    let mut c = Canvas::new(10, 10).unwrap();
    let g = Arc::new(Mutex::new(Gradient::linear(0.0, 0.0, 10.0, 0.0).unwrap()));
    c.set_fill_style(Style::Gradient(g.clone()));
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 5, 5)[3], 0);
    {
        let mut g = g.lock().unwrap();
        g.add_color_stop(0.0, "lime").unwrap();
        g.add_color_stop(1.0, "lime").unwrap();
    }
    c.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert_eq!(px(&c, 5, 5), [0, 255, 0, 255]);
}
