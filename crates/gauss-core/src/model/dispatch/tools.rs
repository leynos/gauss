//! Apply pen, select and mode transitions through the same editor state.

use super::{
    Changes,
    Dispatch,
    DispatchError,
    EngineState,
    ToolInputEvent,
    ToolMode,
    UserError,
    observation::Observation,
};
use crate::model::{
    Command,
    PenTool,
    SelectTool,
    Tool,
    ToolCommand,
    ToolModeFsm,
    apply_select_drag_preview,
    restore_select_drag_preview,
};

impl EngineState {
    /// Route an input snapshot to its tool and apply the resulting commands.
    ///
    /// # Errors
    ///
    /// Returns any failed document command with the effects of earlier steps.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{EngineState, ToolInputEvent, ToolMode};
    /// let mut state = EngineState::new();
    /// let _ = state.handle_tool_input_event(ToolInputEvent::ActivateManipulate)?;
    /// assert_eq!(
    ///     state.tool_mode,
    ///     ToolMode::Manipulate,
    ///     "select tool should be active"
    /// );
    /// # Ok::<(), gauss_core::model::DispatchError>(())
    /// ```
    pub fn handle_tool_input_event(
        &mut self,
        event: ToolInputEvent,
    ) -> Result<Dispatch, DispatchError> {
        let transition = match event {
            ToolInputEvent::PenCanvasClicked { .. } => {
                PenTool.transition(self.tool_mode, self.edge_mode, event)
            }
            ToolInputEvent::SelectPointerDown { .. }
            | ToolInputEvent::SelectPointerMove { .. }
            | ToolInputEvent::SelectPointerUp { .. } => {
                SelectTool.transition(self.tool_mode, self.edge_mode, event)
            }
            _ => ToolModeFsm.transition(self.tool_mode, self.edge_mode, event),
        };
        self.apply_tool_commands(transition.commands)
    }

    /// Apply tool output in order. A drag restores its preview before committing.
    ///
    /// # Errors
    ///
    /// Stop at the first command failure and report surviving changes.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{Dispatch, EngineState, ToolCommand};
    /// let mut state = EngineState::new();
    /// assert_eq!(
    ///     state.apply_tool_commands([ToolCommand::SetActivePath(None)]),
    ///     Ok(Dispatch::Unchanged),
    ///     "an empty path stays empty"
    /// );
    /// ```
    pub fn apply_tool_commands(
        &mut self,
        commands: impl IntoIterator<Item = ToolCommand>,
    ) -> Result<Dispatch, DispatchError> {
        let mut changes = Changes::default();
        for command in commands {
            if let Err(source) = self.apply_tool_command(command, &mut changes) {
                return Err(DispatchError::Application { source, changes });
            }
        }
        if changes == Changes::default() {
            Ok(Dispatch::Unchanged)
        } else {
            Ok(Dispatch::Changed(changes))
        }
    }

    /// Track a command's document and history effects separately, including on failure.
    pub(super) fn apply_observed_command(
        &mut self,
        command: Command,
        changes: &mut Changes,
    ) -> Result<(), UserError> {
        let before = Observation::capture(&command, &self.document);
        let result = self.apply_document_command(command);
        changes.document |= before.changed(&self.document, result.is_ok());
        changes.document_history |= result.is_ok();
        result
    }

    /// Apply one ordered output without starting another transition.
    fn apply_tool_command(
        &mut self,
        command: ToolCommand,
        changes: &mut Changes,
    ) -> Result<(), UserError> {
        match command {
            ToolCommand::ApplyDocumentCommand(edit) => {
                self.apply_observed_command(*edit, changes)?;
            }
            ToolCommand::SetToolMode(mode) => self.set_mode(mode, changes),
            ToolCommand::SetEdgeMode(mode) => {
                changes.interaction.tool |= self.edge_mode != mode;
                self.edge_mode = mode;
            }
            ToolCommand::SetActivePath(path) => {
                changes.interaction.tool |= self.active_path != path;
                self.active_path = path;
            }
            ToolCommand::SetSelection(selection) => {
                if selection != self.selection {
                    let before = std::mem::replace(&mut self.selection, selection);
                    changes.previous_selection.get_or_insert(before);
                }
            }
            ToolCommand::RecordSelectionChange { from, to } => {
                changes.interaction.selection_history |= self.record_selection_change(from, to);
            }
            ToolCommand::SetSelectToolState(state) => {
                changes.interaction.tool |= self.select_tool_state != state;
                self.select_tool_state = state;
            }
            ToolCommand::PreviewSelectDrag { cursor_world } => {
                changes.document |= apply_select_drag_preview(
                    &mut self.document,
                    &self.select_tool_state,
                    cursor_world,
                );
            }
            ToolCommand::RestoreSelectDragPreview => {
                changes.document |=
                    restore_select_drag_preview(&mut self.document, &self.select_tool_state);
            }
        }
        Ok(())
    }

    /// Leaving manipulate mode cancels an outstanding preview before discarding its snapshot.
    fn set_mode(&mut self, mode: ToolMode, changes: &mut Changes) {
        changes.interaction.tool |= self.tool_mode != mode;
        self.tool_mode = mode;
        if mode != ToolMode::Manipulate {
            changes.document |=
                restore_select_drag_preview(&mut self.document, &self.select_tool_state);
            changes.interaction.tool |= self.reset_select_tool();
        }
    }
}
