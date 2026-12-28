//! Compound ledger transitions and end-to-end SVG budget checks.

use proptest::prelude::*;
use rstest::rstest;

use super::{Budget, Counts, ImportUnit, LIMITS, SvgImportError, XML_NODES};
use crate::svg::import::{import_svg, import_svg_with_resources, import_with_budget};

/// Keep the test oracle independent of production arithmetic and field selection.
fn counters([shapes, resources, stops, path_items, opaque_bytes]: [usize; 5]) -> Counts {
    Counts {
        shapes,
        resources,
        stops,
        path_items,
        opaque_bytes,
    }
}

/// Test both dense near-zero cases and machine range boundaries.
fn words() -> impl Strategy<Value = [usize; 5]> {
    prop::array::uniform5(prop_oneof![0usize..8, Just(usize::MAX), any::<usize>()])
}

proptest! {
    #[test]
    fn reservations_match_wide_sums(cap in words(), changes in prop::collection::vec(words(), 1..32)) {
        let mut ledger = Counts::default();
        let mut model = [0usize; 5];
        for change in changes {
            let sums = model.into_iter().zip(change).map(|(a,b)| a as u128 + b as u128);
            let fits = sums.clone().zip(cap).all(|(sum, limit)| sum <= limit as u128);
            let outcome = ledger.reserve(counters(change), counters(cap));
            prop_assert_eq!(outcome.is_ok(), fits);
            if fits {
                for (used, sum) in model.iter_mut().zip(sums) {
                    *used = usize::try_from(sum)?;
                }
            }
            prop_assert_eq!(ledger, counters(model));
        }
    }

    #[test]
    fn model_growth_is_per_document(
        shapes in 0usize..15,
        gradients in 0usize..8,
        stops in 0usize..12,
        lines in 0usize..10,
    ) {
        let drawing = format!("<path d='M0 0{}'/>", "L1 2".repeat(lines)).repeat(shapes);
        let defs = format!("<linearGradient>{}</linearGradient>", "<stop/>".repeat(stops)).repeat(gradients);
        let svg = format!("<svg>{drawing}<defs>{defs}</defs></svg>");
        let mut budget = Budget::default();
        let imported = import_with_budget(&svg, &mut budget)?;
        prop_assert_eq!(imported.document.len(), shapes);
        prop_assert_eq!(imported.resources.gradient_count(), gradients);
        prop_assert_eq!(budget.0, counters([shapes, gradients, gradients * stops, shapes * (1 + lines * 2), 0]));
    }
}

#[test]
fn refusal_on_last_counter_never_spends_other_allowances() {
    let mut used = counters([1; 5]);
    let cap = counters([2; 5]);
    for _ in 0..2 {
        assert_eq!(
            used.reserve(counters([1, 1, 1, 1, usize::MAX]), cap),
            Err(ImportUnit::OpaqueBytes),
            "overflow on the last dimension must refuse"
        );
        assert_eq!(
            used,
            counters([1; 5]),
            "a refusal must preserve every counter"
        );
    }
    assert_eq!(
        used.reserve(counters([1; 5]), cap),
        Ok(()),
        "exact fit must succeed"
    );
    assert_eq!(used, cap, "successful reservation must apply every field");
}

#[rstest]
#[case("<path d='M0 0'/>", ImportUnit::Shapes)]
#[case("<pattern id='p'/>", ImportUnit::Resources)]
#[case("<symbol id='s'/>", ImportUnit::Resources)]
#[case("<radialGradient/>", ImportUnit::Resources)]
#[case("<linearGradient><stop/><stop/></linearGradient>", ImportUnit::Stops)]
#[case("<path d='M0 0L1 1'/>", ImportUnit::PathItems)]
fn independent_limits_across_many_elements(#[case] element: &str, #[case] unit: ImportUnit) {
    let mut budget = Budget::default();
    match unit {
        ImportUnit::Shapes => budget.0.shapes = LIMITS.shapes - 32,
        ImportUnit::Resources => budget.0.resources = LIMITS.resources - 32,
        ImportUnit::Stops => budget.0.stops = LIMITS.stops - 64,
        ImportUnit::PathItems => budget.0.path_items = LIMITS.path_items - 96,
        _ => panic!("fixture requires a collection counter"),
    }
    let source = format!("<svg>{}</svg>", element.repeat(33));
    assert_eq!(
        import_with_budget(&source, &mut budget).err(),
        Some(SvgImportError::LimitExceeded(unit)),
        "wrong limit for {element}"
    );
}

#[test]
fn opaque_bytes_include_nested_copies_and_decoded_unicode() {
    let svg = r#"<svg xmlns:gauss="https://gauss.dev/ns/metadata/1"><metadata>é</metadata><pattern id="p" a="雪"><symbol id="s">x</symbol></pattern><path d="" gauss:extra="&amp;"/></svg>"#;
    let bytes = r#"éa雪<symbol id="s">x</symbol>xextra&"#.len();
    let mut exact = Budget(Counts {
        opaque_bytes: LIMITS.opaque_bytes - bytes,
        ..Counts::default()
    });
    let mut excess = Budget(exact.0);
    excess.0.opaque_bytes += 1;
    assert!(
        import_with_budget(svg, &mut exact).is_ok(),
        "an exact opaque fit must succeed"
    );
    assert_eq!(
        exact.0.opaque_bytes, LIMITS.opaque_bytes,
        "charge every retained byte once per copy"
    );
    assert_eq!(
        import_with_budget(svg, &mut excess).err(),
        Some(SvgImportError::LimitExceeded(ImportUnit::OpaqueBytes)),
        "one extra byte must fail"
    );
    assert_eq!(
        excess.0.shapes, 0,
        "a refused attribute must not spend the shape slot"
    );
}

#[test]
fn one_huge_path_fails_before_publication() {
    let svg = format!(
        "<svg><path d='M0 0{}'/></svg>",
        "L1 1".repeat(LIMITS.path_items >> 1)
    );
    assert_eq!(
        import_svg(&svg).err(),
        Some(SvgImportError::LimitExceeded(ImportUnit::PathItems)),
        "one path must not bypass the item limit"
    );
}

#[test]
fn xml_node_exhaustion_is_distinct_from_malformed_input() {
    let svg = format!("<svg>{}</svg>", "<g/>".repeat(XML_NODES as usize));
    assert_eq!(
        import_svg_with_resources(&svg).err(),
        Some(SvgImportError::LimitExceeded(ImportUnit::XmlNodes)),
        "native node exhaustion needs its own diagnostic"
    );
}

#[test]
fn both_public_importers_enforce_the_same_retention_limit() {
    let source = format!(
        "<svg><metadata>{}</metadata></svg>",
        "x".repeat(LIMITS.opaque_bytes + 1)
    );
    let expected = Some(SvgImportError::LimitExceeded(ImportUnit::OpaqueBytes));
    assert_eq!(
        import_svg(&source).err(),
        expected,
        "geometry-only import must enforce retention"
    );
    assert_eq!(
        import_svg_with_resources(&source).err(),
        expected,
        "resource import must enforce retention"
    );
}
