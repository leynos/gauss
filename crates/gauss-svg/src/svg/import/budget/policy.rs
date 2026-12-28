//! Transactional counters shared by the SVG importer and its proof harness.

/// Independent units that can exhaust an SVG import allowance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportUnit {
    /// XML nodes, including the synthetic root.
    XmlNodes,
    /// Drawable paths.
    Shapes,
    /// Gradients, patterns and symbols.
    Resources,
    /// Gradient stops.
    Stops,
    /// Anchors and segments.
    PathItems,
    /// UTF-8 bytes retained in opaque content.
    OpaqueBytes,
}

/// Counts refer to retained items, independent of collection capacity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Counts {
    /// Drawable paths.
    pub(super) shapes: usize,
    /// Shared definitions across all kinds.
    pub(super) resources: usize,
    /// Stops across all gradients.
    pub(super) stops: usize,
    /// Anchors plus segments, including each initial move.
    pub(super) path_items: usize,
    /// Raw bodies and opaque attribute names and values.
    pub(super) opaque_bytes: usize,
}

/// Reject both wraparound and excess. An exact fit is valid.
fn total(used: usize, delta: usize, cap: usize, unit: ImportUnit) -> Result<usize, ImportUnit> {
    used.checked_add(delta)
        .filter(|sum| *sum <= cap)
        .ok_or(unit)
}

impl Counts {
    /// Stage another retained string before copying any part of a resource.
    ///
    /// For example, an overflowing value length leaves the staged count intact.
    pub(super) fn add_text(&mut self, text: &str) -> Result<(), ImportUnit> {
        self.opaque_bytes = self
            .opaque_bytes
            .checked_add(text.len())
            .ok_or(ImportUnit::OpaqueBytes)?;
        Ok(())
    }

    /// Commit only when all five dimensions fit, even on a last-field refusal.
    ///
    /// For example, a symbol whose body exceeds the limit uses no resource slot.
    pub(super) fn reserve(&mut self, delta: Self, cap: Self) -> Result<(), ImportUnit> {
        *self = Self {
            shapes: total(self.shapes, delta.shapes, cap.shapes, ImportUnit::Shapes)?,
            resources: total(
                self.resources,
                delta.resources,
                cap.resources,
                ImportUnit::Resources,
            )?,
            stops: total(self.stops, delta.stops, cap.stops, ImportUnit::Stops)?,
            path_items: total(
                self.path_items,
                delta.path_items,
                cap.path_items,
                ImportUnit::PathItems,
            )?,
            opaque_bytes: total(
                self.opaque_bytes,
                delta.opaque_bytes,
                cap.opaque_bytes,
                ImportUnit::OpaqueBytes,
            )?,
        };
        Ok(())
    }
}
