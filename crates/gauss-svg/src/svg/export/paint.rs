//! Shape path and paint rendering for SVG export.
//!
//! The parent exporter supplies each `Shape`, its `ResourceStore`, the metadata
//! policy and a fallible output sink. This module appends path geometry, paint
//! references, optional opacity attributes and, when requested, shape metadata.
//! The SVG header, shared `<defs>` and document traversal stay with the parent.
//!
//! A shape without anchors appends nothing.
//! In unchecked exports, an unresolved gradient or pattern reference serializes as `none`.
//! Checked public entry points validate references before calling this
//! serializer.

use std::fmt;

use super::{opacity_from_alpha, shape_metadata};
use crate::model::{Paint, ResourceStore, SegmentKind, Shape, format_hex_rgb};

/// Write a shape as an SVG path with geometry and paint resources.
/// A shape without anchors adds no output.
pub(super) fn write_shape_path(
    out: &mut dyn fmt::Write,
    resources: &ResourceStore,
    shape: &Shape,
    include_gauss_metadata: bool,
) -> fmt::Result {
    let Some(first) = shape.path.anchors.first() else {
        return Ok(());
    };
    out.write_str(r#"<path d=""#)?;
    write_path_data(out, shape, first)?;
    out.write_str(r#"" stroke=""#)?;
    let stroke = write_paint(out, shape.style.stroke, resources)?;
    write!(
        out,
        r#"" stroke-width="{}" fill=""#,
        shape.style.stroke_width
    )?;
    let fill = write_paint(out, shape.style.fill, resources)?;
    out.write_char('"')?;
    write_optional_opacity(out, "stroke-opacity", stroke)?;
    write_optional_opacity(out, "fill-opacity", fill)?;
    if include_gauss_metadata {
        shape_metadata::write_shape_gauss_metadata(out, shape)?;
    }
    out.write_str(" />\n")?;
    Ok(())
}

/// Stream geometry directly so even a single large path observes the cap.
fn write_path_data(
    out: &mut dyn fmt::Write,
    shape: &Shape,
    first: &crate::model::Anchor,
) -> fmt::Result {
    write!(out, "M {} {}", first.pos.x, first.pos.y)?;
    let pairs = shape
        .path
        .anchors
        .iter()
        .zip(shape.path.anchors.iter().skip(1));
    for (kind, (start, end)) in shape.path.segments.iter().zip(pairs) {
        match kind {
            SegmentKind::Line => write!(out, " L {} {}", end.pos.x, end.pos.y)?,
            SegmentKind::Cubic => write_cubic(out, start, end)?,
        }
    }
    if !shape.path.closed {
        return Ok(());
    }
    if let (SegmentKind::Cubic, Some(last)) =
        (shape.path.closing_segment, shape.path.anchors.last())
    {
        write_cubic(out, last, first)?;
    }
    out.write_str(" Z")
}

/// Use the same handle defaults for interior and closing curves.
fn write_cubic(
    out: &mut dyn fmt::Write,
    start: &crate::model::Anchor,
    end: &crate::model::Anchor,
) -> fmt::Result {
    let c1 = start.handle_out.unwrap_or(start.pos);
    let c2 = end.handle_in.unwrap_or(end.pos);
    write!(
        out,
        " C {} {} {} {} {} {}",
        c1.x, c1.y, c2.x, c2.y, end.pos.x, end.pos.y
    )
}

/// Stream paint references without copying an arbitrarily long resource ID.
/// Missing references in unchecked exports have the same opacity as no paint.
fn write_paint(
    out: &mut dyn fmt::Write,
    paint: Paint,
    resources: &ResourceStore,
) -> Result<f32, fmt::Error> {
    let reference = match paint {
        Paint::None => None,
        Paint::Solid(colour) => {
            out.write_str(&format_hex_rgb(colour))?;
            return Ok(opacity_from_alpha(colour.a));
        }
        Paint::Gradient { id, opacity } => resources
            .gradient(id)
            .map(|gradient| (gradient.svg_id.as_str(), opacity)),
        Paint::Pattern { id, opacity } => resources
            .pattern(id)
            .map(|pattern| (pattern.svg_id.as_str(), opacity)),
    };
    if let Some((svg_id, alpha)) = reference {
        write!(out, "url(#{svg_id})")?;
        Ok(opacity_from_alpha(alpha))
    } else {
        out.write_str("none")?;
        Ok(1.0)
    }
}

/// Append an opacity attribute unless the paint is `none` or nearly opaque.
/// For example, `none` or opacity near one adds no attribute.
#[expect(
    clippy::float_arithmetic,
    reason = "the near-opaque threshold needs a floating-point subtraction"
)]
fn write_optional_opacity(out: &mut dyn fmt::Write, attr: &str, opacity: f32) -> fmt::Result {
    const OPACITY_EPSILON: f32 = 1.0e-6;
    if opacity >= 1.0 - OPACITY_EPSILON {
        return Ok(());
    }
    write!(out, r#" {attr}="{opacity:.4}""#)?;
    Ok(())
}
