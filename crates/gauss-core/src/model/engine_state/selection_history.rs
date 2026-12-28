//! Independent selection replay and document replacement.

use std::collections::VecDeque;

use super::EngineState;
use crate::model::{Changes, Dispatch, Document, ResourceStore, SelectToolState, Selection};

/// Match the shell's former default undo depth on each new recording.
const UNDO_DEPTH: usize = 1_000;

/// The before and after selections are independent of document replay.
#[cfg_attr(feature = "test-support", derive(Clone, Debug, PartialEq, Eq))]
struct Transition {
    /// Snapshot restored by undo.
    from: Selection,
    /// Snapshot restored by redo.
    to: Selection,
}

/// Retain redo across new selections as in the original shell history.
#[cfg_attr(feature = "test-support", derive(Clone, Debug, PartialEq, Eq))]
#[derive(Default)]
pub(super) struct SelectionHistory {
    /// The oldest recorded transition is at the front.
    undo: VecDeque<Transition>,
    /// The last undone transition is the next one to replay.
    redo: Vec<Transition>,
}

impl EngineState {
    /// Whether a selection transition can be undone independently of drawing edits.
    #[must_use]
    pub fn can_undo_selection(&self) -> bool { !self.selection_history.undo.is_empty() }

    /// Whether a previously undone selection is available for redo.
    #[must_use]
    pub const fn can_redo_selection(&self) -> bool { !self.selection_history.redo.is_empty() }

    /// Record a selection transition without applying it. Pointer tools emit
    /// separate history and selection commands in that order.
    pub(in crate::model) fn record_selection_change(
        &mut self,
        from: Selection,
        to: Selection,
    ) -> bool {
        if from == to {
            return false;
        }
        let undo = &mut self.selection_history.undo;
        if undo.len() >= UNDO_DEPTH {
            let _ = undo.pop_front();
        }
        undo.push_back(Transition { from, to });
        true
    }

    /// Move the most recent selection to the redo stack.
    pub(in crate::model) fn undo_selection(&mut self) -> Dispatch {
        let Some(entry) = self.selection_history.undo.pop_back() else {
            return Dispatch::Unchanged;
        };
        let selection = entry.from.clone();
        self.selection_history.redo.push(entry);
        self.restore_selection(selection)
    }

    /// Reapply the most recently undone selection.
    pub(in crate::model) fn redo_selection(&mut self) -> Dispatch {
        let Some(entry) = self.selection_history.redo.pop() else {
            return Dispatch::Unchanged;
        };
        let selection = entry.to.clone();
        self.selection_history.undo.push_back(entry);
        self.restore_selection(selection)
    }

    /// Replay does not itself produce another selection history entry.
    fn restore_selection(&mut self, selection: Selection) -> Dispatch {
        let mut changes = Changes::default();
        changes.interaction.selection_history = true;
        changes.interaction.tool = self.reset_select_tool();
        if self.selection != selection {
            changes.previous_selection = Some(std::mem::replace(&mut self.selection, selection));
        }
        Dispatch::Changed(changes)
    }

    /// End the interaction when the selected targets change.
    pub(in crate::model) fn reset_select_tool(&mut self) -> bool {
        let changed = self.select_tool_state != SelectToolState::Idle;
        self.select_tool_state = SelectToolState::Idle;
        changed
    }

    /// Install a decoded drawing after a successful open, retaining editor preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{Document, EngineState, ResourceStore};
    /// let mut state = EngineState::new();
    /// state.open_document(Document::new(), ResourceStore::new(), None);
    /// assert!(
    ///     !state.can_undo_selection(),
    ///     "new documents start with no selection history"
    /// );
    /// ```
    pub fn open_document(
        &mut self,
        document: Document,
        resources: ResourceStore,
        metadata: Option<String>,
    ) {
        self.document = document;
        self.resources = resources;
        self.gauss_metadata_block = metadata;
        self.clear_document_history();
        self.selection_history = SelectionHistory::default();
        self.selection = Selection::empty();
        self.reset_select_tool();
        self.active_path = None;
    }
}
