//! Headless model action routing shared by interactive and scripted clients.

use super::{
    Action,
    EngineState,
    SelItem,
    Selection,
    ToolInputEvent,
    ToolMode,
    UserError,
    history::ReplayDirection,
    prepare_command,
};

mod observation;
mod outcome;
mod tools;

pub use outcome::{Changes, Dispatch, DispatchError, InteractionChanges};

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
        match action {
            Action::SelectAll => {
                let items = self
                    .document
                    .iter_in_draw_order()
                    .map(|shape| SelItem::Shape(shape.id))
                    .collect();
                Ok(self.select(Selection { items }))
            }
            Action::DeselectAll => Ok(self.select(Selection::empty())),
            Action::ActivatePenTool => {
                self.handle_tool_input_event(ToolInputEvent::ActivateDraw { edge_mode: None })
            }
            Action::ActivateSelectTool => {
                self.handle_tool_input_event(ToolInputEvent::ActivateManipulate)
            }
            Action::SelectionUndo => Ok(self.undo_selection()),
            Action::SelectionRedo => Ok(self.redo_selection()),
            Action::Undo => self.dispatch_replay(ReplayDirection::Undo),
            Action::Redo => self.dispatch_replay(ReplayDirection::Redo),
            Action::DeleteSelection => self.delete_selection(),
            Action::ToggleSegmentKind => self.edit(action),
            Action::InsertAnchorOnSegment
            | Action::DeleteSelectedAnchors
            | Action::RaiseSelection
            | Action::LowerSelection => self.edit_in_manipulate_mode(action),
            Action::SetStrokeColour(_)
            | Action::SetStrokeWidth(_)
            | Action::SetStrokeOpacity(_)
            | Action::SetFillColour(_)
            | Action::SetFillOpacity(_)
            | Action::ToggleNoFill
            | Action::SetObjectPosition(_)
            | Action::SetObjectSize(_)
            | Action::SetObjectRotation(_) => Err(DispatchError::Unsupported(action)),
        }
    }

    /// Avoid recording repeated selection requests as undo steps.
    fn select(&mut self, selection: Selection) -> Dispatch {
        if selection == self.selection {
            Dispatch::Unchanged
        } else {
            let mut changes = Changes::default();
            self.replace_and_record(selection, &mut changes);
            Dispatch::Changed(changes)
        }
    }

    /// Keep a snapshot for selection replay independently of the reported change.
    fn replace_and_record(&mut self, next: Selection, changes: &mut Changes) {
        let previous = std::mem::replace(&mut self.selection, next);
        changes.interaction.selection_history =
            self.record_selection_change(previous.clone(), self.selection.clone());
        changes.previous_selection = Some(previous);
    }

    /// Resolve the contextual delete binding before preparing a command.
    fn delete_selection(&mut self) -> Result<Dispatch, DispatchError> {
        if self.selection.selected_shapes().next().is_some() {
            self.edit(Action::DeleteSelection)
        } else if self
            .selection
            .items
            .iter()
            .any(|item| matches!(item, SelItem::Anchor { .. }))
        {
            self.edit_in_manipulate_mode(Action::DeleteSelectedAnchors)
        } else {
            Ok(Dispatch::Unchanged)
        }
    }

    /// Preserve the active path when a manipulation shortcut arrives in draw mode.
    fn edit_in_manipulate_mode(&mut self, action: Action) -> Result<Dispatch, DispatchError> {
        if self.tool_mode == ToolMode::Manipulate {
            self.edit(action)
        } else {
            Ok(Dispatch::Unchanged)
        }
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
