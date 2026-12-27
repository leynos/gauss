//! SVG resource and paint parsing helpers.

use roxmltree::Node;

pub(super) use super::types::{AttributeName, TagName};
use super::{Budget, SvgImportError, inner_xml};
use crate::model::{
    Gradient,
    GradientKind,
    LinearGradient,
    PatternResource,
    RadialGradient,
    ResourceStore,
    SymbolResource,
    Vec2,
};

mod paint;

use paint::parse_gradient_stops;
pub(super) use paint::parse_paint_with_opacity;

/// Parse SVG resource definitions into a [`ResourceStore`].
///
/// This currently imports gradients, patterns, and symbols from supported SVG
/// subsets used by Gauss import/export round-trip flows.
pub(super) fn parse_resources(
    svg: Node<'_, '_>,
    resources: &mut ResourceStore,
    budget: &mut Budget,
) -> Result<(), SvgImportError> {
    parse_linear_gradients(svg, resources, budget)?;
    parse_radial_gradients(svg, resources, budget)?;
    parse_patterns(svg, resources, budget)?;
    parse_symbols(svg, resources, budget)
}

/// Store each linear-gradient block with its parsed endpoints and stops.
///
/// Missing coordinates default to `(x1, y1) = (0, 0)` and `(x2, y2) = (1, 0)`;
/// for example, `<linearGradient/>` stores those endpoints and no stops.
/// Missing IDs become empty strings, and numeric or stop errors propagate.
fn parse_linear_gradients(
    svg: Node<'_, '_>,
    resources: &mut ResourceStore,
    budget: &mut Budget,
) -> Result<(), SvgImportError> {
    for block_content in elements(svg, TagName::new("linearGradient")) {
        budget.object(super::budget::Owner::Resource(""), std::iter::empty())?;
        let id = attribute_value(block_content, AttributeName::new("id"))
            .unwrap_or_default()
            .to_owned();
        let x1 = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("x1")),
            0.0,
        )?;
        let y1 = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("y1")),
            0.0,
        )?;
        let x2 = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("x2")),
            1.0,
        )?;
        let y2 = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("y2")),
            0.0,
        )?;
        let stops = parse_gradient_stops(block_content, budget)?;
        let gradient = Gradient::new(
            id,
            GradientKind::Linear(LinearGradient::new(
                Vec2::new(x1, y1),
                Vec2::new(x2, y2),
                stops,
            )),
        );
        let _gradient_id = resources.insert_gradient(gradient);
    }
    Ok(())
}

/// Store each radial-gradient block with its parsed centre, radius, and stops.
///
/// Missing centre coordinates and radius default to `0.5`; a focal point equal
/// to the centre is omitted. For example, `<radialGradient/>` stores centre
/// `(0.5, 0.5)`, radius `0.5`, and no focal point. Missing IDs become empty
/// strings, and numeric or stop errors propagate.
fn parse_radial_gradients(
    svg: Node<'_, '_>,
    resources: &mut ResourceStore,
    budget: &mut Budget,
) -> Result<(), SvgImportError> {
    for block_content in elements(svg, TagName::new("radialGradient")) {
        budget.object(super::budget::Owner::Resource(""), std::iter::empty())?;
        let id = attribute_value(block_content, AttributeName::new("id"))
            .unwrap_or_default()
            .to_owned();
        let cx = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("cx")),
            0.5,
        )?;
        let cy = parse_optional_f32(
            attribute_value(block_content, AttributeName::new("cy")),
            0.5,
        )?;
        let radius =
            parse_optional_f32(attribute_value(block_content, AttributeName::new("r")), 0.5)?;
        let r = crate::model::action::non_negative_length(radius)
            .ok_or(SvgImportError::InvalidNumber)?;
        let fx = parse_optional_f32(attribute_value(block_content, AttributeName::new("fx")), cx)?;
        let fy = parse_optional_f32(attribute_value(block_content, AttributeName::new("fy")), cy)?;
        let focal = if (fx - cx).abs() <= f32::EPSILON && (fy - cy).abs() <= f32::EPSILON {
            None
        } else {
            Some(Vec2::new(fx, fy))
        };
        let stops = parse_gradient_stops(block_content, budget)?;
        let gradient = Gradient::new(
            id,
            GradientKind::Radial(RadialGradient::new(Vec2::new(cx, cy), r, focal, stops)),
        );
        let _gradient_id = resources.insert_gradient(gradient);
    }
    Ok(())
}

