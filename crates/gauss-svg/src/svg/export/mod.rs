//! SVG export for the Gauss document model.
mod defs;
mod output;
mod paint;
mod shape_metadata;
use std::fmt;

use paint::write_shape_path;

use crate::{
    model::{Document, GradientId, Paint, PatternId, ResourceStore},
    svg::{
        import::SvgImportError,
        metadata::gauss_namespace_declaration,
        source::MAX_SOURCE_BYTES,
    },
};
/// Errors returned by checked SVG export entry points such as
/// [`export_svg_with_resources_checked`],
/// [`export_svg_with_resources_web_ready_checked`], and
/// [`export_svg_with_metadata_checked`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SvgExportError {
    /// The rendered UTF-8 bytes would exceed the SVG source ceiling.
    OutputTooLarge,
    /// The native document would fail the active import profile.
    Reopen(SvgImportError),
    /// A shape references a gradient ID that does not exist in `ResourceStore`.
    MissingGradientReference(GradientId),
    /// A shape references a pattern ID that does not exist in `ResourceStore`.
    MissingPatternReference(PatternId),
}
impl std::fmt::Display for SvgExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutputTooLarge => SvgImportError::SourceTooLarge.fmt(f),
            Self::Reopen(error) => write!(f, "native SVG cannot reopen: {error}"),
            Self::MissingGradientReference(id) => {
                write!(f, "shape references missing gradient resource '{id:?}'")
            }
            Self::MissingPatternReference(id) => {
                write!(f, "shape references missing pattern resource '{id:?}'")
            }
        }
    }
}
impl std::error::Error for SvgExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Reopen(error) => Some(error),
            _ => None,
        }
    }
}
/// Export a document to SVG without shared resources.
#[must_use]
pub fn export_svg(doc: &Document, canvas_size: CanvasSize) -> String {
    export_svg_with_resources(doc, &ResourceStore::new(), canvas_size)
}
/// Export a document to an SVG string with explicit shared resources.
#[must_use]
pub fn export_svg_with_resources(
    doc: &Document,
    resources: &ResourceStore,
    canvas_size: CanvasSize,
) -> String {
    export_svg_with_options(ExportOptions::new(doc, resources, canvas_size))
}
/// Export a document to SVG with shared resources.
/// # Errors
/// Returns [`SvgExportError`] for dangling paints, excess output bytes or,
/// for native output, a failed reimport.
pub fn export_svg_with_resources_checked(
    doc: &Document,
    resources: &ResourceStore,
    canvas_size: CanvasSize,
) -> Result<String, SvgExportError> {
    export_svg_with_options_checked(ExportOptions::new(doc, resources, canvas_size))
}
/// Export a document for web usage, stripping all Gauss metadata.
#[must_use]
pub fn export_svg_with_resources_web_ready(
    doc: &Document,
    resources: &ResourceStore,
    canvas_size: CanvasSize,
) -> String {
    export_svg_with_options(ExportOptions::new(doc, resources, canvas_size).web_ready())
}
/// Export a web-ready SVG and validate resource references.
/// # Errors
/// Returns [`SvgExportError`] for dangling paints, excess output bytes or,
/// for native output, a failed reimport.
pub fn export_svg_with_resources_web_ready_checked(
    doc: &Document,
    resources: &ResourceStore,
    canvas_size: CanvasSize,
) -> Result<String, SvgExportError> {
    export_svg_with_options_checked(ExportOptions::new(doc, resources, canvas_size).web_ready())
}

/// Canvas dimensions used by SVG export operations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasSize {
    /// Canvas width in document units.
    pub width: f32,
    /// Canvas height in document units.
    pub height: f32,
}
impl CanvasSize {
    /// Create a new canvas size.
    #[must_use]
    pub const fn new(width: f32, height: f32) -> Self { Self { width, height } }
}

