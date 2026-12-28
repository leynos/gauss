//! One import ledger for all retained collections and opaque text.

use super::SvgImportError;

mod policy;
use policy::Counts;
pub use policy::ImportUnit;

#[cfg(test)]
mod tests;

/// XML parser limit, including its synthetic document node.
pub(in crate::svg) const XML_NODES: u32 = 524_288;

impl std::fmt::Display for ImportUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::XmlNodes => "XML nodes",
            Self::Shapes => "shapes",
            Self::Resources => "resources",
            Self::Stops => "gradient stops",
            Self::PathItems => "path items",
            Self::OpaqueBytes => "opaque bytes",
        })
    }
}

/// Production profile applied to every new document.
const LIMITS: Counts = Counts {
    shapes: 131_072,
    resources: 4_096,
    stops: 65_536,
    path_items: 1_048_576,
    opaque_bytes: 4 * 1024 * 1024,
};

/// A fresh ledger belongs to one import. Any error discards that import.
#[derive(Default)]
pub(super) struct Budget(Counts);

impl From<ImportUnit> for SvgImportError {
    fn from(unit: ImportUnit) -> Self { Self::LimitExceeded(unit) }
}

/// A retained object and its opaque text share a single admission decision.
#[derive(Clone, Copy)]
pub(super) enum Owner<'a> {
    /// Drawable path with optional Gauss attributes.
    Shape,
    /// Definition with its retained raw body, empty for typed gradients.
    Resource(&'a str),
}

impl Budget {
    /// Include decoded names and values in the same reservation as their owner.
    pub(super) fn object<'a, 'input: 'a>(
        &mut self,
        owner: Owner<'_>,
        attrs: impl Iterator<Item = roxmltree::Attribute<'a, 'input>>,
    ) -> Result<(), SvgImportError> {
        let mut delta = Counts::default();
        match owner {
            Owner::Shape => delta.shapes = 1,
            Owner::Resource(body) => {
                delta.resources = 1;
                delta.add_text(body)?;
            }
        }
        for attr in attrs {
            delta.add_text(attr.name())?;
            delta.add_text(attr.value())?;
        }
        self.0.reserve(delta, LIMITS).map_err(Into::into)
    }

    /// Charge a metadata block before retaining its raw XML.
    pub(super) fn metadata(&mut self, body: &str) -> Result<(), SvgImportError> {
        let delta = Counts {
            opaque_bytes: body.len(),
            ..Counts::default()
        };
        self.0.reserve(delta, LIMITS).map_err(Into::into)
    }

    /// Reserve one stop for the current gradient.
    pub(super) fn stop(&mut self) -> Result<(), SvgImportError> {
        let delta = Counts {
            stops: 1,
            ..Counts::default()
        };
        self.0.reserve(delta, LIMITS).map_err(Into::into)
    }

    /// Reserve all items for one command, for example two for a cubic.
    pub(super) fn path_items(&mut self, items: usize) -> Result<(), SvgImportError> {
        let delta = Counts {
            path_items: items,
            ..Counts::default()
        };
        self.0.reserve(delta, LIMITS).map_err(Into::into)
    }
}
