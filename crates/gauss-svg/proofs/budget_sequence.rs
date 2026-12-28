//! Mathematical induction for the five-dimensional reservation checked by Kani.

use vstd::prelude::*;

verus! {

/// Corresponds to shapes, resources, stops, path items and opaque bytes.
type Ledger = Seq<nat>;

spec fn fits(used: Ledger, cap: Ledger) -> bool {
    used.len() == 5 && cap.len() == 5
        && forall|i: int| 0 <= i < 5 ==> used[i] <= cap[i]
}

/// Each component is a mathematical sum, without machine-word wraparound.
spec fn add(used: Ledger, delta: Ledger) -> Ledger {
    Seq::new(5, |i: int| used[i] + delta[i])
}

spec fn reserve(used: Ledger, delta: Ledger, cap: Ledger) -> Ledger {
    let candidate = add(used, delta);
    if fits(candidate, cap) { candidate } else { used }
}

spec fn run(initial: Ledger, requests: Seq<Ledger>, cap: Ledger) -> Ledger
    decreases requests.len()
{
    if requests.len() == 0 { initial }
    else { reserve(run(initial, requests.drop_last(), cap), requests.last(), cap) }
}

/// Every finite prefix stays within all caps and a rejected final request
/// preserves every counter of the preceding prefix.
proof fn prefix_safety(initial: Ledger, requests: Seq<Ledger>, cap: Ledger)
    requires
        fits(initial, cap),
        forall|j: int| 0 <= j < requests.len() ==> #[trigger] requests[j].len() == 5,
    ensures
        fits(run(initial, requests, cap), cap),
        requests.len() > 0 ==> {
            let previous = run(initial, requests.drop_last(), cap);
            let candidate = add(previous, requests.last());
            !fits(candidate, cap) ==> run(initial, requests, cap) == previous
        },
    decreases requests.len()
{
    if requests.len() > 0 {
        assert forall|j: int| 0 <= j < requests.drop_last().len()
            implies #[trigger] requests.drop_last()[j].len() == 5 by {
            assert(requests.drop_last()[j] == requests[j]);
        }
        prefix_safety(initial, requests.drop_last(), cap);
    }
}
}