/// Metadata policy for SVG export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportMode {
    /// Preserve Gauss metadata and namespace output.
    GaussWithMetadata,
    /// Strip Gauss metadata and namespace output for web publishing.
    WebReady,
}
impl ExportMode {
    /// Return whether this mode preserves Gauss metadata and namespace output.
    ///
    /// Example: `GaussWithMetadata` returns `true`; `WebReady` returns `false`.
    #[must_use]
    const fn includes_gauss_metadata(self) -> bool { matches!(self, Self::GaussWithMetadata) }
}
/// Export options for metadata-aware SVG export.
#[derive(Clone, Copy)]
pub struct ExportOptions<'a> {
    /// Document to export.
    pub doc: &'a Document,
    /// Shared resources used by paint and defs export.
    pub resources: &'a ResourceStore,
    /// Canvas dimensions in document units.
    pub canvas_size: CanvasSize,
    /// Optional raw metadata block content.
    /// Ignored when [`Self::mode`] is [`ExportMode::WebReady`].
    pub metadata_block: Option<&'a str>,
    /// Metadata policy for this export operation.
    pub mode: ExportMode,
}
impl<'a> ExportOptions<'a> {
    /// Create export options with no metadata block.
    #[must_use]
    pub const fn new(
        doc: &'a Document,
        resources: &'a ResourceStore,
        canvas_size: CanvasSize,
    ) -> Self {
        Self {
            doc,
            resources,
            canvas_size,
            metadata_block: None,
            mode: ExportMode::GaussWithMetadata,
        }
    }
    /// Attach metadata block content that should be preserved verbatim.
    #[must_use]
    pub const fn with_metadata_block(mut self, metadata_block: &'a str) -> Self {
        self.metadata_block = Some(metadata_block);
        self
    }
    /// Mark this export as web-ready (strip Gauss metadata and metadata blocks).
    #[must_use]
    pub const fn web_ready(mut self) -> Self {
        self.mode = ExportMode::WebReady;
        self
    }
}
/// Export a document according to [`ExportOptions`].
#[must_use]
pub(crate) fn export_svg_with_options(options: ExportOptions<'_>) -> String {
    Render(options).to_string()
}

/// Export a document according to [`ExportOptions`] with resource validation.
///
/// # Errors
/// Returns [`SvgExportError`] for dangling paints, excess output bytes or,
/// for native output, a failed reimport.
pub(crate) fn export_svg_with_options_checked(
    options: ExportOptions<'_>,
) -> Result<String, SvgExportError> {
    validate_resource_references(options.doc, options.resources)?;
    output::render(options, MAX_SOURCE_BYTES)
}
/// Export a document to an SVG string with metadata block preservation.
///
/// This helper always forces [`ExportOptions::mode`] to
/// [`ExportMode::GaussWithMetadata`] while preserving all other fields from
/// `options`.
#[must_use]
pub fn export_svg_with_metadata(options: ExportOptions<'_>) -> String {
    export_svg_with_options(ExportOptions {
        mode: ExportMode::GaussWithMetadata,
        ..options
    })
}
/// Unchecked compatibility exports write to an infallible string formatter.
struct Render<'a>(ExportOptions<'a>);

impl fmt::Display for Render<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { export_svg_inner(out, self.0) }
}

