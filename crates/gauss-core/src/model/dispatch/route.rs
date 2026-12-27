//! Resolve editor requests before either inspecting or executing them.

use super::{
    Action,
    DispatchError,
    EngineState,
    SelItem,
    Selection,
    ToolInputEvent,
    ToolMode,
    prepare_command,
};
use crate::model::history::ReplayDirection;

/// A resolved request never outlives the query or dispatch that produced it.
pub(super) enum Route {
    /// No applicable selection, mode or target.
    Unchanged,
    /// Selection transition with its intended destination.
    Select(Selection),
    /// Change the current tool or end the active drawing.
    Tool(ToolInputEvent),
    /// Undo one selection change.
    SelectionUndo,
    /// Redo one selection change.
    SelectionRedo,
    /// Request document history replay.
    Replay(ReplayDirection),
    /// Document action requiring command preparation.
    Edit(Action),
}

impl EngineState {
    /// Resolve the same request as dispatch, without applying commands or
    /// advancing a history cursor. Preparation may reject a stale selection.
    pub(in crate::model) fn action_available(&self, action: Action) -> bool {
        match self.route(action) {
            Err(_) | Ok(Route::Unchanged) => false,
            Ok(Route::Select(_) | Route::Tool(_)) => true,
            Ok(Route::SelectionUndo) => self.can_undo_selection(),
            Ok(Route::SelectionRedo) => self.can_redo_selection(),
            Ok(Route::Replay(direction)) => self.can_replay(direction),
            Ok(Route::Edit(edit)) => prepare_command(edit, self).is_ok(),
        }
    }

    /// Keep tool, selection and contextual delete policy in one exhaustive match.
    pub(super) fn route(&self, action: Action) -> Result<Route, DispatchError> {
        let route = match action {
            Action::SelectAll => {
                let items = self
                    .document
                    .iter_ids_in_draw_order()
                    .map(SelItem::Shape)
                    .collect();
                self.selection_route(Selection { items })
            }
            Action::DeselectAll => self.selection_route(Selection::empty()),
            Action::ActivatePenTool if self.tool_mode == ToolMode::Draw => Route::Unchanged,
            Action::ActivatePenTool => {
                Route::Tool(ToolInputEvent::ActivateDraw { edge_mode: None })
            }
            Action::ActivateSelectTool
                if self.tool_mode == ToolMode::Manipulate && self.active_path.is_none() =>
            {
                Route::Unchanged
            }
            Action::ActivateSelectTool => Route::Tool(ToolInputEvent::ActivateManipulate),
            Action::SelectionUndo => Route::SelectionUndo,
            Action::SelectionRedo => Route::SelectionRedo,
            Action::Undo => Route::Replay(ReplayDirection::Undo),
            Action::Redo => Route::Replay(ReplayDirection::Redo),
            Action::DeleteSelection => self.delete_route(),
            Action::ToggleSegmentKind => Route::Edit(action),
            Action::InsertAnchorOnSegment
            | Action::DeleteSelectedAnchors
            | Action::RaiseSelection
            | Action::LowerSelection => self.manipulation_route(action),
            Action::SetStrokeColour(_)
            | Action::SetStrokeWidth(_)
            | Action::SetStrokeOpacity(_)
            | Action::SetFillColour(_)
            | Action::SetFillOpacity(_)
            | Action::ToggleNoFill
            | Action::SetObjectPosition(_)
            | Action::SetObjectSize(_)
            | Action::SetObjectRotation(_) => return Err(DispatchError::Unsupported(action)),
        };
        Ok(route)
    }

    /// Repeating a selection must leave selection history untouched.
    fn selection_route(&self, next: Selection) -> Route {
        if next == self.selection {
            Route::Unchanged
        } else {
            Route::Select(next)
        }
    }

    /// Whole shapes take priority over anchor targets, including in draw mode.
    fn delete_route(&self) -> Route {
        if self.selection.selected_shapes().next().is_some() {
            Route::Edit(Action::DeleteSelection)
        } else if self
            .selection
            .items
            .iter()
            .any(|item| matches!(item, SelItem::Anchor { .. }))
        {
            self.manipulation_route(Action::DeleteSelectedAnchors)
        } else {
            Route::Unchanged
        }
    }

    /// Preserve the active path when a manipulation shortcut arrives in draw mode.
    fn manipulation_route(&self, action: Action) -> Route {
        if self.tool_mode == ToolMode::Manipulate {
            Route::Edit(action)
        } else {
            Route::Unchanged
        }
    }
}
