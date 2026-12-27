//! Translate editor results into shell notifications, hover state and errors.

use super::{Phase0Shell, draw::DrawEdgeMode};
use crate::model::{
    Changes,
    Dispatch,
    DispatchError,
    SelectPointerHit,
    ToolCommand,
    ToolInputEvent,
    ToolMode,
};

impl Phase0Shell {
    /// Forward the edge mode selected in the tool rail.
    pub(super) fn activate_draw_tool(&mut self, edge_mode: Option<DrawEdgeMode>) -> bool {
        self.handle_tool_input_event(ToolInputEvent::ActivateDraw { edge_mode })
    }

    /// Submit an input snapshot to the editor and refresh the view if needed.
    pub(super) fn handle_tool_input_event(&mut self, event: ToolInputEvent) -> bool {
        let result = self.state.handle_tool_input_event(event);
        self.present_dispatch(result)
    }

    /// Submit explicit tool output such as clearing a stale active path.
    pub(super) fn apply_tool_commands(
        &mut self,
        commands: impl IntoIterator<Item = ToolCommand>,
    ) -> bool {
        let result = self.state.apply_tool_commands(commands);
        self.present_dispatch(result)
    }

    /// Return whether the shell should redraw after presenting the editor result.
    pub(super) fn present_dispatch(&mut self, result: Result<Dispatch, DispatchError>) -> bool {
        match result {
            Ok(Dispatch::Unchanged) => false,
            Ok(Dispatch::Changed(changes)) => {
                self.refresh_interaction(&changes);
                if changes.document_history {
                    self.handle_history_result(Ok(()));
                }
                true
            }
            Err(DispatchError::History { source, changes }) => {
                self.refresh_interaction(&changes);
                self.handle_history_result(Err(source));
                true
            }
            Err(error @ DispatchError::Unsupported(_)) => {
                self.report_error(error.to_string());
                true
            }
            Err(DispatchError::Application { source, changes }) => {
                self.refresh_interaction(&changes);
                log::error!("{source}");
                self.last_history_error = Some(source.to_string());
                self.last_history_error_typed = None;
                changes != Changes::default()
            }
            Err(DispatchError::Preparation(source)) => {
                log::error!("model action rejected: {source}");
                false
            }
        }
    }

    /// The hover cache belongs to the view, including during drag previews.
    fn refresh_interaction(&mut self, changes: &Changes) {
        if changes.interaction.tool && self.state.tool_mode != ToolMode::Manipulate {
            self.clear_hover();
        } else if changes.document {
            self.invalidate_hover_cache();
        }
    }

    /// Remove hover state when opening a drawing or leaving manipulate mode.
    pub(super) const fn clear_hover(&mut self) {
        self.hover_hit = SelectPointerHit::None;
        self.invalidate_hover_cache();
    }

    /// Advance the generation used by hit-test caching.
    const fn invalidate_hover_cache(&mut self) {
        self.document_generation = self.document_generation.wrapping_add(1);
        self.hover_cache = None;
    }
}