/// Store pattern blocks with their inner body and non-ID attributes.
///
/// For example, a pattern with `id="p"` and `data-kind="tile"` stores the
/// body and `data-kind`; `id` is stored separately by the resource store.
fn parse_patterns(
    svg: Node<'_, '_>,
    resources: &mut ResourceStore,
    budget: &mut Budget,
) -> Result<(), SvgImportError> {
    parse_resource_blocks(
        svg,
        budget,
        TagName::new("pattern"),
        |id, body, extra_attributes, _block_content| {
            let _pattern_id = resources.insert_pattern(PatternResource::new_with_attributes(
                id,
                body,
                extra_attributes,
            ));
        },
    )
}

/// Store symbol blocks with their body, view box, and remaining attributes.
///
/// For example, a symbol's `viewBox` is stored separately while attributes
/// such as `data-kind` remain attached to the resource.
fn parse_symbols(
    svg: Node<'_, '_>,
    resources: &mut ResourceStore,
    budget: &mut Budget,
) -> Result<(), SvgImportError> {
    parse_resource_blocks(
        svg,
        budget,
        TagName::new("symbol"),
        |id, body, extra_attributes, block_content| {
            let view_box = attribute_value(block_content, AttributeName::new("viewBox"))
                .map(ToOwned::to_owned);
            let _symbol_id = resources.insert_symbol(SymbolResource::new_with_attributes(
                id,
                view_box,
                body,
                extra_attributes,
            ));
        },
    )
}

/// Pass each matching resource block's fields to `insert_fn`.
///
/// The callback receives the ID (empty when absent), inner body, attributes
/// other than separately stored fields, and the original block. For example,
/// excluding `id` passes it separately and leaves `data-kind` in the list.
fn parse_resource_blocks<'a, F>(
    svg: Node<'a, '_>,
    budget: &mut Budget,
    tag_name: TagName<'a>,
    mut insert_fn: F,
) -> Result<(), SvgImportError>
where
    F: FnMut(String, String, Vec<(String, String)>, Node<'_, '_>),
{
    let excluded_attributes: &[&str] = if tag_name.as_str() == "symbol" {
        &["id", "viewBox"]
    } else {
        &["id"]
    };
    for block_content in elements(svg, tag_name) {
        let body = inner_xml(block_content);
        let extras = || {
            block_content
                .attributes()
                .filter(|attr| !excluded_attributes.contains(&attr.name()))
        };
        budget.object(super::budget::Owner::Resource(body), extras())?;
        let id = attribute_value(block_content, AttributeName::new("id"))
            .unwrap_or_default()
            .to_owned();
        let extra_attributes = extras()
            .map(|attr| (attr.name().to_owned(), attr.value().to_owned()))
            .collect();
        insert_fn(id, body.to_owned(), extra_attributes, block_content);
    }
    Ok(())
}

/// Borrow a decoded unqualified attribute, such as a path's `d`.
pub(super) fn attribute_value<'a>(tag: Node<'a, '_>, name: AttributeName<'_>) -> Option<&'a str> {
    tag.attribute(name.as_str())
}

/// Visit matching elements in source order, including nested gradient stops.
fn elements<'a, 'input: 'a>(
    root: Node<'a, 'input>,
    name: TagName<'a>,
) -> impl Iterator<Item = Node<'a, 'input>> {
    root.descendants()
        .filter(move |node| node.is_element() && node.tag_name().name() == name.as_str())
}

/// Parse an optional floating-point attribute or use its default.
/// Missing input returns `default`; malformed text returns `InvalidNumber`.
fn parse_optional_f32(value: Option<&str>, default: f32) -> Result<f32, SvgImportError> {
    value.map_or(Ok(default), |raw| {
        raw.parse::<f32>()
            .ok()
            .and_then(crate::model::action::finite_scalar)
            .ok_or(SvgImportError::InvalidNumber)
    })
}
