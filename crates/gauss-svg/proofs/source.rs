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

#[kani::proof]
fn output_admission() {
    let used: usize = kani::any();
    let chunk: usize = kani::any();
    let limit: usize = kani::any();
    let total = used as u128 + chunk as u128;
    let accepted = policy::admits_append(used, chunk, limit);
    assert_eq!(accepted, total <= limit as u128, "exact fit succeeds and overflow fails");
    let after = if accepted { used + chunk } else { used };
    assert_eq!(after as u128, if total <= limit as u128 { total } else { used as u128 },
               "a refused write must leave the count intact");
}
