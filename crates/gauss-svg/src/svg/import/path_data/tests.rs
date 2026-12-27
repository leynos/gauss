//! Path grammar, geometry and atomic command admission at the importer boundary.

use rstest::rstest;

use super::{
    Anchor,
    Command,
    PathGeom,
    SegmentKind,
    SvgImportError,
    Vec2,
    apply,
    parse_path_data_with,
};
use crate::svg::{
    export::{CanvasSize, export_svg},
    import::import_svg,
};

/// Drive the public SVG adapter for a single path, for example `M0 0Z`.
fn imported(data: &str) -> Result<PathGeom, SvgImportError> {
    let svg = format!(r#"<svg><path d="{data}"/></svg>"#);
    let doc = import_svg(&svg)?;
    doc.shape_at(0)
        .map(|shape| shape.path.clone())
        .ok_or(SvgImportError::MissingPathData)
}

#[rstest]
#[case("m0 0")]
#[case("M0 0l1 2")]
#[case("M0 0Q1 2")]
#[case("M1e5 2")]
#[case("M0 0 1 1")]
#[case("M0 0L1 2 3 4")]
#[case("M0 0M2 3")]
#[case("M1.2.3")]
#[case("C1 2 3 4 5 6")]
#[case("L1 2")]
#[case("Z")]
#[case("M0 0é")]
fn rejects_unsupported_path_text(#[case] data: &str) {
    assert_eq!(
        imported(data),
        Err(SvgImportError::InvalidPathData),
        "unexpected result for {data}"
    );
}

#[rstest]
#[case("")]
#[case(" , , ")]
fn accepts_empty_geometry(#[case] data: &str) {
    assert_eq!(
        imported(data),
        Ok(PathGeom::new()),
        "empty data should create no anchors"
    );
}

#[test]
fn refused_cubic_preserves_previous_handle() {
    let pos = Vec2::new(0.0, 0.0);
    let mut geom = PathGeom::new();
    geom.anchors.push(Anchor::new(pos));
    let before = geom.clone();
    let command = Command::Cubic(pos, pos, pos);
    let result = apply(&mut geom, command, &mut |_| {
        Err(SvgImportError::InvalidNumber)
    });
    assert_eq!(
        result,
        Err(SvgImportError::InvalidNumber),
        "preserve the admission error"
    );
    assert_eq!(
        geom, before,
        "refusal must not install a handle or endpoint"
    );
}

#[test]
fn only_complete_commands_reserve_geometry() {
    let mut charges = Vec::new();
    let result = parse_path_data_with("M0 0L1 2C1 2 3 4 5 6ZZC1 2", |items| {
        charges.push(items);
        Ok(())
    });
    assert_eq!(
        result,
        Err(SvgImportError::InvalidPathData),
        "truncated cubic must fail"
    );
    assert_eq!(
        charges,
        [1, 2, 2],
        "close and incomplete commands retain no new items"
    );
}

/// Describe a segment independently of the parser's token and command model.
#[derive(Clone, Debug)]
struct Edge {
    /// An integer endpoint also determines two distinct control points.
    x: u8,
    /// Whether this edge is curved.
    curved: bool,
}

impl Edge {
    /// The line `L10+5`, for example, has endpoint (10, 5).
    fn end(&self) -> Vec2 { Vec2::new(f32::from(self.x), 5.0) }

    /// Emit one explicit segment with a chosen coordinate separator.
    fn render(&self, separator: &str) -> String {
        let prefix = if self.curved { "C1-2,3,,4 " } else { "L" };
        format!("{prefix}{}{separator}5", self.x)
    }
}

/// Construct expected handles from adjacent edges, without walking parser state.
fn expected_geometry(edges: &[Edge], closed: bool) -> PathGeom {
    let start = std::iter::once(Anchor::new(Vec2::new(-1.0, 2.0)));
    let ends = edges.iter().map(|edge| Anchor {
        pos: edge.end(),
        handle_in: edge.curved.then_some(Vec2::new(3.0, 4.0)),
        handle_out: None,
    });
    let mut anchors: Vec<_> = start.chain(ends).collect();
    for (anchor, edge) in anchors.iter_mut().zip(edges) {
        anchor.handle_out = edge.curved.then_some(Vec2::new(1.0, -2.0));
    }
    let segments: Vec<_> = edges
        .iter()
        .map(|edge| {
            if edge.curved {
                SegmentKind::Cubic
            } else {
                SegmentKind::Line
            }
        })
        .collect();
    let closing_segment = if closed && edges.last().is_some_and(|edge| edge.curved) {
        SegmentKind::Cubic
    } else {
        SegmentKind::Line
    };
    PathGeom {
        anchors,
        segments,
        closed,
        closing_segment,
    }
}

proptest::proptest! {
    #[test]
    fn generated_geometry_and_mutations(
        choices in proptest::collection::vec((0_u8..100, proptest::bool::ANY), 1..16),
        separator in proptest::sample::select(vec!["+", ",", " ", ",, "]),
        closed in proptest::bool::ANY,
        cut in 0_usize..6,
    ) {
        let edges: Vec<_> = choices.into_iter().map(|(x, curved)| Edge { x, curved }).collect();
        let body: String = edges.iter().map(|edge| edge.render(separator)).collect();
        let path = format!("M-1+2{body}");
        let data = if closed { format!("{path}ZZ") } else { path.clone() };
        proptest::prop_assert_eq!(imported(&data), Ok(expected_geometry(&edges, closed)));
        let operands = " 1".repeat(cut);
        for malformed in [format!("{path}C{operands}"), format!("{path}L2;3"), format!("{path}L2 3.4.5")] {
            proptest::prop_assert_eq!(imported(&malformed), Err(SvgImportError::InvalidPathData));
        }
    }
}

#[rstest]
#[case("M0 0L10+5Z", SegmentKind::Line)]
#[case("M0 0C1 2 3 4 5 6Z", SegmentKind::Cubic)]
fn native_closed_paths_reopen(#[case] data: &str, #[case] kind: SegmentKind) {
    let source = format!(r#"<svg><path d="{data}"/></svg>"#);
    let doc = import_svg(&source).expect("native grammar must parse");
    let emitted = export_svg(&doc, CanvasSize::new(100.0, 100.0));
    let reopened = import_svg(&emitted).expect("native export must reopen");
    let shape = reopened.shape_at(0).expect("exported shape must survive");
    assert!(shape.path.closed, "native close must survive export");
    assert_eq!(
        shape.path.closing_segment, kind,
        "closing kind must survive"
    );
}
