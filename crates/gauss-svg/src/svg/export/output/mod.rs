//! One private buffer for a checked export. A failed render drops its prefix.

use std::fmt::{self, Write};

use super::{ExportOptions, SvgExportError, export_svg_inner};
use crate::svg::{import::import_svg_with_resources, source::admits_append};

/// Only the renderer may append. No partial output escapes on error.
struct Output {
    /// UTF-8 bytes emitted so far, excluding unused allocation capacity.
    text: String,
    /// Inclusive limit shared with source admission.
    limit: usize,
}

impl Write for Output {
    fn write_str(&mut self, chunk: &str) -> fmt::Result {
        if !admits_append(self.text.len(), chunk.len(), self.limit) {
            return Err(fmt::Error);
        }
        self.text.push_str(chunk);
        Ok(())
    }
}

/// Validate the actual native bytes against every active import limit.
/// Web exports share the byte ceiling but need not be editable documents.
pub(super) fn render(options: ExportOptions<'_>, limit: usize) -> Result<String, SvgExportError> {
    let mut output = Output {
        text: String::new(),
        limit,
    };
    export_svg_inner(&mut output, options).map_err(|_| SvgExportError::OutputTooLarge)?;
    if options.mode.includes_gauss_metadata() {
        import_svg_with_resources(&output.text).map_err(SvgExportError::Reopen)?;
    }
    Ok(output.text)
}

#[cfg(test)]
mod tests;