/// Render the header, definitions, optional metadata, draw-order shapes, and
/// closing root tag.
///
/// Resource validation belongs to the checked wrapper, not this renderer.
/// Example: Web-ready output omits the Gauss namespace and metadata block.
fn export_svg_inner(out: &mut dyn fmt::Write, options: ExportOptions<'_>) -> fmt::Result {
    let preserve_gauss_metadata = options.mode.includes_gauss_metadata();
    write_svg_header(out, options.canvas_size, preserve_gauss_metadata)?;
    defs::write_defs(out, options.resources, preserve_gauss_metadata)?;
    if preserve_gauss_metadata {
        write_metadata_block(out, options.metadata_block)?;
    }
    for shape in options.doc.iter_in_draw_order() {
        write_shape_path(out, options.resources, shape, preserve_gauss_metadata)?;
    }
    out.write_str("</svg>\n")?;
    Ok(())
}
/// Export a document to SVG with metadata block preservation.
///
/// This helper always forces [`ExportOptions::mode`] to
/// [`ExportMode::GaussWithMetadata`] while preserving all other fields from
/// `options`.
///
/// # Errors
/// Returns [`SvgExportError`] for dangling paints, excess output bytes or,
/// for native output, a failed reimport.
pub fn export_svg_with_metadata_checked(
    options: ExportOptions<'_>,
) -> Result<String, SvgExportError> {
    export_svg_with_options_checked(ExportOptions {
        mode: ExportMode::GaussWithMetadata,
        ..options
    })
}
/// Convert alpha from `0`–`255` to SVG opacity on the `0.0`–`1.0` scale.
///
/// Example: `255` produces `1.0`; `0` produces `0.0`.
#[expect(
    clippy::float_arithmetic,
    reason = "scaling a byte alpha into the unit interval requires division"
)]
#[must_use]
pub(super) const fn opacity_from_alpha(alpha: u8) -> f32 { (alpha as f32) / 255.0 }
/// Write the XML declaration and SVG root with canvas dimensions.
///
/// The canonical Gauss namespace is included only when requested.
/// Example: `false` omits `xmlns:gauss` from the root element.
fn write_svg_header(
    out: &mut dyn fmt::Write,
    canvas_size: CanvasSize,
    include_gauss_namespace: bool,
) -> fmt::Result {
    out.write_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#)?;
    out.write_char('\n')?;
    let gauss_attr = if include_gauss_namespace {
        let gauss_namespace = gauss_namespace_declaration();
        format!(" {gauss_namespace}")
    } else {
        String::new()
    };
    write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg"{gauss_attr} width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#,
        gauss_attr = gauss_attr,
        width = canvas_size.width,
        height = canvas_size.height,
    )?;
    out.write_char('\n')?;
    Ok(())
}
/// Wrap present metadata content; `None` writes nothing.
///
/// Content is copied as supplied, with a newline added when needed.
/// Example: `"..."` becomes `<metadata>...\n</metadata>\n`.
fn write_metadata_block(out: &mut dyn fmt::Write, metadata_block: Option<&str>) -> fmt::Result {
    let Some(content) = metadata_block else {
        return Ok(());
    };
    out.write_str("<metadata>")?;
    out.write_str(content)?;
    if !content.ends_with('\n') {
        out.write_char('\n')?;
    }
    out.write_str("</metadata>\n")?;
    Ok(())
}
/// Check both paints on each shape in draw order, stopping at the first
/// missing reference.
///
/// Missing gradients and patterns return their corresponding error; solid and
/// no-paint values pass.
/// Example: A missing fill pattern returns `MissingPatternReference`.
fn validate_resource_references(
    doc: &Document,
    resources: &ResourceStore,
) -> Result<(), SvgExportError> {
    for shape in doc.iter_in_draw_order() {
        validate_paint_reference(shape.style.stroke, resources)?;
        validate_paint_reference(shape.style.fill, resources)?;
    }
    Ok(())
}
/// Check a gradient or pattern paint against the resource store.
///
/// Solid and no-paint values pass without a lookup.
/// Example: A missing pattern ID returns `MissingPatternReference`.
fn validate_paint_reference(paint: Paint, resources: &ResourceStore) -> Result<(), SvgExportError> {
    match paint {
        Paint::Gradient { id, .. } if resources.gradient(id).is_none() => {
            Err(SvgExportError::MissingGradientReference(id))
        }
        Paint::Pattern { id, .. } if resources.pattern(id).is_none() => {
            Err(SvgExportError::MissingPatternReference(id))
        }
        Paint::None | Paint::Solid(_) | Paint::Gradient { .. } | Paint::Pattern { .. } => Ok(()),
    }
}
#[cfg(test)]
mod metadata_tests;
#[cfg(test)]
mod tests;
