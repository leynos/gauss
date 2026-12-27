//! Headless model action routing shared by interactive and scripted clients.

use super::{
    Action,
    EngineState,
    HistoryError,
    SelItem,
    Selection,
    ToolMode,
    UserError,
    prepare_command,
};

/// Consequences of routing one action, including requests for shell-owned state.
#[derive(Debug)]
#[must_use]
pub enum Dispatch {
    /// No applicable target or no selection change.
    Unchanged,
    /// Selection changed without editing the document. Retain the old selection for undo.
    Selected(Selection),
    /// A command ran. A replaced selection also requires resetting the select tool.
    Edited(Option<Selection>),
    /// Result of replaying document history.
    Replayed(Result<(), HistoryError>),
    /// Activate the pen tool.
    ActivatePen,
    /// Activate the select tool.
    ActivateSelect,
    /// Undo through the independent selection history.
    UndoSelection,
    /// Redo through the independent selection history.
    RedoSelection,
    /// The requested style or transform operation is unavailable.
    Unsupported,
}

impl EngineState {
    /// Route one editor request without requiring a window.
    ///
    /// Shape deletion takes priority over anchors in mixed selections. Clients
    /// retain previous selections for their independent selection history.
    ///
    /// # Errors
    ///
    /// Returns the preparation or application error for an invalid edit.
    /// Document history failures retain their own type in [`Dispatch::Replayed`].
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
    pub fn dispatch(&mut self, action: Action) -> Result<Dispatch, UserError> {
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
            Action::ActivatePenTool => Ok(Dispatch::ActivatePen),
            Action::ActivateSelectTool => Ok(Dispatch::ActivateSelect),
            Action::SelectionUndo => Ok(Dispatch::UndoSelection),
            Action::SelectionRedo => Ok(Dispatch::RedoSelection),
            Action::Undo => Ok(Dispatch::Replayed(self.undo_document())),
            Action::Redo => Ok(Dispatch::Replayed(self.redo_document())),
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
            | Action::SetObjectRotation(_) => Ok(Dispatch::Unsupported),
        }
    }

    /// Avoid recording repeated selection requests as undo steps.
    fn select(&mut self, selection: Selection) -> Dispatch {
        if selection == self.selection {
            Dispatch::Unchanged
        } else {
            Dispatch::Selected(std::mem::replace(&mut self.selection, selection))
        }
    }

    /// Resolve the contextual delete binding before preparing a command.
    fn delete_selection(&mut self) -> Result<Dispatch, UserError> {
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
    fn edit_in_manipulate_mode(&mut self, action: Action) -> Result<Dispatch, UserError> {
        if self.tool_mode == ToolMode::Manipulate {
            self.edit(action)
        } else {
            Ok(Dispatch::Unchanged)
        }
    }

    /// Only advance selection once the document history has accepted the edit.
    fn edit(&mut self, action: Action) -> Result<Dispatch, UserError> {
        let command = prepare_command(action, self)?;
        self.apply_document_command(command)?;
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
        Ok(Dispatch::Edited(
            replacement.map(|next| std::mem::replace(&mut self.selection, next)),
        ))
    }
}

#[cfg(test)]
mod tests;
