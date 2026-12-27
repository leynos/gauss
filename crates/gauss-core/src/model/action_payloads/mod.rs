//! Payload types for Action variants.
//!
//! This module contains the value types used as payloads in Action enum variants,
//! extracted from action.rs to reduce file size and improve maintainability.

mod colour;
mod float;
mod geometry;
mod stroke;

pub use colour::{Colour, Rgb8};
#[cfg(test)]
pub use float::normalize_float;
pub use float::{
    Degrees,
    Opacity,
    Points,
    UnitF32,
    UnitF32Error,
    finite_scalar,
    non_negative_length,
};
pub use geometry::{Dimensions, Point, Position, Size};
pub use stroke::{Rotation, StrokeWidth};

#[cfg(test)]
mod tests;

#[cfg(any(test, kani))]
mod numeric_checks;
