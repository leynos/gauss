//! Shape-level Gauss metadata attribute serialization helpers.

use std::fmt;

use slotmap::Key;

use crate::{
    model::{GaussAttribute, Shape},
    svg::metadata::shape_id_to_hex,
};

/// Append the non-null ID, optional escaped name, true flags, and opaque
/// metadata.
///
/// Example: A null-ID locked shape emits `gauss:locked="true"` without
/// `gauss:id`.
pub(super) fn write_shape_gauss_metadata(out: &mut dyn fmt::Write, shape: &Shape) -> fmt::Result {
    if !shape.id.is_null() {
        let hex = shape_id_to_hex(shape.id);
        write!(out, r#" gauss:id="{hex}""#)?;
    }
    if let Some(name) = shape.name.as_deref() {
        out.write_str(r#" gauss:name=""#)?;
        write_escaped(out, name)?;
        out.write_char('"')?;
    }
    if shape.locked {
        out.write_str(r#" gauss:locked="true""#)?;
    }
    if shape.hidden {
        out.write_str(r#" gauss:hidden="true""#)?;
    }
    write_opaque_gauss_attrs(out, &shape.gauss_metadata)?;
    Ok(())
}

/// Append opaque Gauss attributes, escaping values while inserting names as
/// stored.
///
/// Example: Value `a&b` becomes `a&amp;b`; its attribute name is unchanged.
fn write_opaque_gauss_attrs(out: &mut dyn fmt::Write, metadata: &[GaussAttribute]) -> fmt::Result {
    for attr in metadata {
        write!(out, r#" gauss:{}=""#, attr.name)?;
        write_escaped(out, &attr.value)?;
        out.write_char('"')?;
    }
    Ok(())
}

/// Escape `&`, `"`, `<`, `>`, and `'` for an XML attribute value.
///
/// Example: `a&<b` becomes `a&amp;&lt;b`; other characters pass through.
fn write_escaped(out: &mut dyn fmt::Write, value: &str) -> fmt::Result {
    for ch in value.chars() {
        match ch {
            '&' => out.write_str("&amp;"),
            '"' => out.write_str("&quot;"),
            '<' => out.write_str("&lt;"),
            '>' => out.write_str("&gt;"),
            '\'' => out.write_str("&apos;"),
            _ => out.write_char(ch),
        }?;
    }
    Ok(())
}
