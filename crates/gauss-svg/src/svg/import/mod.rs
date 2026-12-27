//! SVG import for the Gauss document model.
//!
//! This importer round-trips SVG emitted by
//! `crate::svg::export::export_svg_with_resources` and supports a practical
//! subset of user-authored files.

#![expect(
    clippy::float_arithmetic,
    reason = "SVG import requires floating-point parsing and scaling"
)]

use std::{error::Error, fmt};

use crate::{
    model::{Document, PaintStyle, Shape},
    svg::{metadata, metadata::NamespacePolicyError},
};

pub(super) mod budget;
use budget::Budget;
pub use budget::ImportUnit;
mod drawable;
mod gauss_attrs;
mod path_data;
mod resource_tags;
mod types;

/// Imported SVG state containing document geometry and shared resources.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedSvg {
    /// Imported document geometry.
    pub document: Document,
    /// Imported shared resources.
    pub resources: crate::model::ResourceStore,
    /// Raw content of the `<metadata>` block from the imported SVG, if present.
    pub gauss_metadata_block: Option<String>,
}

/// Errors returned by [`import_svg`] and [`import_svg_with_resources`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SvgImportError {
    /// Source bytes exceeded the inclusive native document limit.
    SourceTooLarge,
    /// The document would exceed a structural or retained-content limit.
    LimitExceeded(ImportUnit),
    /// The input did not contain valid UTF-8 XML-like data we can parse.
    MalformedSvg,
    /// A `<path>` element was missing its required `d` attribute.
    MissingPathData,
    /// A path `d` attribute contained an unsupported command.
    UnsupportedPathCommand(char),
    /// A path `d` attribute was syntactically invalid.
    InvalidPathData,
    /// A colour or paint attribute was present but not understood.
    InvalidColour,
    /// A numeric attribute was present but not understood.
    InvalidNumber,
    /// An opacity attribute was present but not understood.
    InvalidOpacity,
    /// The shape index exceeds the maximum representable z-index.
    ShapeIndexOverflow,
    /// A paint reference points to a missing resource.
    MissingReferencedResource(String),
    /// `gauss` prefix points to the wrong namespace URI.
    InvalidGaussNamespaceBinding(String),
    /// Gauss metadata was used without canonical `xmlns:gauss` declaration.
    MissingGaussNamespaceDeclaration,
}

impl fmt::Display for SvgImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceTooLarge => write!(
                f,
                "SVG source exceeds {} bytes",
                super::source::MAX_SOURCE_BYTES
            ),
            Self::LimitExceeded(unit) => write!(f, "SVG import limit exceeded for {unit}"),
            Self::MalformedSvg => write!(f, "malformed SVG"),
            Self::MissingPathData => write!(f, "missing path data attribute"),
            Self::UnsupportedPathCommand(cmd) => write!(f, "unsupported path command: {cmd}"),
            Self::InvalidPathData => write!(f, "invalid path data"),
            Self::InvalidColour => write!(f, "invalid colour"),
            Self::InvalidNumber => write!(f, "invalid number"),
            Self::InvalidOpacity => write!(f, "invalid opacity"),
            Self::ShapeIndexOverflow => write!(f, "shape index exceeds maximum z-index"),
            Self::MissingReferencedResource(id) => {
                write!(f, "paint references missing resource id '{id}'")
            }
            Self::InvalidGaussNamespaceBinding(found) => {
                write!(f, "invalid Gauss namespace binding '{found}'")
            }
            Self::MissingGaussNamespaceDeclaration => write!(
                f,
                "Gauss metadata requires canonical xmlns:gauss namespace declaration"
            ),
        }
    }
}

impl Error for SvgImportError {}

/// Import an SVG string as a [`Document`].
///
/// This compatibility helper imports shared resources but returns only document
/// geometry.
///
/// # Errors
///
/// Returns an [`SvgImportError`] for malformed SVG, unsupported commands, or
/// unsupported/invalid style attributes. A structural refusal identifies the
/// exhausted [`ImportUnit`] in [`SvgImportError::LimitExceeded`].
pub fn import_svg(svg: &str) -> Result<Document, SvgImportError> {
    import_svg_with_resources(svg).map(|imported| imported.document)
}

/// Import an SVG string including shared resources.
///
/// # Errors
///
/// Returns an [`SvgImportError`] for malformed SVG, unsupported commands, or
/// invalid references to resources. A structural refusal identifies the
/// exhausted [`ImportUnit`] in [`SvgImportError::LimitExceeded`].
pub fn import_svg_with_resources(svg: &str) -> Result<ImportedSvg, SvgImportError> {
    import_with_budget(svg, &mut Budget::default())
}

