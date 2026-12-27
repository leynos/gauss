//! Ordered drawable selection shared with the bounded descriptor proof.

/// Keep the entire node so excluded paths cannot shift a parallel metadata list.
///
/// For example, a path inside a symbol contributes no draw-order position.
pub(super) fn paths<T>(
    nodes: impl Iterator<Item = T>,
    classify: impl Fn(&T) -> (bool, bool),
) -> impl Iterator<Item = T> {
    nodes.filter(move |node| {
        let (is_path, inside_resource) = classify(node);
        is_path && !inside_resource
    })
}
