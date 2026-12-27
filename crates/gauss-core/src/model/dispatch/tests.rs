//! Exercise the same entry point as the shell without a window or application.

use rstest::{fixture, rstest};

use super::{Action, Dispatch, EngineState, SelItem, ToolMode};
use crate::{
    model::{ShapeId, Vec2},
    test_helpers::{shape_id_from_seed, square_shape},
};

/// A square stays editable after removing one anchor.
#[fixture]
fn square() -> (EngineState, ShapeId) {
    let mut state = EngineState::new();
    state.tool_mode = ToolMode::Manipulate;
    let id = state.document.append_shape(square_shape(
        shape_id_from_seed(1),
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 10.0),
    ));
    (state, id)
}

#[rstest]
#[case::shape(true, false)]
#[case::anchor(false, true)]
#[case::shape_takes_priority(true, true)]
fn contextual_delete_is_undoable(
    square: (EngineState, ShapeId),
    #[case] select_shape: bool,
    #[case] select_anchor: bool,
) {
    let (mut state, id) = square;
    if select_anchor {
        state.selection.items.push(SelItem::Anchor {
            shape: id,
            anchor: 1,
        });
    }
    if select_shape {
        state.selection.items.push(SelItem::Shape(id));
    }
    let previous = state.selection.clone();
    let original = state
        .document
        .shape(id)
        .cloned()
        .expect("fixture contains a square");
    let result = state.dispatch(Action::DeleteSelection);
    assert!(
        matches!(result, Ok(Dispatch::Edited(Some(ref old))) if old == &previous),
        "delete should return the previous selection, got {result:?}"
    );
    assert!(
        state.selection.is_empty(),
        "delete should clear the selection"
    );
    let anchors = state
        .document
        .shape(id)
        .map(|shape| shape.path.anchors.len());
    assert_eq!(
        anchors,
        (!select_shape).then_some(3),
        "delete should affect the selected target"
    );
    assert!(
        matches!(state.dispatch(Action::Undo), Ok(Dispatch::Replayed(Ok(())))),
        "undo should replay the document edit"
    );
    assert_eq!(
        state.document.shape(id),
        Some(&original),
        "undo should restore the original square"
    );
    assert!(
        !state.can_undo_document(),
        "delete should create exactly one undo step"
    );
}

#[rstest]
fn empty_delete_preserves_the_document_and_history(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    let before = state.document.shape(id).cloned();
    assert!(
        matches!(
            state.dispatch(Action::DeleteSelection),
            Ok(Dispatch::Unchanged)
        ),
        "an empty selection should have no delete target"
    );
    assert_eq!(
        state.document.shape(id),
        before.as_ref(),
        "empty delete must preserve geometry"
    );
    assert!(
        !state.can_undo_document(),
        "empty delete must leave history empty"
    );
}

#[rstest]
#[case::select(Action::SelectAll)]
#[case::clear(Action::DeselectAll)]
#[case::pen(Action::ActivatePenTool)]
#[case::manipulate(Action::ActivateSelectTool)]
#[case::undo(Action::Undo)]
#[case::redo(Action::Redo)]
#[case::selection_undo(Action::SelectionUndo)]
#[case::selection_redo(Action::SelectionRedo)]
fn editor_actions_bypass_command_preparation(
    square: (EngineState, ShapeId),
    #[case] action: Action,
) {
    let (mut state, _) = square;
    let result = state.dispatch(action);
    assert!(
        matches!(result, Ok(ref outcome) if !matches!(outcome, Dispatch::Unsupported)),
        "editor action {action:?} should be routed, got {result:?}"
    );
    assert!(
        !state.can_undo_document(),
        "editor actions must not create document edits"
    );
}
