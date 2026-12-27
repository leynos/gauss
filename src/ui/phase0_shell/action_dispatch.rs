//! Shared action dispatch and binding helpers for the Phase 0 shell.
//!
//! This module keeps command routing separate from rendering so the view module
//! stays focused on layout and paint concerns.

use accesskit::ActionRequest;
use gpui::{InteractiveElement, Window};

use super::{
    A11yActionRequestError,
    A11yRequestedAction,
    A11yWindowAction,
    CloseWindow,
    MinimizeWindow,
    Phase0Shell,
    ShowWindowMenu,
    StartWindowMove,
    StartWindowResize,
    ToggleFullscreen,
    ToggleMaximize,
    window_controls,
};
use crate::{
    model::{Action as GaussAction, Dispatch, DispatchError, SelectToolState, ShellRequest},
    ui::action_bridge::{
        GpuiActivatePenTool,
        GpuiActivateSelectTool,
        GpuiDeleteSelectedAnchors,
        GpuiDeleteSelection,
        GpuiDeselectAll,
        GpuiInsertAnchorOnSegment,
        GpuiLowerSelection,
        GpuiRaiseSelection,
        GpuiRedo,
        GpuiSelectAll,
        GpuiSelectionRedo,
        GpuiSelectionUndo,
        GpuiToggleSegmentKind,
        GpuiUndo,
    },
};

/// Chain GPUI action handlers that forward each action to a model action.
///
/// The element is rebound for every pair, so handlers compose in list order.
macro_rules! bind_gpui_model_actions {
    ($el:expr, $cx:expr, [ $( ($gpui_action:ty, $gauss_action:expr) ),* $(,)? ]) => {{
        let el = $el;
        $(
        let el = el.on_action(
            $cx.listener(|shell: &mut Self, _: &$gpui_action, _, action_cx| {
                shell.execute_model_action($gauss_action, action_cx);
            }),
        );
        )*
        el
    }};
}

impl Phase0Shell {
    /// Both GPUI bindings and AccessKit requests enter the same headless dispatcher.
    pub(super) fn execute_model_action(
        &mut self,
        action: GaussAction,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.apply_model_action(action) {
            cx.notify();
        }
    }

    /// Return whether the adapter should refresh after consuming the core result.
    pub(super) fn apply_model_action(&mut self, action: GaussAction) -> bool {
        match self.state.dispatch(action) {
            Ok(Dispatch::Unchanged) => return false,
            Ok(Dispatch::Pending(request)) => return self.complete_request(request),
            Ok(Dispatch::Changed(changes)) => {
                if changes.document_history {
                    self.handle_history_result(Ok(()));
                }
                if changes.document_history && changes.previous_selection.is_some() {
                    self.select_tool_state = SelectToolState::Idle;
                }
                if let Some(previous) = changes.previous_selection {
                    self.record_selection_change(previous, self.state.selection.clone());
                }
            }
            Err(DispatchError::History { source, .. }) => self.handle_history_result(Err(source)),
            Err(error @ DispatchError::Unsupported(_)) => self.report_error(error.to_string()),
            Err(DispatchError::Application { source, changes }) => {
                log::error!("model action {action:?} failed: {source}");
                return changes.document;
            }
            Err(DispatchError::Preparation(source)) => {
                log::error!("model action {action:?} rejected: {source}");
                return false;
            }
        }
        true
    }

    /// The shell owns tool transitions and selection replay until their migration.
    fn complete_request(&mut self, request: ShellRequest) -> bool {
        match request {
            ShellRequest::ActivatePen => {
                return self.tool_changed(|shell| shell.activate_draw_tool(None));
            }
            ShellRequest::ActivateSelect => return self.tool_changed(Self::activate_select_tool),
            ShellRequest::UndoSelection => self.undo_selection(),
            ShellRequest::RedoSelection => self.redo_selection(),
        }
        true
    }

    /// A failed tool switch can change the displayed history error alone.
    fn tool_changed(&mut self, activate: impl FnOnce(&mut Self) -> bool) -> bool {
        let error_before = self.last_history_error.clone();
        activate(self) || self.last_history_error != error_before
    }

