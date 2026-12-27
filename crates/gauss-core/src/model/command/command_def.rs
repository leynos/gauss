//! Command definitions and application.

use super::{
    anchor::{
        apply_close_path,
        apply_delete_anchors,
        apply_insert_anchor,
        apply_insert_anchor_on_segment,
    },
    delete_shapes::apply_delete_shapes,
    error::UserError,
    insert_shape::apply_insert_shape,
    inverse::CommandInverse,
    movement::{apply_move_anchor, apply_move_handle, apply_move_shapes},
    reorder::apply_reorder,
    segment::apply_set_segment_kind,
    style::apply_set_style,
    types::{
        AnchorDeletion,
        AnchorMovement,
        DeletedShape,
        HandleMovement,
        ReorderOp,
        SegmentChange,
        ShapeInsertion,
        ShapeMovement,
        ShapeReplacement,
        StyleChange,
    },
};
use crate::model::Document;

/// Concrete, undoable state changes.
///
/// Commands are the unit of undo/redo. Each command captures sufficient
/// data to apply and reverse the operation.
///
/// # Variants
///
/// This enum uses `#[non_exhaustive]` to allow adding new command variants
/// in future versions without breaking downstream code.
///
/// # Examples
///
/// ```rust
/// use gauss_core::model::{Command, DeletedShape};
///
/// // Commands can be matched exhaustively within this crate
/// let cmd = Command::DeleteShapes { targets: vec![] };
/// let name = cmd.name();
/// assert_eq!(name, "Delete");
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Command {
    /// Delete the specified shapes from the document.
    DeleteShapes {
        /// Shapes to delete, with their indices and data for undo.
        targets: Vec<DeletedShape>,
    },

    /// Move shapes by a delta.
    MoveShapes {
        /// Shape movements to apply.
        movements: Vec<ShapeMovement>,
    },

    /// Move an anchor point (including its handles).
    MoveAnchor {
        /// Anchor movement data.
        movement: AnchorMovement,
    },

    /// Move a single handle.
    MoveHandle {
        /// Handle movement data.
        movement: HandleMovement,
    },

    /// Set style on shapes.
    SetStyle {
        /// Style changes to apply.
        changes: Vec<StyleChange>,
    },

    /// Reorder shapes (raise/lower).
    Reorder {
        /// Reorder operations to apply.
        operations: Vec<ReorderOp>,
    },

    /// Toggle segment kind (Line/Cubic).
    SetSegmentKind {
        /// Segment changes to apply.
        changes: Vec<SegmentChange>,
    },

    /// Insert an anchor into a path.
    InsertAnchor {
        /// Shape replacement data.
        replacement: ShapeReplacement,
    },

    /// Insert an anchor on an existing segment.
    InsertAnchorOnSegment {
        /// Shape replacement data.
        replacement: ShapeReplacement,
    },

    /// Delete selected anchors.
    DeleteAnchors {
        /// Anchor deletions to apply.
        deletions: Vec<AnchorDeletion>,
    },

    /// Close an open path.
    ClosePath {
        /// Shape replacement data.
        replacement: ShapeReplacement,
    },

    /// Insert a new shape into the document.
    InsertShape {
        /// Shape insertion data.
        insertion: ShapeInsertion,
    },
}

impl Command {
    /// Return a human-readable name for this command.
    ///
    /// This name is suitable for:
    ///
    /// - Undo/redo menu entries ("Undo Delete")
    /// - Accessibility labels
    /// - Scripting API documentation
    ///
    /// Note: These names will be replaced with localized strings when the
    /// i18n scaffolding (task 0.7) is implemented.
    ///
    /// # Returns
    ///
    /// A static string containing the human-readable command name.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gauss_core::model::Command;
    ///
    /// let cmd = Command::DeleteShapes { targets: vec![] };
    /// assert_eq!(cmd.name(), "Delete");
    /// ```
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::DeleteShapes { .. } => "Delete",
            Self::MoveShapes { .. } => "Move",
            Self::MoveAnchor { .. } => "Move Anchor",
            Self::MoveHandle { .. } => "Move Handle",
            Self::SetStyle { .. } => "Set Style",
            Self::Reorder { .. } => "Reorder",
            Self::SetSegmentKind { .. } => "Toggle Segment",
            Self::InsertAnchor { .. } => "Insert Anchor",
            Self::InsertAnchorOnSegment { .. } => "Insert Anchor on Segment",
            Self::DeleteAnchors { .. } => "Delete Anchors",
            Self::ClosePath { .. } => "Close Path",
            Self::InsertShape { .. } => "Insert Shape",
        }
    }

    /// Apply the command to the document, returning the inverse for undo.
    ///
    /// # Parameters
    ///
    /// - `doc`: The document to mutate.
    ///
    /// # Returns
    ///
    /// A [`CommandInverse`] that can be applied to restore the previous state.
    ///
    /// # Errors
    ///
    /// Returns [`UserError`] if the command cannot be executed (e.g.,
    /// referenced shapes do not exist). Apply prepared commands before any
    /// intervening edits. Shape replacements reject a changed snapshot at
    /// the saved index. A failed replacement or forward reorder leaves the
    /// document unchanged. Other variants have no general rollback guarantee.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gauss_core::model::{Command, CommandInverse, DeletedShape, Document};
    ///
    /// let mut doc = Document::default();
    /// let cmd = Command::DeleteShapes { targets: vec![] };
    /// let inverse = cmd.apply(&mut doc).expect("apply succeeded");
    /// ```
    pub fn apply(&self, doc: &mut Document) -> Result<CommandInverse, UserError> {
        let command_name = self.name();
        match self {
            Self::DeleteShapes { targets } => apply_delete_shapes(doc, targets, command_name),
            Self::MoveShapes { movements } => apply_move_shapes(doc, movements, command_name),
            Self::MoveAnchor { movement } => apply_move_anchor(doc, movement, command_name),
            Self::MoveHandle { movement } => apply_move_handle(doc, movement, command_name),
            Self::SetStyle { changes } => apply_set_style(doc, changes, command_name),
            Self::Reorder { operations } => apply_reorder(doc, operations, command_name),
            Self::SetSegmentKind { changes } => apply_set_segment_kind(doc, changes, command_name),
            Self::InsertAnchor { replacement } => {
                apply_insert_anchor(doc, replacement, command_name)
            }
            Self::InsertAnchorOnSegment { replacement } => {
                apply_insert_anchor_on_segment(doc, replacement, command_name)
            }
            Self::DeleteAnchors { deletions } => apply_delete_anchors(doc, deletions, command_name),
            Self::ClosePath { replacement } => apply_close_path(doc, replacement, command_name),
            Self::InsertShape { insertion } => apply_insert_shape(doc, insertion, command_name),
        }
    }
}
