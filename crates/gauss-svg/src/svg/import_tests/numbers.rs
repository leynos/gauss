//! Numeric contracts at the SVG boundary, including emitted alpha precision.

use super::*;

#[rstest]
#[case(
    r#"<path d="M 0 0 L 1 1" stroke-width="-1"/>"#,
    SvgImportError::InvalidNumber
)]
#[case(
    r#"<path d="M 0 0 L 1 1" stroke-width="NaN"/>"#,
    SvgImportError::InvalidNumber
)]
#[case(r#"<linearGradient x1="inf"/>"#, SvgImportError::InvalidNumber)]
#[case(r#"<radialGradient r="-1"/>"#, SvgImportError::InvalidNumber)]
#[case(r#"<radialGradient fx="NaN"/>"#, SvgImportError::InvalidNumber)]
#[case(
    r#"<linearGradient><stop offset="1.01"/></linearGradient>"#,
    SvgImportError::InvalidNumber
)]
#[case(
    r#"<linearGradient><stop stop-opacity="NaN"/></linearGradient>"#,
    SvgImportError::InvalidOpacity
)]
fn invalid_numbers_keep_svg_errors(#[case] element: &str, #[case] error: SvgImportError) {
    let svg = format!("<svg>{element}</svg>");
    assert_eq!(
        import_svg(&svg).err(),
        Some(error),
        "unexpected error for {element}"
    );
}

#[test]
fn signed_coordinates_and_default_width_survive_import() {
    let doc = import_svg(r#"<svg><path d="M -2 -0 L 1 2"/></svg>"#)
        .expect("negative coordinates are valid");
    let shape = doc.shape_at(0).expect("a path must be imported");
    let start = shape
        .path
        .anchors
        .first()
        .expect("move must create an anchor");
    assert_eq!(
        start.pos.x.to_bits(),
        (-2.0_f32).to_bits(),
        "negative x must survive"
    );
    assert_eq!(start.pos.y.to_bits(), 0, "negative zero must normalize");
    assert_eq!(
        shape.style.stroke_width.to_bits(),
        1_f32.to_bits(),
        "missing width defaults to one"
    );
}

#[test]
fn every_alpha_round_trips_through_svg_text() {
    let mut doc = import_svg(r#"<svg><path d="M 0 0 L 1 2"/></svg>"#).expect("valid path");
    let resources = ResourceStore::new();
    for alpha in 0..=u8::MAX {
        let paint = Paint::Solid(Rgba::new(1, 2, 3, alpha));
        doc.shape_at_mut(0).expect("path exists").style.stroke = paint;
        let svg = export_svg_with_resources(&doc, &resources, CanvasSize::new(10.0, 10.0));
        let imported = import_svg(&svg).expect("exported path must parse");
        assert_eq!(
            imported.shape_at(0).map(|s| s.style.stroke),
            Some(paint),
            "alpha {alpha} lost in {svg}"
        );
    }
}

proptest::proptest! {
    #[test]
    fn oversized_decimal_coordinates_fail(digits in 40usize..512) {
        let number = "9".repeat(digits);
        let svg = format!(r#"<svg><path d="M {number} 0 L 1 1"/></svg>"#);
        proptest::prop_assert_eq!(import_svg(&svg).err(), Some(SvgImportError::InvalidPathData));
    }

    #[test]
    fn percent_offsets_and_missing_values(percent in proptest::option::of(-20i16..121)) {
        let attr = percent.map(|n| format!(r#"offset="{n}%""#)).unwrap_or_default();
        let svg = format!(r#"<svg><radialGradient id="g"><stop {attr}/></radialGradient></svg>"#);
        let imported = import_svg_with_resources(&svg);
        let n = percent.unwrap_or_default();
        if (0..=100).contains(&n) {
            let resources = imported.expect("valid percentage").resources;
            let gradient = resources.gradient_id_for_svg_id("g").and_then(|id| resources.gradient(id));
            let Some(Gradient { kind: GradientKind::Radial(radial), .. }) = gradient else {
                return Err(proptest::test_runner::TestCaseError::fail("missing radial gradient"));
            };
            let expected = format!("0.{n:02}");
            let value = if n == 100 { 1.0 } else { expected.parse::<f32>().expect("decimal fraction") };
            proptest::prop_assert_eq!(radial.stops.first().map(|s| s.offset.to_bits()), Some(value.to_bits()));
            proptest::prop_assert_eq!(radial.radius.to_bits(), 0.5_f32.to_bits());
        } else {
            proptest::prop_assert_eq!(imported.err(), Some(SvgImportError::InvalidNumber));
        }
    }
}
