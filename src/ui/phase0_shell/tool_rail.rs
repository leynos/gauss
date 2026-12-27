//! Tool rail UI for the Phase 1 chrome layout.

use gpui::{div, prelude::*};

use super::{
    Phase0Shell,
    chrome_palette::{chrome_border, chrome_panel},
    draw::{DrawEdgeMode, ToolMode},
    icon_button::{IconButtonState, icon_button},
};
use crate::{i18n::MessageId, ui::UiIcon};

/// Build the vertical tool rail for the chrome shell.
///
/// Uses the current shell state to set button states and wires click handlers
/// with the provided context.
pub(super) fn tool_rail(
    shell_state: &Phase0Shell,
    cx: &mut Context<Phase0Shell>,
) -> impl gpui::IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .px_2()
        .py_3()
        .bg(chrome_panel())
        .border_r_1()
        .border_color(chrome_border())
        .child(tool_rail_buttons(shell_state, cx))
}

/// Build the select, draw, and placeholder buttons shown in the rail.
fn tool_rail_buttons(
    shell_state: &Phase0Shell,
    cx: &mut Context<Phase0Shell>,
) -> impl gpui::IntoElement {
    let mut rail = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(tool_select_button(shell_state, cx));

    for spec in DRAW_BUTTON_SPECS {
        rail = rail.child(tool_draw_button(shell_state, cx, spec));
    }

    rail.child(tool_placeholder_button(
        shell_state,
        "tool-draw-square",
        UiIcon::DrawSquare,
        MessageId::tool_tooltip_draw_rectangle,
    ))
    .child(tool_placeholder_button(
        shell_state,
        "tool-draw-circle",
        UiIcon::DrawCircle,
        MessageId::tool_tooltip_draw_circle,
    ))
}

/// Description of a tool-mode button used by the shared builder.
struct ToolModeButtonSpec<F, S> {
    /// Element ID used for debugging and tests.
    id: &'static str,
    /// Icon drawn inside the button.
    icon: UiIcon,
    /// Localized tooltip text.
    tooltip: String,
    /// Computes the button state from current shell state.
    state_fn: S,
    /// Applies the tool change when the button is clicked.
    on_click: F,
}

/// Static description of a draw-mode button and its edge mode.
struct ToolDrawButtonSpec {
    /// Element ID used for debugging and tests.
    id: &'static str,
    /// Icon drawn inside the button.
    icon: UiIcon,
    /// Message ID used to build the localized tooltip.
    message_id: fn() -> MessageId,
    /// Edge mode activated by the button.
    edge_mode: DrawEdgeMode,
}

/// Draw buttons rendered by the tool rail, one per edge mode.
const DRAW_BUTTON_SPECS: &[ToolDrawButtonSpec] = &[
    ToolDrawButtonSpec {
        id: "tool-draw-line",
        icon: UiIcon::DrawPath,
        message_id: MessageId::tool_tooltip_draw_path,
        edge_mode: DrawEdgeMode::Line,
    },
    ToolDrawButtonSpec {
        id: "tool-draw-curve",
        icon: UiIcon::DrawCurve,
        message_id: MessageId::tool_tooltip_draw_curve,
        edge_mode: DrawEdgeMode::BezierAuto,
    },
];

/// Shared builder for tool-mode buttons to keep wiring consistent.
fn tool_mode_button<F, S>(
    shell_state: &Phase0Shell,
    cx: &mut Context<Phase0Shell>,
    spec: ToolModeButtonSpec<F, S>,
) -> impl gpui::IntoElement
where
    F: Fn(&mut Phase0Shell) + 'static,
    S: Fn(&Phase0Shell) -> IconButtonState,
{
    let ToolModeButtonSpec {
        id,
        icon,
        tooltip,
        state_fn,
        on_click,
    } = spec;
    let state = state_fn(shell_state);
    icon_button(id, icon, state, Some(tooltip)).on_click(cx.listener(
        move |shell: &mut Phase0Shell, _event, _window, view_cx| {
            on_click(shell);
            view_cx.notify();
        },
    ))
}

