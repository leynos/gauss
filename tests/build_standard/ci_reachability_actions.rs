//! Recognizes reviewed actions by name, accepting any full commit SHA.

/// Whether `reference` names `action` at a full 40-digit commit SHA.
pub(super) fn at_full_sha(reference: &str, action: &str) -> bool {
    reference
        .strip_prefix(action)
        .and_then(|rest| rest.strip_prefix('@'))
        .is_some_and(|revision| {
            revision.len() == 40
                && revision
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
}

/// Recognizes the reviewed shared, Whitaker, and third-party actions, each at a full commit SHA.
pub(super) fn is_reviewed_non_suite_action(reference: &str) -> bool {
    [
        "leynos/shared-actions/.github/actions/setup-rust",
        "leynos/shared-actions/.github/actions/install-whitaker",
        "leynos/shared-actions/.github/actions/install-mdtablefix",
        "leynos/shared-actions/.github/actions/upload-codescene-coverage",
        "actions/checkout",
        "DavidAnson/markdownlint-cli2-action",
    ]
    .iter()
    .any(|action| at_full_sha(reference, action))
}
