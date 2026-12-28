//! Exercise the real focused-window bindings against the headless reference.

use gauss_core::editor_parity::{CASES, Input, Observation, Outcome};
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::Phase0Shell;
use crate::{
    model::Action,
    ui::{
        GpuiActivatePenTool,
        GpuiActivateSelectTool,
        GpuiDeleteSelection,
        GpuiRedo,
        GpuiSelectAll,
        GpuiSelectionRedo,
        GpuiSelectionUndo,
        GpuiUndo,
    },
};

/// Use the public action types independently of the shell's binding table.
fn dispatch_bound_action(cx: &mut VisualTestContext, action: Action) {
    match action {
        Action::DeleteSelection => cx.dispatch_action(GpuiDeleteSelection),
        Action::SelectAll => cx.dispatch_action(GpuiSelectAll),
        Action::ActivatePenTool => cx.dispatch_action(GpuiActivatePenTool),
        Action::ActivateSelectTool => cx.dispatch_action(GpuiActivateSelectTool),
        Action::Undo => cx.dispatch_action(GpuiUndo),
        Action::Redo => cx.dispatch_action(GpuiRedo),
        Action::SelectionUndo => cx.dispatch_action(GpuiSelectionUndo),
        Action::SelectionRedo => cx.dispatch_action(GpuiSelectionRedo),
        other => panic!("missing GPUI corpus binding for {other:?}"),
    }
    cx.run_until_parked();
}

/// Read the actual handler result without re-dispatching to reconstruct it.
fn take_result(shell: &mut Phase0Shell, action: Action) -> Outcome {
    let events = shell.parity_results.as_mut().expect("recording enabled");
    assert_eq!(
        events.len(),
        1,
        "{action:?} must dispatch exactly once, got {events:?}"
    );
    events.pop().expect("one recorded dispatch")
}

/// Inject external results at the same completion point as a native prompt.
fn observe(cx: &mut VisualTestContext, view: &Entity<Phase0Shell>, input: &Input) -> Observation {
    let outcome = match input {
        Input::Initial => Outcome::Initial,
        Input::Action(action) => {
            dispatch_bound_action(cx, *action);
            cx.update(|_, app| view.update(app, |shell, _| take_result(shell, *action)))
        }
        Input::OpenFailure(error) => {
            let result = cx.update(|_, app| {
                view.update(app, |shell, view_cx| {
                    let completion = shell.complete_open(Err(error.clone()));
                    view_cx.notify();
                    completion
                })
            });
            cx.run_until_parked();
            Outcome::Open(result)
        }
    };
    cx.read(|app| Observation::capture(&view.read(app).state, outcome))
}

#[gpui::test]
fn focused_actions_match_headless_after_every_input(cx: &mut TestAppContext) {
    cx.update(crate::ui::init);
    for &case in CASES {
        let (view, visual) = cx.add_window_view(|_, view_cx| {
            let mut shell = Phase0Shell::new_for_tests(view_cx);
            shell.state = case.initial_state();
            shell.parity_results = Some(Vec::new());
            shell
        });
        let result = case.verify(|input| observe(visual, &view, input));
        assert!(result.is_ok(), "{case:?} GPUI parity failure: {result:?}");
    }
}