    /// Apply a window-control action to the platform window.
    ///
    /// Closing marks the shell as a quit request and quits the application.
    pub(super) fn execute_window_action(
        &mut self,
        action: A11yWindowAction,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        match action {
            A11yWindowAction::ShowWindowMenu => window_controls::show_window_menu(window),
            A11yWindowAction::Minimize => {
                window_controls::minimize(window);
                cx.notify();
            }
            A11yWindowAction::ToggleMaximize => {
                window_controls::toggle_maximize(window);
                cx.notify();
            }
            A11yWindowAction::ToggleFullscreen => {
                window_controls::toggle_fullscreen(window);
                cx.notify();
            }
            A11yWindowAction::CloseWindow => {
                self.did_request_quit = true;
                cx.quit();
            }
        }
    }

    // FIXME: remove once the production GPUI event hook is wired — see roadmap §1.9.5
    // Prepared for production AccessKit integration; currently exercised only
    // via test_helpers::handle_accesskit_action_request_for_tests.
    /// Route an AccessKit action request and return the action that was taken.
    ///
    /// Model actions are executed against shell state; window actions are
    /// applied to the supplied window. Errors from routing propagate unchanged.
    #[cfg_attr(
        not(any(test, feature = "test-support", coverage, coverage_nightly)),
        expect(
            dead_code,
            reason = "compiled unconditionally for production readiness; no GPUI event hook yet"
        )
    )]
    pub(super) fn handle_accesskit_action_request(
        &mut self,
        request: &ActionRequest,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Result<A11yRequestedAction, A11yActionRequestError> {
        let routed = self.a11y_service.route_action_request(request)?;
        match routed {
            A11yRequestedAction::Model(action) => self.execute_model_action(action, cx),
            A11yRequestedAction::Window(action) => self.execute_window_action(action, window, cx),
        }
        Ok(routed)
    }

    /// Bind window control action handlers to the root element.
    pub(super) fn bind_window_actions(el: gpui::Div, cx: &mut gpui::Context<Self>) -> gpui::Div {
        el.on_action(
            cx.listener(|shell: &mut Self, _: &MinimizeWindow, w, view_cx| {
                shell.execute_window_action(A11yWindowAction::Minimize, w, view_cx);
            }),
        )
        .on_action(
            cx.listener(|shell: &mut Self, _: &ToggleMaximize, w, view_cx| {
                shell.execute_window_action(A11yWindowAction::ToggleMaximize, w, view_cx);
            }),
        )
        .on_action(
            cx.listener(|shell: &mut Self, _: &ToggleFullscreen, w, view_cx| {
                shell.execute_window_action(A11yWindowAction::ToggleFullscreen, w, view_cx);
            }),
        )
        .on_action(
            cx.listener(|shell: &mut Self, _: &CloseWindow, w, action_cx| {
                shell.execute_window_action(A11yWindowAction::CloseWindow, w, action_cx);
            }),
        )
        .on_action(cx.listener(|_: &mut Self, _: &StartWindowMove, w, _cx| {
            window_controls::start_move(w);
        }))
        .on_action(cx.listener(|_: &mut Self, _: &StartWindowResize, w, _cx| {
            window_controls::start_resize(w, gpui::ResizeEdge::BottomRight);
        }))
        .on_action(
            cx.listener(|shell: &mut Self, _: &ShowWindowMenu, w, action_cx| {
                shell.execute_window_action(A11yWindowAction::ShowWindowMenu, w, action_cx);
            }),
        )
    }

    /// Bind every editor model action to the root element.
    pub(super) fn bind_model_actions(el: gpui::Div, cx: &mut gpui::Context<Self>) -> gpui::Div {
        bind_gpui_model_actions!(
            el,
            cx,
            [
                (GpuiSelectAll, GaussAction::SelectAll),
                (GpuiDeselectAll, GaussAction::DeselectAll),
                (GpuiDeleteSelection, GaussAction::DeleteSelection),
                (
                    GpuiInsertAnchorOnSegment,
                    GaussAction::InsertAnchorOnSegment
                ),
                (
                    GpuiDeleteSelectedAnchors,
                    GaussAction::DeleteSelectedAnchors
                ),
                (GpuiRaiseSelection, GaussAction::RaiseSelection),
                (GpuiLowerSelection, GaussAction::LowerSelection),
                (GpuiToggleSegmentKind, GaussAction::ToggleSegmentKind),
                (GpuiActivatePenTool, GaussAction::ActivatePenTool),
                (GpuiActivateSelectTool, GaussAction::ActivateSelectTool),
                (GpuiUndo, GaussAction::Undo),
                (GpuiRedo, GaussAction::Redo),
                (GpuiSelectionUndo, GaussAction::SelectionUndo),
                (GpuiSelectionRedo, GaussAction::SelectionRedo),
            ]
        )
    }
}
