//! Independent IEEE 754 bit oracle shared by generated tests and Kani.

use super::{Points, StrokeWidth, UnitF32, finite_scalar, non_negative_length};

/// Compare exact representations, including signed zeros and subnormals.
fn check_numeric_admission(bits: u32) {
    let magnitude = bits & 0x7fff_ffff;
    let normalized = if magnitude == 0 { 0 } else { bits };
    let finite = magnitude < 0x7f80_0000;
    let length = finite && normalized < 0x8000_0000;
    let unit = length && magnitude <= 0x3f80_0000;
    let value = f32::from_bits(bits);
    let scalar = finite_scalar(value);
    assert_eq!(
        scalar.map(f32::to_bits),
        finite.then_some(normalized),
        "finite scalar bits {bits:x}"
    );
    assert_eq!(
        scalar.and_then(finite_scalar).map(f32::to_bits),
        scalar.map(f32::to_bits),
        "normalization must be idempotent"
    );
    assert_eq!(
        non_negative_length(value).map(f32::to_bits),
        length.then_some(normalized),
        "length bits {bits:x}"
    );
    assert_eq!(
        StrokeWidth::new(Points(value)).map(|width| width.value().to_bits()),
        length.then_some(normalized),
        "stroke bits {bits:x}"
    );
    assert_eq!(
        UnitF32::try_from(value).ok().map(|v| v.value().to_bits()),
        unit.then_some(normalized),
        "unit bits {bits:x}"
    );
}

/// Check every binary32 representation against the independent oracle.
#[cfg(kani)]
#[kani::proof]
fn prove_numeric_admission() { check_numeric_admission(kani::any()); }

#[cfg(test)]
proptest::proptest! {
    #[test]
    fn arbitrary_numeric_bits(bits in proptest::prelude::any::<u32>()) {
        check_numeric_admission(bits);
    }
}

#[cfg(test)]
#[test]
fn numeric_boundaries() {
    for bits in [
        0,
        1,
        0x007f_ffff,
        0x0080_0000,
        0x3f7f_ffff,
        0x3f80_0000,
        0x3f80_0001,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7fc0_0000,
    ] {
        check_numeric_admission(bits);
        check_numeric_admission(bits | 0x8000_0000);
    }
}
