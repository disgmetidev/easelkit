use easelkit_core::{Canvas, Error, fonts};

#[test]
fn drawing_text_without_fonts_reports_it() {
    fonts().clear();
    let mut c = Canvas::new(40, 40).unwrap();
    c.set_font("20px Anything");
    let err = c.fill_text("x", 0.0, 20.0, None).unwrap_err();
    assert_eq!(err, Error::NoFonts);
    assert_eq!(err.code(), "ERR_NO_FONTS");
    assert!(matches!(c.measure_text("x"), Err(Error::NoFonts)));
    assert!(matches!(c.stroke_text("x", 0.0, 0.0, None), Err(Error::NoFonts)));
    assert!(fonts().families().is_empty());
}
