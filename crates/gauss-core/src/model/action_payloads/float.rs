//! Float normalization and validation utilities.

use thiserror::Error;

/// Normalize a float for consistent hashing and equality.
///
/// Maps -0.0 to 0.0. NaN values should be rejected before calling this.
#[inline]
pub const fn normalize_float(value: f32) -> f32 { if value == 0.0 { 0.0 } else { value } }

/// Validate a document scalar, preserving negative coordinates.
///
/// For example, `finite_scalar(-0.0)` returns positive zero and infinity fails.
#[must_use]
pub const fn finite_scalar(value: f32) -> Option<f32> {
    if value.is_finite() {
        Some(normalize_float(value))
    } else {
        None
    }
}

/// Validate a length in document units, including zero.
///
/// For example, `non_negative_length(-1.0)` returns `None`.
#[must_use]
pub const fn non_negative_length(value: f32) -> Option<f32> {
    if value < 0.0 {
        None
    } else {
        finite_scalar(value)
    }
}

/// Helper to validate and normalize a pair of finite f32 values.
#[inline]
pub(crate) const fn new_pair(x: f32, y: f32) -> Option<(f32, f32)> {
    match (finite_scalar(x), finite_scalar(y)) {
        (Some(nx), Some(ny)) => Some((nx, ny)),
        _ => None,
    }
}

/// Generic length unit in document points.
///
/// This is an input type that does not validate its contents.
/// Use [`StrokeWidth`](super::StrokeWidth) for a validated length with
/// construction that rejects non-finite or negative values.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Points(pub f32);

impl Points {
    /// Return the inner value.
    #[must_use]
    pub const fn value(&self) -> f32 { self.0 }
}

/// Error returned when constructing a [`UnitF32`] from an `f32` fails.
#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitF32Error {
    /// The supplied value was non-finite (NaN or infinity).
    #[error("value must be finite")]
    NonFinite,
    /// The supplied value was finite but outside the range `0.0..=1.0`.
    #[error("value out of range, expected 0.0..=1.0")]
    OutOfRange,
}

/// Unit float in the range [0.0, 1.0].
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct UnitF32(f32);

impl UnitF32 {
    /// Return the inner value.
    #[must_use]
    pub const fn value(&self) -> f32 { self.0 }
}

impl TryFrom<f32> for UnitF32 {
    type Error = UnitF32Error;

    fn try_from(raw: f32) -> Result<Self, Self::Error> {
        let v = finite_scalar(raw).ok_or(UnitF32Error::NonFinite)?;
        if !(0.0..=1.0).contains(&v) {
            return Err(UnitF32Error::OutOfRange);
        }
        Ok(Self(v))
    }
}

/// Opacity value (0.0..=1.0).
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Opacity(f32);

impl Opacity {
    /// Construct a new opacity.
    ///
    /// Returns `Some(Opacity)` containing the normalized value. The `UnitF32`
    /// type already guarantees the value is finite and within [0.0, 1.0], so
    /// this constructor always succeeds. Returns `Option` for API consistency
    /// with other payload constructors.
    #[must_use]
    pub const fn new(value: UnitF32) -> Option<Self> { Some(Self(normalize_float(value.0))) }

    /// Return the opacity value.
    #[must_use]
    pub const fn value(&self) -> f32 { self.0 }
}

impl std::hash::Hash for Opacity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { self.0.to_bits().hash(state); }
}

impl Eq for Opacity {}

/// Angle in degrees.
///
/// This is an input type that does not validate its contents.
/// Use [`Rotation`](super::Rotation) for a validated angle with construction
/// that rejects non-finite values.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Degrees(pub f32);

impl Degrees {
    /// Return the inner value.
    #[must_use]
    pub const fn value(&self) -> f32 { self.0 }
}
