//! Refine a mathematical five-counter transaction over arbitrary machine words.

#[path = "../src/svg/import/budget/policy.rs"]
mod policy;

use policy::Counts;

/// Each field varies independently, including zero and the machine maximum.
fn arbitrary_counts() -> Counts {
    Counts {
        shapes: kani::any(),
        resources: kani::any(),
        stops: kani::any(),
        path_items: kani::any(),
        opaque_bytes: kani::any(),
    }
}

/// A pair of machine-word counts fits in the wider mathematical oracle.
fn wide(counts: Counts) -> [u128; 5] {
    [
        counts.shapes,
        counts.resources,
        counts.stops,
        counts.path_items,
        counts.opaque_bytes,
    ]
    .map(|value| value as u128)
}

#[kani::proof]
#[kani::unwind(6)]
fn prove_reservation() {
    let mut used = arbitrary_counts();
    let delta = arbitrary_counts();
    let cap = arbitrary_counts();
    let before = used;
    let mut expected = wide(before);
    let mut fits = true;
    for i in 0..5 {
        expected[i] += wide(delta)[i];
        fits &= expected[i] <= wide(cap)[i];
    }
    let result = used.reserve(delta, cap);
    assert_ne!(
        result,
        Err(policy::ImportUnit::XmlNodes),
        "model charges cannot exhaust XML nodes"
    );
    let accepted = result.is_ok();
    assert_eq!(
        accepted, fits,
        "accept exactly when all mathematical sums fit"
    );
    let observed = wide(used);
    let unchanged = wide(before);
    for i in 0..5 {
        let wanted = if accepted { expected[i] } else { unchanged[i] };
        assert_eq!(
            observed[i], wanted,
            "all dimensions must commit or remain unchanged together"
        );
    }
}

/// Attribute lengths charge encoded bytes and cannot wrap during staging.
#[kani::proof]
fn prove_staged_text() {
    let mut delta = arbitrary_counts();
    let before = delta.opaque_bytes;
    let result = delta.add_text("雪");
    assert_eq!(
        result.is_ok(),
        before <= usize::MAX - 3,
        "stage exactly three UTF-8 bytes"
    );
    assert_eq!(
        delta.opaque_bytes,
        before.checked_add(3).unwrap_or(before),
        "preserve staged bytes on overflow"
    );
}
