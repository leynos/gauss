//! Byte admission shared by SVG readers, string imports and native save.

use std::io::{self, Read};

use super::import::SvgImportError;

mod policy;
pub(super) use policy::admits_append;

#[cfg(test)]
mod tests;

/// Inclusive size of an SVG source, in bytes before UTF-8 decoding.
pub const MAX_SOURCE_BYTES: usize = 8 * 1024 * 1024;

/// Check encoded size before parsing or publishing native SVG.
///
/// # Errors
///
/// Returns [`SvgImportError::SourceTooLarge`] for excess input.
///
/// ```
/// use gauss_svg::svg::source::{MAX_SOURCE_BYTES, check_source_size};
/// check_source_size(MAX_SOURCE_BYTES)?;
/// # Ok::<(), gauss_svg::svg::import::SvgImportError>(())
/// ```
pub const fn check_source_size(bytes: usize) -> Result<(), SvgImportError> {
    check_limit(bytes, MAX_SOURCE_BYTES)
}

/// Translate the scalar decision into the public import diagnostic.
const fn check_limit(bytes: usize, limit: usize) -> Result<(), SvgImportError> {
    if policy::admits(bytes, limit) {
        Ok(())
    } else {
        Err(SvgImportError::SourceTooLarge)
    }
}

/// Failures before a source can be handed to the XML parser.
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    /// The reader failed before reaching EOF or the lookahead byte.
    #[error("SVG read failed: {0}")]
    Read(#[from] io::Error),
    /// The admitted bytes did not decode as UTF-8.
    #[error("invalid SVG UTF-8: {0}")]
    Encoding(#[from] std::str::Utf8Error),
    /// The source exceeded the byte budget.
    #[error(transparent)]
    Admission(#[from] SvgImportError),
}

/// Read at most one byte beyond the source limit, then decode an admitted file.
///
/// # Errors
///
/// Returns [`SourceError`] for I/O, excess length or invalid UTF-8.
///
/// ```
/// let svg = gauss_svg::svg::source::read_source(&b"<svg/>"[..])?;
/// assert_eq!(svg, "<svg/>", "preserve all source bytes");
/// # Ok::<(), gauss_svg::svg::source::SourceError>(())
/// ```
pub fn read_source(reader: impl Read) -> Result<String, SourceError> {
    read_bounded(reader, MAX_SOURCE_BYTES)
}

/// A successful read of exactly the limit needs an EOF observation to rule
/// out a truncated document. Reject unrepresentable caps before reading.
fn read_bounded(reader: impl Read, limit: usize) -> Result<String, SourceError> {
    let cap = policy::lookahead(limit)
        .and_then(|length| u64::try_from(length).ok())
        .ok_or(SvgImportError::SourceTooLarge)?;
    let mut bytes = Vec::new();
    reader.take(cap).read_to_end(&mut bytes)?;
    check_limit(bytes.len(), limit)?;
    Ok(String::from_utf8(bytes).map_err(|error| error.utf8_error())?)
}
