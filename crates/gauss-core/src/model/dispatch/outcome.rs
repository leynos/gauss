//! Observable model changes, independent of adapter work and presentation.

use super::{Action, Selection, UserError};
use crate::model::HistoryError;

/// Observable result of one editor request.
#[cfg_attr(feature = "test-support", derive(Clone))]
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Dispatch {
    /// No applicable target or no effective change.
    Unchanged,
    /// The editor changed at least one part of its state.
    Changed(Changes),
}

/// Editor interactions independent of document history.
#[cfg_attr(feature = "test-support", derive(Clone))]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct InteractionChanges {
    /// Tool mode, edge mode, active path or select gesture changed.
    pub tool: bool,
    /// Selection undo or redo state changed.
    pub selection_history: bool,
}

/// Observable effects of an editor request.
#[cfg_attr(feature = "test-support", derive(Clone))]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Ordered shapes differ, including geometry, style or identity.
    pub document: bool,
    /// A command was recorded, including in an open group, or the cursor moved.
    pub document_history: bool,
    /// Changes to gesture state and selection history.
    pub interaction: InteractionChanges,
    /// Selection before the first change in this request.
    pub previous_selection: Option<Selection>,
}

/// Failures retain their stage and any effects that survived the failure.
#[cfg_attr(feature = "test-support", derive(Clone))]
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DispatchError {
    /// The requested operation has no implementation.
    #[error("unsupported action: {0:?}")]
    Unsupported(Action),
    /// Command preparation rejected the request before mutation.
    #[error("cannot prepare action: {0}")]
    Preparation(#[source] UserError),
    /// The command failed before history recording or selection updates.
    #[error("cannot apply action: {source}")]
    Application {
        /// Command failure.
        source: UserError,
        /// Some commands may have applied a prefix of their operations.
        changes: Changes,
    },
    /// A replay failed or an open group prevented it from starting.
    #[error("history replay failed: {source}")]
    History {
        /// Direction and cause of the replay failure.
        source: HistoryError,
        /// Net effects of the whole replay, including successful group members.
        changes: Changes,
    },
}
