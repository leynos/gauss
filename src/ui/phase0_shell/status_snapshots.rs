//! Capture user-visible status text without snapshotting the GPUI element tree.

use gpui::TestAppContext;

use super::setup_phase0_shell;
use crate::model::{EdgeMode, ToolMode};

#[gpui::test]
fn shell_snapshot_modes(cx: &mut TestAppContext) {
    let (view, visual) = setup_phase0_shell(cx);
    let lines = visual.update(|_, app| {
        view.update(app, |shell, _| {
            shell.last_maximized_state = Some(false);
            shell.state.tool_mode = ToolMode::Draw;
            shell.state.edge_mode = EdgeMode::Line;
            let line = shell.mode_status_line();
            shell.state.edge_mode = EdgeMode::BezierAuto;
            let curve = shell.mode_status_line();
            shell.state.tool_mode = ToolMode::Manipulate;
            let manipulate = shell.mode_status_line();
            shell.last_maximized_state = Some(true);
            let maximized = shell.mode_status_line();
            assert_ne!(line, curve, "the drawing edge must affect the status");
            assert!(
                maximized.starts_with(&manipulate) && maximized != manipulate,
                "maximizing should append an indicator to {manipulate:?}"
            );
            [line, curve, manipulate, maximized].join("\n")
        })
    });
    insta::assert_snapshot!("mode_status", lines);
}

#[gpui::test]
fn shell_snapshot_file_operations(cx: &mut TestAppContext) {
    let (view, visual) = setup_phase0_shell(cx);
    let lines = visual.update(|_, app| {
        view.update(app, |shell, _| {
            // Add conditions in ascending priority so the snapshot also exposes
            // an accidental preference for an older, lower-priority message.
            shell.last_opened_path = Some("drawings/City plan.svg".into());
            let opened = shell.file_status_line();
            shell.last_saved_path = Some("drafts/Station.svg".into());
            let saved = shell.file_status_line();
            shell.last_open_error = Some("Invalid SVG path".into());
            let open_error = shell.file_status_line();
            shell.last_save_error = Some("Permission denied".into());
            let save_error = shell.file_status_line();
            shell.shell_status_error = Some("Clipboard unavailable".into());
            let shell_error = shell.file_status_line();
            shell.last_history_error = Some("Undo target missing".into());
            let history_error = shell.file_status_line();
            [
                opened,
                saved,
                open_error,
                save_error,
                shell_error,
                history_error,
            ]
        })
    });
    let text = lines.map(|line| line.expect("each active operation should emit a status"));
    for line in &text {
        assert!(
            !line.contains("{path}") && !line.contains("{error}"),
            "status contains an unresolved template argument: {line}"
        );
    }
    insta::assert_snapshot!("file_status", text.join("\n"));
}
