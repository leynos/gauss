//! Measure forward edits using the fields each prepared command can change.

use crate::model::{Command, Document, ShapeId};

/// A newly prepared action can affect only its targets. Retain the smallest
/// observation that distinguishes a surviving prefix from a rolled-back edit.
pub(super) enum Observation {
    /// Shape removal changes the number of shapes, even on partial failure.
    Count(usize),
    /// Reordering can change identity at each moved shape's starting index.
    Order(Vec<(usize, ShapeId)>),
    /// Deletion can shorten a path or remove the shape altogether.
    Anchors(usize, Vec<(usize, usize)>),
    /// Single-target writes and moves validate their targets before changing geometry.
    Atomic,
    /// Unclassified command variants require a full comparison if routed in future.
    Other(Vec<crate::model::Shape>),
}

impl Observation {
    /// Observe freshly prepared model actions and tool commands.
    pub(super) fn capture(command: &Command, document: &Document) -> Self {
        match command {
            Command::DeleteShapes { .. } | Command::InsertShape { .. } => {
                Self::Count(document.len())
            }
            Command::Reorder { operations } => Self::Order(
                operations
                    .iter()
                    .map(|op| (op.from_index, op.shape_id))
                    .collect(),
            ),
            Command::DeleteAnchors { deletions } => Self::Anchors(
                document.len(),
                deletions
                    .iter()
                    .map(|deletion| (deletion.shape_index, deletion.old_shape.path.anchors.len()))
                    .collect(),
            ),
            Command::SetSegmentKind { .. }
            | Command::InsertAnchorOnSegment { .. }
            | Command::InsertAnchor { .. }
            | Command::ClosePath { .. }
            | Command::MoveShapes { .. }
            | Command::MoveAnchor { .. }
            | Command::MoveHandle { .. } => Self::Atomic,
            _ => Self::Other(document.iter_in_draw_order().as_slice().to_vec()),
        }
    }

    /// Check the final document even when the command returned an error.
    pub(super) fn changed(&self, document: &Document, succeeded: bool) -> bool {
        match self {
            Self::Count(count) => document.len() != *count,
            Self::Order(targets) => targets
                .iter()
                .any(|&(index, id)| document.shape_id_at(index) != Some(id)),
            Self::Anchors(count, targets) => {
                document.len() != *count
                    || targets.iter().any(|&(index, len)| {
                        document
                            .shape_at(index)
                            .is_none_or(|shape| shape.path.anchors.len() != len)
                    })
            }
            Self::Atomic => succeeded,
            Self::Other(before) => before.as_slice() != document.iter_in_draw_order().as_slice(),
        }
    }
}
