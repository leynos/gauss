//! Run the shared corpus using only the public, GPUI-independent editor API.

use gauss_core::{
    editor_parity::{CASES, Case, Input, Observation, Outcome},
    model::{Action, Dispatch, DispatchError, EngineState, FileError, ToolMode, Vec2},
};
use rstest::rstest;

/// Count the anchors in draw order so shape removal differs from anchor removal.
fn anchor_counts(state: &EngineState) -> Vec<usize> {
    state
        .inspect()
        .document()
        .iter_in_draw_order()
        .map(|shape| shape.path.anchors.len())
        .collect()
}

/// Establish the failure occurs with two live redo targets.
fn assert_failed_open(state: &EngineState, observation: &Observation) {
    let view = state.inspect();
    assert!(
        view.document_history().redo,
        "open failure must preserve document redo"
    );
    assert!(
        view.selection_history().redo,
        "open failure must preserve selection redo"
    );
    assert!(
        !view.selection().is_empty(),
        "selection undo should have restored the target"
    );
    assert_eq!(
        anchor_counts(state),
        vec![4],
        "undo must restore the square"
    );
    assert_eq!(
        observation.outcome,
        Outcome::Open(Err(FileError::Read("source unavailable".to_owned()))),
        "the adapter must retain the typed read error"
    );
}

/// Check the recorded changes as well as the resulting geometry.
fn assert_deleted(case: Case, state: &EngineState) {
    let expected = if case == Case::Shape { vec![] } else { vec![3] };
    assert_eq!(
        anchor_counts(state),
        expected,
        "{case:?} deleted the wrong target"
    );
    assert!(
        state.selection.is_empty(),
        "deletion must clear the selection"
    );
    assert_eq!(
        state.tool_mode,
        ToolMode::Manipulate,
        "deletion must follow the tool switch"
    );
}

#[rstest]
fn every_headless_case_exercises_its_promised_transitions() {
    for &case in CASES {
        let mut state = case.initial_state();
        let initial = state.document.clone();
        let mut outcomes = Vec::new();
        for input in case.inputs() {
            let observation = input.headless(&mut state);
            match &observation.outcome {
                Outcome::Open(_) => assert_failed_open(&state, &observation),
                Outcome::Action(
                    Action::DeleteSelection | Action::Redo,
                    Ok(Dispatch::Changed(_)),
                ) => {
                    assert_deleted(case, &state);
                }
                _ => {}
            }
            outcomes.push(observation.outcome);
        }
        assert_eq!(
            state.document, initial,
            "{case:?} should finish with the initial drawing"
        );
        assert_outcomes(case, &outcomes);
    }
}

/// A common implementation defect in both adapters must not pass by agreement.
fn assert_outcomes(case: Case, outcomes: &[Outcome]) {
    if case == Case::StaleAnchor {
        assert!(
            matches!(
                outcomes,
                [
                    Outcome::Initial,
                    Outcome::Action(Action::DeleteSelection, Err(DispatchError::Preparation(_)))
                ]
            ),
            "stale anchor must produce a preparation failure, got {outcomes:?}"
        );
        return;
    }
    assert!(
        outcomes.contains(&Outcome::Action(
            Action::DeleteSelection,
            Ok(Dispatch::Unchanged)
        )),
        "{case:?} needs a protected or empty deletion"
    );
    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Open(Err(FileError::Read(_))))),
        "{case:?} must include a failed open"
    );
    for action in [
        Action::DeleteSelection,
        Action::Undo,
        Action::Redo,
        Action::SelectionUndo,
        Action::SelectionRedo,
    ] {
        assert!(
            outcomes.iter().any(|outcome| matches!(outcome, Outcome::Action(actual, Ok(Dispatch::Changed(_))) if *actual == action)),
            "{case:?} did not exercise {action:?}, got {outcomes:?}"
        );
    }
}

#[rstest]
#[case::state_only(false)]
#[case::outcome_only(true)]
fn comparison_rejects_a_divergent_adapter(#[case] corrupt_result: bool) {
    let case = Case::Shape;
    let mut adapter = case.initial_state();
    let failure = case
        .verify(|input| {
            let observed = input.headless(&mut adapter);
            if !matches!(input, Input::OpenFailure(_)) {
                return observed;
            }
            if corrupt_result {
                let wrong = FileError::Decode("source unavailable".to_owned());
                return Observation::capture(&adapter, Outcome::Open(Err(wrong)));
            }
            adapter.viewport.pan = Vec2::ZERO;
            Observation::capture(&adapter, observed.outcome)
        })
        .expect_err("the deliberately divergent adapter must fail");
    assert!(
        matches!(failure.input, Input::OpenFailure(FileError::Read(_))),
        "the first divergence must identify the injected step, got {failure}"
    );
}