/// Build a draw button that activates the spec's edge mode.
fn tool_draw_button(
    shell_state: &Phase0Shell,
    cx: &mut Context<Phase0Shell>,
    spec: &ToolDrawButtonSpec,
) -> impl gpui::IntoElement {
    let tooltip = shell_state.localize(&(spec.message_id)());
    let edge_mode = spec.edge_mode;
    tool_mode_button(
        shell_state,
        cx,
        ToolModeButtonSpec {
            id: spec.id,
            icon: spec.icon,
            tooltip,
            state_fn: move |shell: &Phase0Shell| {
                draw_button_state(shell.state.tool_mode, shell.state.edge_mode, edge_mode)
            },
            on_click: move |shell: &mut Phase0Shell| {
                let _ = shell.activate_draw_tool(Some(edge_mode));
            },
        },
    )
}

/// Build the select-tool button.
fn tool_select_button(
    shell_state: &Phase0Shell,
    cx: &mut Context<Phase0Shell>,
) -> impl gpui::IntoElement {
    let tooltip = shell_state.localize(&MessageId::tool_tooltip_select());
    tool_mode_button(
        shell_state,
        cx,
        ToolModeButtonSpec {
            id: "tool-select",
            icon: UiIcon::Select,
            tooltip,
            state_fn: |shell: &Phase0Shell| select_button_state(shell.state.tool_mode),
            on_click: |shell: &mut Phase0Shell| {
                shell.apply_model_action(crate::model::Action::ActivateSelectTool);
            },
        },
    )
}

/// Build a disabled placeholder button for a tool that is not implemented.
fn tool_placeholder_button(
    shell_state: &Phase0Shell,
    id: &'static str,
    icon: UiIcon,
    message_id: fn() -> MessageId,
) -> impl gpui::IntoElement {
    let tooltip = shell_state.localize(&message_id());
    icon_button(id, icon, IconButtonState::Placeholder, Some(tooltip))
}

/// Active state for the select button when manipulating, enabled otherwise.
fn select_button_state(tool_mode: ToolMode) -> IconButtonState {
    if tool_mode == ToolMode::Manipulate {
        IconButtonState::Active
    } else {
        IconButtonState::Enabled
    }
}

/// Active state for a draw button when its edge mode is the current one.
fn draw_button_state(
    tool_mode: ToolMode,
    current_edge_mode: DrawEdgeMode,
    target_edge_mode: DrawEdgeMode,
) -> IconButtonState {
    if tool_mode == ToolMode::Draw && current_edge_mode == target_edge_mode {
        IconButtonState::Active
    } else {
        IconButtonState::Enabled
    }
}

#[cfg(test)]
mod tests {
    //! Tests for tool rail button state helpers.

    use super::{DrawEdgeMode, IconButtonState, ToolMode, draw_button_state, select_button_state};

    #[test]
    fn select_button_state_tracks_tool_mode() {
        assert_eq!(
            select_button_state(ToolMode::Manipulate),
            IconButtonState::Active
        );
        assert_eq!(
            select_button_state(ToolMode::Draw),
            IconButtonState::Enabled
        );
    }

    #[test]
    fn draw_line_button_state_tracks_edge_mode() {
        assert_eq!(
            draw_button_state(ToolMode::Draw, DrawEdgeMode::Line, DrawEdgeMode::Line),
            IconButtonState::Active
        );
        assert_eq!(
            draw_button_state(ToolMode::Draw, DrawEdgeMode::BezierAuto, DrawEdgeMode::Line),
            IconButtonState::Enabled
        );
        assert_eq!(
            draw_button_state(ToolMode::Manipulate, DrawEdgeMode::Line, DrawEdgeMode::Line),
            IconButtonState::Enabled
        );
    }

    #[test]
    fn draw_curve_button_state_tracks_edge_mode() {
        assert_eq!(
            draw_button_state(
                ToolMode::Draw,
                DrawEdgeMode::BezierAuto,
                DrawEdgeMode::BezierAuto
            ),
            IconButtonState::Active
        );
        assert_eq!(
            draw_button_state(ToolMode::Draw, DrawEdgeMode::Line, DrawEdgeMode::BezierAuto),
            IconButtonState::Enabled
        );
        assert_eq!(
            draw_button_state(
                ToolMode::Manipulate,
                DrawEdgeMode::BezierAuto,
                DrawEdgeMode::BezierAuto
            ),
            IconButtonState::Enabled
        );
    }
}
