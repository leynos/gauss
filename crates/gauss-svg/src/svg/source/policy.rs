//! Scalar source admission, shared with the standalone Kani harness.

/// A full lookahead buffer is evidence of excess, even for a longer stream.
pub(super) const fn admits(bytes: usize, limit: usize) -> bool { bytes <= limit }

/// Never substitute a saturated read length, which could hide a longer stream.
pub(super) const fn lookahead(limit: usize) -> Option<usize> { limit.checked_add(1) }
