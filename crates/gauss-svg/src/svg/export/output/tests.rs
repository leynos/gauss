//! Exercise the real formatter at exact capacities and independently reopen its bytes.

use std::fmt::Write as _;

use proptest::prelude::*;

use super::{Output, render};
use crate::{
    model::{Document, PatternResource, ResourceStore},
    svg::{
        export::{
            CanvasSize,
            ExportOptions,
            SvgExportError,
            export_svg_with_metadata_checked,
            export_svg_with_resources_web_ready_checked,
        },
        import::{ImportUnit, SvgImportError, import_svg_with_resources},
        source::MAX_SOURCE_BYTES,
    },
};

/// Fixed header and definition fixtures independent of the renderer.
const HEADER: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<svg xmlns=\"http://www.w3.org/2000/svg\"",
);
const NAMESPACE: &str = " xmlns:gauss=\"https://gauss.dev/ns/metadata/1\"";
const SIZE: &str = " width=\"10\" height=\"10\" viewBox=\"0 0 10 10\">\n";
const PATTERN: &str = "<defs>\n<pattern id=\"dots\"><circle/></pattern>\n</defs>\n";

proptest! {
    #[test]
    fn exact_fit_counts_escaped_names_and_selected_metadata(
        label in "[a-zéβ]{1,15}", x in 1u8..100, metadata in any::<bool>(),
        pattern in any::<bool>(), web in any::<bool>(),
    ) {
        let input = format!(
            r#"<svg{NAMESPACE}><path d="M 0 0 L {x} 1" stroke="none" fill="none" gauss:id="ffffffff00000001"/></svg>"#
        );
        let mut drawing = import_svg_with_resources(&input)?;
        let name = format!("{label}<&\"");
        drawing.document.shape_at_mut(0).ok_or_else(|| TestCaseError::fail("one path required"))?.name = Some(name.clone());
        if pattern {
            drawing.resources.insert_pattern(PatternResource::new("dots", "<circle/>"));
        }
        let mut options = ExportOptions::new(&drawing.document, &drawing.resources, CanvasSize::new(10.0, 10.0));
        if metadata {
            options = options.with_metadata_block("<gauss:note>β</gauss:note>");
        }
        if web {
            options = options.web_ready();
        }
        let namespace = if web { "" } else { NAMESPACE };
        let defs = if pattern { PATTERN } else { "" };
        let block = if metadata && !web { "<metadata><gauss:note>β</gauss:note>\n</metadata>\n" } else { "" };
        let attrs = if web { String::new() } else {
            format!(r#" gauss:id="ffffffff00000001" gauss:name="{label}&lt;&amp;&quot;""#)
        };
        let expected = format!(
            "{HEADER}{namespace}{SIZE}{defs}{block}<path d=\"M 0 0 L {x} 1\" stroke=\"none\" stroke-width=\"1\" fill=\"none\"{attrs} />\n</svg>\n"
        );
        prop_assert_eq!(render(options, expected.len() - 1), Err(SvgExportError::OutputTooLarge));
        let result = render(options, expected.len())?;
        prop_assert_eq!(&result, &expected);
        let reopened = import_svg_with_resources(&result)?;
        prop_assert_eq!(reopened.resources.pattern_count(), usize::from(pattern));
        prop_assert_eq!(reopened.gauss_metadata_block.is_some(), metadata && !web);
        prop_assert_eq!(reopened.document.shape_at(0).and_then(|shape| shape.name.as_ref()), (!web).then_some(&name));
    }

    #[test]
    fn refused_chunk_leaves_the_prefix_intact(chunks in prop::collection::vec(".{0,16}", 1..16), limit in 0usize..160) {
        let mut output = Output { text: String::new(), limit };
        let mut expected = String::new();
        for chunk in chunks {
            if expected.len() + chunk.len() > limit {
                prop_assert!(output.write_str(&chunk).is_err());
                prop_assert_eq!(output.text, expected);
                break;
            }
            prop_assert!(output.write_str(&chunk).is_ok());
            expected.push_str(&chunk);
            prop_assert_eq!(&output.text, &expected);
        }
    }
}

#[test]
fn native_rejects_excess_opaque_content_even_within_the_byte_limit() {
    let doc = Document::new();
    let resources = ResourceStore::new();
    let metadata = "x".repeat(4 * 1024 * 1024 + 1);
    let options = ExportOptions::new(&doc, &resources, CanvasSize::new(10.0, 10.0))
        .with_metadata_block(&metadata);
    assert_eq!(
        export_svg_with_metadata_checked(options),
        Err(SvgExportError::Reopen(SvgImportError::LimitExceeded(
            ImportUnit::OpaqueBytes
        ))),
        "native save must enforce the active opaque-content limit"
    );
}

#[test]
fn checked_web_export_limits_definition_bytes() {
    let mut resources = ResourceStore::new();
    resources.insert_pattern(PatternResource::new("dots", "x".repeat(MAX_SOURCE_BYTES)));
    assert_eq!(
        export_svg_with_resources_web_ready_checked(
            &Document::new(),
            &resources,
            CanvasSize::new(1.0, 1.0)
        ),
        Err(SvgExportError::OutputTooLarge),
        "web definitions must be charged before publication"
    );
}
