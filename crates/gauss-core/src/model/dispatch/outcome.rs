//! Observable model changes, independent of adapter work and presentation.

use super::{Action, Selection, UserError};
use crate::model::HistoryError;

/// Completed dispatch or a request for state still owned by the shell.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Dispatch {
    /// No applicable target or no effective change.
    Unchanged,
    /// The editor changed at least one part of its state.
    Changed(Changes),
    /// The core has made no change. The adapter must complete this request.
    Pending(ShellRequest),
}

/// A tool or independent history operation awaiting execution by the shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellRequest {
    /// Activate the pen tool.
    ActivatePen,
    /// Activate the select tool.
    ActivateSelect,
    /// Undo through the independent selection history.
    UndoSelection,
    /// Redo through the independent selection history.
    RedoSelection,
}

/// Net effects at the core boundary. No current model action moves the viewport.
/// The shell still owns tool transitions and selection history.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Ordered shapes differ, including geometry, style or identity.
    pub document: bool,
    /// A command was recorded, including in an open group, or the cursor moved.
    pub document_history: bool,
    /// Previous selection when the selection changed, for independent undo.
    pub previous_selection: Option<Selection>,
}

/// Failures retain their stage and any effects that survived the failure.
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
