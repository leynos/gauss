//! SVG `<defs>` block writing for resource definitions.
//!
//! Extracted from the main export module to keep file sizes manageable.

use std::fmt;

use super::opacity_from_alpha;
use crate::model::{GradientKind, PatternResource, ResourceStore, SymbolResource, format_hex_rgb};

/// Write the `<defs>` block for shared resources.
pub(super) fn write_defs(
    out: &mut dyn fmt::Write,
    resources: &ResourceStore,
    preserve_gauss_metadata: bool,
) -> fmt::Result {
    if resources.is_empty() {
        return Ok(());
    }

    out.write_str("<defs>\n")?;

    for (_id, gradient) in resources.gradients() {
        write_gradient(out, gradient)?;
    }

    for (_id, pattern) in resources.patterns() {
        write_pattern(out, pattern, preserve_gauss_metadata)?;
    }

    for (_id, symbol) in resources.symbols() {
        write_symbol(out, symbol, preserve_gauss_metadata)?;
    }

    out.write_str("</defs>\n")?;
    Ok(())
}

/// Dispatch a gradient to its linear or radial SVG writer.
///
/// Example: A linear gradient starts with `<linearGradient>`; a radial one
/// starts with `<radialGradient>`.
fn write_gradient(out: &mut dyn fmt::Write, gradient: &crate::model::Gradient) -> fmt::Result {
    match &gradient.kind {
        GradientKind::Linear(data) => write_linear_gradient(out, gradient.svg_id.as_str(), data),
        GradientKind::Radial(data) => write_radial_gradient(out, gradient.svg_id.as_str(), data),
    }
}

/// Emit a linear gradient with its endpoint coordinates and stop elements.
///
/// Example: The `start` and `end` points supply the `x1`/`y1` and `x2`/`y2`
/// attributes on `<linearGradient>`.
fn write_linear_gradient(
    out: &mut dyn fmt::Write,
    svg_id: &str,
    data: &crate::model::LinearGradient,
) -> fmt::Result {
    write!(
        out,
        r#"<linearGradient id="{}" x1="{}" y1="{}" x2="{}" y2="{}">"#,
        svg_id, data.start.x, data.start.y, data.end.x, data.end.y
    )?;
    out.write_char('\n')?;

    for stop in &data.stops {
        write_gradient_stop(out, *stop)?;
    }

    out.write_str("</linearGradient>\n")?;
    Ok(())
}

/// Emit a radial gradient with its centre, radius, optional focal point, and
/// stops.
///
/// Example: When `focal` is `None`, the element has no `fx` or `fy` attributes.
fn write_radial_gradient(
    out: &mut dyn fmt::Write,
    svg_id: &str,
    data: &crate::model::RadialGradient,
) -> fmt::Result {
    write!(
        out,
        r#"<radialGradient id="{}" cx="{}" cy="{}" r="{}""#,
        svg_id, data.centre.x, data.centre.y, data.radius
    )?;

    if let Some(focal) = data.focal {
        write!(out, r#" fx="{}" fy="{}""#, focal.x, focal.y)?;
    }

    out.write_str(">\n")?;

    for stop in &data.stops {
        write_gradient_stop(out, *stop)?;
    }

    out.write_str("</radialGradient>\n")?;
    Ok(())
}

/// Emit a stop's offset, RGB colour, and alpha-derived opacity.
///
/// Example: Alpha `255` is written as `stop-opacity="1.0000"`.
fn write_gradient_stop(out: &mut dyn fmt::Write, stop: crate::model::GradientStop) -> fmt::Result {
    let stop_colour = format_hex_rgb(stop.colour);
    write!(
        out,
        r#"<stop offset="{}" stop-color="{}" stop-opacity="{:.4}" />"#,
        stop.offset,
        stop_colour,
        opacity_from_alpha(stop.colour.a)
    )?;
    out.write_char('\n')?;
    Ok(())
}

/// Append a pattern and its stored body with the selected attributes.
///
/// Example: An empty body leaves no text between its start and closing tag.
fn write_pattern(
    out: &mut dyn fmt::Write,
    pattern: &PatternResource,
    preserve_gauss_metadata: bool,
) -> fmt::Result {
    write!(out, r#"<pattern id="{}""#, pattern.svg_id)?;
    write_extra_attributes_filtered(out, &pattern.extra_attributes, preserve_gauss_metadata)?;
    out.write_char('>')?;
    if !pattern.body.is_empty() {
        out.write_str(pattern.body.as_str())?;
    }
    out.write_str("</pattern>\n")?;
    Ok(())
}

/// Append a symbol with its optional `viewBox`, stored body, and selected
/// attributes.
///
/// Example: `view_box: None` omits `viewBox` from the `<symbol>` start tag.
fn write_symbol(
    out: &mut dyn fmt::Write,
    symbol: &SymbolResource,
    preserve_gauss_metadata: bool,
) -> fmt::Result {
    write!(out, r#"<symbol id="{}""#, symbol.svg_id)?;
    if let Some(view_box) = symbol.view_box.as_deref() {
        write!(out, r#" viewBox="{view_box}""#)?;
    }
    write_extra_attributes_filtered(out, &symbol.extra_attributes, preserve_gauss_metadata)?;
    out.write_char('>')?;
    if !symbol.body.is_empty() {
        out.write_str(symbol.body.as_str())?;
    }
    out.write_str("</symbol>\n")?;
    Ok(())
}

/// Append every stored attribute name and value without escaping.
///
/// Example: `("data-kind", "rough")` adds ` data-kind="rough"` as written.
fn write_extra_attributes(
    out: &mut dyn fmt::Write,
    attributes: &[(String, String)],
) -> fmt::Result {
    for (name, value) in attributes {
        write!(out, r#" {name}="{value}""#)?;
    }
    Ok(())
}

/// Append stored attributes, omitting `gauss:` names when metadata is not
/// preserved.
///
/// Example: With preservation disabled, `gauss:hint` is omitted.
fn write_extra_attributes_filtered(
    out: &mut dyn fmt::Write,
    attributes: &[(String, String)],
    preserve_gauss_metadata: bool,
) -> fmt::Result {
    if preserve_gauss_metadata {
        write_extra_attributes(out, attributes)?;
        return Ok(());
    }

    for (name, value) in attributes {
        if !name.starts_with("gauss:") {
            write!(out, r#" {name}="{value}""#)?;
        }
    }
    Ok(())
}
