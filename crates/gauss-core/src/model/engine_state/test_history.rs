//! Test-only history access for engine-state assertions.
//!
//! This extension keeps production engine-state APIs focused while allowing
//! headless UI tests to inspect both histories.

use super::{EngineState, SelectionHistory};
use crate::model::history::DocumentHistoryState;

/// Keep both transition stacks opaque while checking order and replay targets.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SelectionHistoryState(SelectionHistory);

impl EngineState {
    /// Capture the pending undo and redo transitions for a parity check.
    pub(crate) fn selection_history_state_for_tests(&self) -> SelectionHistoryState {
        SelectionHistoryState(self.selection_history.clone())
    }

    /// Return a complete document-history snapshot for headless tests.
    #[must_use]
    pub fn document_history_state_for_tests(&self) -> DocumentHistoryState {
        self.document_history.state_for_tests()
    }
}
