//! Exercise the same entry point as the shell without a window or application.

use rstest::{fixture, rstest};

mod replay;
use super::{
    Action,
    Changes,
    Dispatch,
    DispatchError,
    EngineState,
    SelItem,
    ShellRequest,
    ToolMode,
    UserError,
};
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
        matches!(result, Ok(Dispatch::Changed(Changes { document: true, document_history: true, previous_selection: Some(ref old) })) if old == &previous),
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
        matches!(
            state.dispatch(Action::Undo),
            Ok(Dispatch::Changed(Changes {
                document: true,
                document_history: true,
                previous_selection: None
            }))
        ),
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
#[case::pen(Action::ActivatePenTool, ShellRequest::ActivatePen)]
#[case::manipulate(Action::ActivateSelectTool, ShellRequest::ActivateSelect)]
#[case::selection_undo(Action::SelectionUndo, ShellRequest::UndoSelection)]
#[case::selection_redo(Action::SelectionRedo, ShellRequest::RedoSelection)]
fn delegated_actions_do_not_claim_changes(
    square: (EngineState, ShapeId),
    #[case] action: Action,
    #[case] request: ShellRequest,
) {
    let (mut state, _) = square;
    assert_eq!(
        state.dispatch(action),
        Ok(Dispatch::Pending(request)),
        "the shell must complete {action:?}"
    );
    assert!(
        !state.can_undo_document(),
        "delegation must not create document edits"
    );
}

#[rstest]
fn selecting_twice_reports_only_one_change(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    let previous = state.selection.clone();
    assert_eq!(
        state.dispatch(Action::SelectAll),
        Ok(Dispatch::Changed(Changes {
            previous_selection: Some(previous),
            ..Changes::default()
        })),
        "selection alone must change"
    );
    assert!(
        state.selection.contains(&SelItem::Shape(id)),
        "select all must select the square"
    );
    assert_eq!(
        state.dispatch(Action::SelectAll),
        Ok(Dispatch::Unchanged),
        "repeated selection must be a no-op"
    );
}

#[rstest]
#[case::undo(Action::Undo)]
#[case::redo(Action::Redo)]
#[case::clear(Action::DeselectAll)]
#[case::reorder(Action::RaiseSelection)]
fn unavailable_actions_have_no_effect(square: (EngineState, ShapeId), #[case] action: Action) {
    let (mut state, _) = square;
    assert_eq!(
        state.dispatch(action),
        Ok(Dispatch::Unchanged),
        "unavailable {action:?} must have no effect"
    );
    assert!(!state.can_undo_document(), "there must be no new undo step");
}

#[rstest]
fn unsupported_and_stale_requests_have_distinct_errors(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    let action = Action::ToggleNoFill;
    assert_eq!(
        state.dispatch(action),
        Err(DispatchError::Unsupported(action)),
        "style changes remain unsupported"
    );
    state.selection.items.push(SelItem::Shape(id));
    state.document.clear();
    assert_eq!(
        state.dispatch(Action::DeleteSelection),
        Err(DispatchError::Preparation(UserError::ShapeNotFound(id))),
        "a stale selection must fail before application"
    );
}

#[rstest]
fn partial_deletion_reports_geometry_without_history(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    state.selection.items = vec![SelItem::Shape(id), SelItem::Shape(id)];
    let selection = state.selection.clone();
    let result = state.dispatch(Action::DeleteSelection);
    assert!(
        matches!(
            result,
            Err(DispatchError::Application {
                changes: Changes {
                    document: true,
                    document_history: false,
                    previous_selection: None
                },
                ..
            })
        ),
        "deleting the same target twice leaves a partial edit, got {result:?}"
    );
    assert!(
        state.document.is_empty(),
        "the first removal must survive the second failure"
    );
    assert_eq!(
        state.selection, selection,
        "failed deletion must not clear selection"
    );
    assert!(!state.can_undo_document(), "no inverse was recorded");
}

#[rstest]
fn redo_reports_document_and_cursor_changes(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    state.selection.items.push(SelItem::Shape(id));
    for action in [Action::DeleteSelection, Action::Undo] {
        assert!(
            matches!(
                state.dispatch(action),
                Ok(Dispatch::Changed(Changes {
                    document: true,
                    document_history: true,
                    ..
                }))
            ),
            "{action:?} must change the drawing and history before redo"
        );
    }
    assert!(
        state.document.shape(id).is_some(),
        "redo needs a restored target"
    );
    assert_eq!(
        state.dispatch(Action::Redo),
        Ok(Dispatch::Changed(Changes {
            document: true,
            document_history: true,
            previous_selection: None,
        })),
        "redo should remove the shape and consume the redo entry"
    );
    assert!(state.document.is_empty(), "the restored shape must be gone");
    assert!(
        !state.can_redo_document(),
        "redo must exhaust the recorded entry"
    );
}