/// Share the same counters across all readers of the validated tree.
fn import_with_budget(svg: &str, budget: &mut Budget) -> Result<ImportedSvg, SvgImportError> {
    super::source::check_source_size(svg.len())?;
    let xml = metadata::parse_validated(svg).map_err(map_namespace_policy_error)?;
    let mut resources = crate::model::ResourceStore::new();
    resource_tags::parse_resources(xml.root_element(), &mut resources, budget)?;
    let gauss_metadata_block = gauss_attrs::extract_metadata_block(&xml, budget)?;
    let mut doc = Document::new();
    let paths = drawable::paths(xml.descendants(), classify_node);
    for (index, node) in paths.enumerate() {
        doc.append_shape(parse_shape_from_tag(node, index, &resources, budget)?);
    }

    Ok(ImportedSvg {
        document: doc,
        resources,
        gauss_metadata_block,
    })
}

/// Parse one path tag into a shape, using its position as the z-index.
///
/// The tag must provide `d`; an absent stroke width defaults to `1.0`, and
/// an index that cannot fit the z-index returns `ShapeIndexOverflow`. An
/// invalid Gauss ID becomes the default null ID. For example, omitting
/// `stroke-width` produces a shape with width `1.0`.
fn parse_shape_from_tag(
    tag_content: roxmltree::Node<'_, '_>,
    index: usize,
    resources: &crate::model::ResourceStore,
    budget: &mut Budget,
) -> Result<Shape, SvgImportError> {
    let gauss_meta = gauss_attrs::extract_gauss_metadata_from_node(tag_content, budget)?;
    let d = resource_tags::attribute_value(tag_content, resource_tags::AttributeName::from("d"))
        .ok_or(SvgImportError::MissingPathData)?;

    let stroke = resource_tags::parse_paint_with_opacity(
        tag_content,
        resource_tags::AttributeName::from("stroke"),
        resource_tags::AttributeName::from("stroke-opacity"),
        resources,
    )?;
    let fill = resource_tags::parse_paint_with_opacity(
        tag_content,
        resource_tags::AttributeName::from("fill"),
        resource_tags::AttributeName::from("fill-opacity"),
        resources,
    )?;

    let stroke_width = resource_tags::attribute_value(
        tag_content,
        resource_tags::AttributeName::from("stroke-width"),
    )
    .map(|value| {
        let raw = value
            .parse::<f32>()
            .map_err(|_| SvgImportError::InvalidNumber)?;
        crate::model::action::StrokeWidth::new(crate::model::action::Points(raw))
            .map(|width| width.value())
            .ok_or(SvgImportError::InvalidNumber)
    })
    .transpose()?
    .unwrap_or(1.0);

    let path = path_data::parse_path_data_with(d, |items| budget.path_items(items))?;
    let style = PaintStyle::new_with_paint(stroke, stroke_width, fill);

    let shape_id = gauss_meta
        .gauss_id
        .as_deref()
        .and_then(metadata::shape_id_from_hex)
        .unwrap_or_default();

    Ok(Shape {
        id: shape_id,
        z: index
            .try_into()
            .map_err(|_| SvgImportError::ShapeIndexOverflow)?,
        style,
        path,
        name: gauss_meta.name,
        locked: gauss_meta.locked,
        hidden: gauss_meta.hidden,
        gauss_metadata: gauss_meta.opaque_attrs,
    })
}

/// Preserve original XML spelling, including comments and entity references.
///
/// For example, an empty metadata element gives an empty string.
fn inner_xml<'a>(node: roxmltree::Node<'a, '_>) -> &'a str {
    let Some(first) = node.first_child() else {
        return "";
    };
    let last = node.last_child().unwrap_or(first);
    node.document()
        .input_text()
        .get(first.range().start..last.range().end)
        .unwrap_or_default()
}

/// Map each namespace preflight failure to its import error counterpart.
///
/// Invalid XML becomes `MalformedSvg`; a wrong `gauss` binding retains its
/// URI in `InvalidGaussNamespaceBinding`, and a missing declaration remains
/// `MissingGaussNamespaceDeclaration`. For example, the mapping preserves
/// the distinction between malformed XML and a missing declaration.
fn map_namespace_policy_error(error: NamespacePolicyError) -> SvgImportError {
    match error {
        NamespacePolicyError::NodeLimitExceeded => {
            SvgImportError::LimitExceeded(ImportUnit::XmlNodes)
        }
        NamespacePolicyError::InvalidXml => SvgImportError::MalformedSvg,
        NamespacePolicyError::InvalidGaussNamespaceBinding(found) => {
            SvgImportError::InvalidGaussNamespaceBinding(found)
        }
        NamespacePolicyError::MissingGaussNamespaceDeclaration => {
            SvgImportError::MissingGaussNamespaceDeclaration
        }
    }
}

/// Distinguish paths and excluded ancestors, including nested groups in defs.
fn classify_node(node: &roxmltree::Node<'_, '_>) -> (bool, bool) {
    let is_path = node.is_element() && node.tag_name().name() == "path";
    let inside_resource = is_path
        && node.ancestors().skip(1).any(|ancestor| {
            ancestor.is_element()
                && matches!(ancestor.tag_name().name(), "defs" | "pattern" | "symbol")
        });
    (is_path, inside_resource)
}

#[cfg(test)]
mod single_parse_tests;
