//! Exhaustive scalar checks, assuming reads stop at EOF or the specified cap.

#[path = "../src/svg/source/policy.rs"]
mod policy;

#[kani::proof]
fn source_admission() {
    let length: usize = kani::any();
    let limit: usize = kani::any();
    match policy::lookahead(limit) {
        Some(cap) => {
            assert!(cap > limit, "lookahead must not wrap");
            assert_eq!(cap - limit, 1, "read at most one byte beyond the limit");
            assert_eq!(policy::admits(length.min(cap), limit), length <= limit,
                       "a truncated prefix must be rejected");
        }
        None => assert_eq!(limit, usize::MAX, "only the maximum lacks lookahead"),
    }
}
