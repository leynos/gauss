//! Gauss-namespaced attribute extraction from SVG documents.

use super::{Budget, SvgImportError};
use crate::{model::GaussAttribute, svg::metadata::GAUSS_METADATA_NAMESPACE};

/// Gauss-specific metadata extracted from a shape element.
pub(super) struct ShapeGaussMetadata {
    /// Value of `gauss:id`, if present.
    pub gauss_id: Option<String>,
    /// Value of `gauss:name`, if present.
    pub name: Option<String>,
    /// Whether `gauss:locked` is `"true"`.
    pub locked: bool,
    /// Whether `gauss:hidden` is `"true"`.
    pub hidden: bool,
    /// Unknown `gauss:*` attributes preserved for forward compatibility.
    pub opaque_attrs: Vec<GaussAttribute>,
}

/// Extract raw inner content of the first `<metadata>` element.
///
/// Returns:
/// - `None` if there is no `<metadata>` element at all.
/// - `Some(String::new())` if `<metadata>` exists but is empty.
/// - `Some(contents)` with the raw inner XML if it has children.
pub(super) fn extract_metadata_block(
    document: &roxmltree::Document<'_>,
    budget: &mut Budget,
) -> Result<Option<String>, SvgImportError> {
    let root = document.root_element();

    let Some(metadata_node) = root
        .children()
        .find(|child| child.is_element() && child.tag_name().name() == "metadata")
    else {
        return Ok(None);
    };

    let body = super::inner_xml(metadata_node);
    budget.metadata(body)?;
    Ok(Some(body.to_owned()))
}

/// Read Gauss metadata attributes from one already parsed node.
///
/// Only attributes in the canonical Gauss namespace are considered. The
/// exact value `"true"` sets `locked` or `hidden`; for example, `"TRUE"`
/// leaves either flag false. Other namespaced attributes are retained as
/// opaque metadata.
pub(super) fn extract_gauss_metadata_from_node(
    node: roxmltree::Node<'_, '_>,
    budget: &mut Budget,
) -> Result<ShapeGaussMetadata, SvgImportError> {
    budget.object(
        super::budget::Owner::Shape,
        node.attributes().filter(|attr| {
            attr.namespace() == Some(GAUSS_METADATA_NAMESPACE)
                && !matches!(attr.name(), "id" | "name" | "locked" | "hidden")
        }),
    )?;
    let mut meta = ShapeGaussMetadata {
        gauss_id: None,
        name: None,
        locked: false,
        hidden: false,
        opaque_attrs: Vec::new(),
    };

    for attr in node.attributes() {
        if attr.namespace() != Some(GAUSS_METADATA_NAMESPACE) {
            continue;
        }

        let local_name = attr.name();
        let value = attr.value();

        match local_name {
            "id" => meta.gauss_id = Some(value.to_owned()),
            "name" => meta.name = Some(value.to_owned()),
            "locked" => meta.locked = value == "true",
            "hidden" => meta.hidden = value == "true",
            _ => {
                meta.opaque_attrs
                    .push(GaussAttribute::new(local_name, value));
            }
        }
    }

    Ok(meta)
}
