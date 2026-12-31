//! Preserve accessible names independently of platform handles and geometry.

use super::{build_node_map, snapshot};

#[test]
fn shell_snapshot_accessible_labels() {
    let mut scene = snapshot(&[0x2_0000_0001, 0x2_0000_0002], &[]);
    let [named, unnamed] = scene.shapes.as_mut_slice() else {
        panic!("the label fixture requires exactly two shapes");
    };
    named.name = Some("Station roof".into());
    unnamed.name = None;
    let (nodes, _) = build_node_map(&scene).expect("distinct shape IDs should build a tree");
    let labels = nodes
        .values()
        .filter_map(|node| {
            node.label()
                .map(|label| format!("{:?}: {label}", node.role()))
        })
        .collect::<Vec<_>>();
    assert!(
        labels.iter().any(|label| label.ends_with("Station roof")),
        "the named shape must retain its accessible name: {labels:?}"
    );
    insta::with_settings!({snapshot_path => "../../snapshots"}, {
        insta::assert_snapshot!("accessible_labels", labels.join("\n"));
    });
}
