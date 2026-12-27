//! Exercise node identity and parse ownership at the public import boundary.

use std::fmt::{self, Write as _};

use proptest::prelude::*;
use rstest::rstest;

use super::{SvgImportError, import_svg_with_resources, metadata};
use crate::svg::export::{CanvasSize, export_svg_with_resources};

type Drawing = (String, Vec<(String, String)>);

/// Describe expected shapes independently of the XML tree and its traversal.
fn drawing(groups: &[u8]) -> Result<Drawing, fmt::Error> {
    let declaration = metadata::gauss_namespace_declaration();
    let mut svg = format!("<svg {declaration} xmlns:s='http://www.w3.org/2000/svg'>");
    let mut expected = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        let id = format!("00000001{index:08x}");
        let name = format!("図形-{index}");
        let path = format!(
            "<s:path d='M 1 1 L 2 2' gauss:id='{id}' gauss:name='{name}' gauss:extra='雪'/>"
        );
        let container = match group {
            0 => "defs",
            1 => "symbol",
            2 => "pattern",
            _ => {
                expected.push((id, name));
                "g"
            }
        };
        write!(
            svg,
            "<{container} id='n{index}'><!--描画--><g>{path}</g></{container}>"
        )?;
    }
    svg.push_str("</svg>");
    Ok((svg, expected))
}

proptest! {
    #[test]
    fn resources_do_not_shift_metadata(groups in prop::collection::vec(0u8..5, 1..16)) {
        let (source, expected) = drawing(&groups)?;
        let before = metadata::PARSES.get();
        let imported = import_svg_with_resources(&source)?;
        prop_assert_eq!(metadata::PARSES.get().saturating_sub(before), 1);
        let actual: Vec<_> = imported.document.iter_in_draw_order()
            .map(|shape| (metadata::shape_id_to_hex(shape.id), shape.name.clone().unwrap_or_default()))
            .collect();
        prop_assert_eq!(actual, expected);
        for shape in imported.document.iter_in_draw_order() {
            prop_assert_eq!(shape.gauss_metadata.first().map(|attr| attr.value.as_str()), Some("雪"));
        }
    }

    #[test]
    fn imported_shapes_round_trip(count in 1usize..16) {
        let (source, _) = drawing(&vec![3; count])?;
        let imported = import_svg_with_resources(&source)?;
        let exported = export_svg_with_resources(&imported.document, &imported.resources, CanvasSize::new(32.0, 32.0));
        let reopened = import_svg_with_resources(&exported)?;
        prop_assert_eq!(reopened.document, imported.document);
    }

    #[test]
    fn rejects_rebound_prefix(uri in "[a-z]{1,8}") {
        let source = format!("<svg xmlns:gauss='{uri}'><path/></svg>");
        prop_assert_eq!(import_svg_with_resources(&source), Err(SvgImportError::InvalidGaussNamespaceBinding(uri)));
    }
}

#[rstest]
#[case("", None)]
#[case("<metadata/>", Some(""))]
#[case("<metadata><!--雪-->&amp;</metadata>", Some("<!--雪-->&amp;"))]
fn metadata_retains_source_spelling(#[case] block: &str, #[case] expected: Option<&str>) {
    let source = format!("<svg>{block}</svg>");
    let imported = import_svg_with_resources(&source).expect("valid metadata should import");
    assert_eq!(
        imported.gauss_metadata_block.as_deref(),
        expected,
        "metadata presence and spelling must survive"
    );
}
