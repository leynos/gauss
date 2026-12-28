//! Scalar source admission, shared with the standalone Kani harness.

/// A full lookahead buffer is evidence of excess, even for a longer stream.
pub(super) const fn admits(bytes: usize, limit: usize) -> bool { bytes <= limit }

/// Never substitute a saturated read length, which could hide a longer stream.
pub(super) const fn lookahead(limit: usize) -> Option<usize> { limit.checked_add(1) }

/// Reject a whole chunk if the byte sum is unrepresentable or over budget.
pub(crate) const fn admits_append(used: usize, delta: usize, limit: usize) -> bool {
    match used.checked_add(delta) {
        Some(total) => admits(total, limit),
        None => false,
    }
}
