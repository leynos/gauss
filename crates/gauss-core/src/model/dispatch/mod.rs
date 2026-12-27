//! Headless model action routing shared by interactive and scripted clients.

use super::{
    Action,
    EngineState,
    SelItem,
    Selection,
    ToolInputEvent,
    ToolMode,
    UserError,
    prepare_command,
};

mod observation;
mod outcome;
mod route;
mod tools;

pub use outcome::{Changes, Dispatch, DispatchError, InteractionChanges};
use route::Route;

impl EngineState {
    /// Route one editor request without requiring a window.
    ///
    /// Shape deletion takes priority over anchors in mixed selections. The core
    /// records selection changes independently of document edits.
    ///
    /// # Errors
    ///
    /// Returns a typed failure for unsupported actions, invalid edits or history
    /// failures. Application and replay errors include any surviving changes.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{Action, Dispatch, EngineState};
    /// let mut state = EngineState::new();
    /// assert!(
    ///     matches!(
    ///         state.dispatch(Action::DeleteSelection),
    ///         Ok(Dispatch::Unchanged)
    ///     ),
    ///     "deleting an empty selection should have no effect"
    /// );
    /// ```
    pub fn dispatch(&mut self, action: Action) -> Result<Dispatch, DispatchError> {
        match self.route(action)? {
            Route::Unchanged => Ok(Dispatch::Unchanged),
            Route::Select(next) => {
                let mut changes = Changes::default();
                self.replace_and_record(next, &mut changes);
                Ok(Dispatch::Changed(changes))
            }
            Route::Tool(event) => self.handle_tool_input_event(event),
            Route::SelectionUndo => Ok(self.undo_selection()),
            Route::SelectionRedo => Ok(self.redo_selection()),
            Route::Replay(direction) => self.dispatch_replay(direction),
            Route::Edit(edit) => self.edit(edit),
        }
    }

    /// Keep a snapshot for selection replay independently of the reported change.
    fn replace_and_record(&mut self, next: Selection, changes: &mut Changes) {
        let previous = std::mem::replace(&mut self.selection, next);
        changes.interaction.selection_history =
            self.record_selection_change(previous.clone(), self.selection.clone());
        changes.previous_selection = Some(previous);
    }

    /// Only advance selection once the document history has accepted the edit.
    fn edit(&mut self, action: Action) -> Result<Dispatch, DispatchError> {
        let command = match prepare_command(action, self) {
            Ok(command) => command,
            Err(UserError::EmptySelection) => return Ok(Dispatch::Unchanged),
            Err(error) => return Err(DispatchError::Preparation(error)),
        };
        let mut changes = Changes::default();
        if let Err(source) = self.apply_observed_command(command, &mut changes) {
            return Err(DispatchError::Application { source, changes });
        }
        let replacement = match action {
            Action::DeleteSelection | Action::DeleteSelectedAnchors => Some(Selection::empty()),
            Action::InsertAnchorOnSegment => {
                self.selection
                    .first_segment()
                    .map(|(shape, seg)| Selection {
                        items: vec![SelItem::Anchor {
                            shape,
                            anchor: seg + 1,
                        }],
                    })
            }
            _ => None,
        };
        if let Some(next) = replacement {
            self.replace_and_record(next, &mut changes);
            changes.interaction.tool = self.reset_select_tool();
        }
        Ok(Dispatch::Changed(changes))
    }
}

#[cfg(test)]
mod tests;
