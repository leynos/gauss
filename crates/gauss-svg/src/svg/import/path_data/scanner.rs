//! Borrow decimal text directly from the path, retaining one command at a time.

use super::{Command, SvgImportError, Vec2};
use crate::model::action::finite_scalar;

/// Consume one command letter and all its operands, or stop at end of input.
///
/// For example, `M0 0Z` leaves `Z` for the next call. Even a close command
/// consumes its letter, so a successful step always shortens the input.
pub(super) fn next_command(input: &mut &str) -> Result<Option<Command>, SvgImportError> {
    *input = input.trim_start_matches(separator);
    let Some(letter) = take_letter(input)? else {
        return Ok(None);
    };

    let command = match letter {
        'M' => Command::Move(point(input)?),
        'L' => Command::Line(point(input)?),
        'C' => Command::Cubic(point(input)?, point(input)?, point(input)?),
        'Z' => Command::Close,
        _ => return Err(SvgImportError::InvalidPathData),
    };
    Ok(Some(command))
}

/// For example, `-1+2` represents a single point with a positive ordinate.
fn point(input: &mut &str) -> Result<Vec2, SvgImportError> {
    Ok(Vec2::new(number(input)?, number(input)?))
}

/// Consume an optional sign followed by decimal text, never an exponent.
///
/// For example, `10-5` leaves `-5`. Keeping consecutive dots together lets
/// the decimal parser reject malformed input such as `1.2.3`.
fn number(input: &mut &str) -> Result<f32, SvgImportError> {
    let source = input.trim_start_matches(separator);
    let unsigned = source.strip_prefix(['+', '-']).unwrap_or(source);
    let rest = unsigned.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    let text = source
        .get(..source.len().saturating_sub(rest.len()))
        .ok_or(SvgImportError::InvalidPathData)?;
    let value = text
        .parse::<f32>()
        .ok()
        .and_then(finite_scalar)
        .ok_or(SvgImportError::InvalidPathData)?;
    *input = rest;
    Ok(value)
}

/// Commas and ASCII whitespace may repeat, as in `1,, 2`.
const fn separator(ch: char) -> bool { ch == ',' || ch.is_ascii_whitespace() }

/// Consume one ASCII byte, for example leaving an empty suffix after `Z`.
pub(super) fn take_letter(input: &mut &str) -> Result<Option<char>, SvgImportError> {
    let Some(&first) = input.as_bytes().first() else {
        return Ok(None);
    };
    *input = input.get(1..).ok_or(SvgImportError::InvalidPathData)?;
    Ok(Some(char::from(first)))
}
