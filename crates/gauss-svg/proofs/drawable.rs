//! Standalone bounded proof of ordered selection, trusting XML classification.

#[path = "../src/svg/import/drawable.rs"]
mod drawable;

/// Each emitted ID and opaque metadata byte belongs to the same eligible input.
#[kani::proof]
#[kani::unwind(6)]
fn ordered_selection() {
    let nodes: [(bool, bool, u8, u8); 4] = kani::any();
    let mut selected = drawable::paths(nodes.iter().copied(), |node| (node.0, node.1));
    for node in nodes {
        if !node.0 || node.1 {
            continue;
        }
        assert_eq!(
            selected.next(),
            Some(node),
            "each eligible descriptor must survive intact"
        );
    }
    assert!(
        selected.next().is_none(),
        "no additional descriptor may be emitted"
    );
}
