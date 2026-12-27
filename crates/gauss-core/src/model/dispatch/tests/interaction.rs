//! Exercise independent selection history and actual tool output without a window.

use rstest::{fixture, rstest};

use super::square;
use crate::model::{
    Action,
    Changes,
    Command,
    Dispatch,
    DispatchError,
    Document,
    EngineState,
    ResourceStore,
    SelItem,
    SelectAnchorHit,
    SelectDragDocumentSnapshot,
    SelectPointerDownInput,
    SelectPointerHit,
    SelectPointerMoveInput,
    SelectPointerUpInput,
    SelectToolState,
    ShapeId,
    ShapeMovement,
    ToolCommand,
    ToolInputEvent,
    ToolMode,
    Vec2,
};

/// Check the reported transition alongside subsequent state assertions.
fn assert_changed(state: &mut EngineState, action: Action) {
    let outcome = state.dispatch(action);
    assert!(
        matches!(outcome, Ok(Dispatch::Changed(_))),
        "{action:?} should change state, got {outcome:?}"
    );
}

/// Start a drag through the same pointer-down transition used by the shell.
#[fixture]
fn dragging(square: (EngineState, ShapeId)) -> (EngineState, ShapeId) {
    let (mut state, id) = square;
    let input = SelectPointerDownInput {
        drag_snapshot: SelectDragDocumentSnapshot::from_document(&state.document),
        previous_selection: state.selection.clone(),
        hit: SelectPointerHit::Anchor(SelectAnchorHit {
            shape_index: 0,
            shape_id: id,
            anchor_index: 0,
        }),
        cursor_world: Vec2::ZERO,
        is_shift_held: false,
    };
    let outcome = state.handle_tool_input_event(ToolInputEvent::SelectPointerDown {
        input: Box::new(input),
    });
    assert!(
        matches!(outcome, Ok(Dispatch::Changed(_))),
        "tool input should change state, got {outcome:?}"
    );
    (state, id)
}

#[rstest]
fn deletion_and_selection_replay_are_independent(dragging: (EngineState, ShapeId)) {
    let (mut state, id) = dragging;
    let selected = state.selection.clone();
    assert!(
        matches!(state.select_tool_state, SelectToolState::Dragging(_)),
        "pointer-down must start a drag"
    );
    let result = state.dispatch(Action::DeleteSelection);
    assert!(
        matches!(result, Ok(Dispatch::Changed(ref c)) if c.interaction.selection_history && c.document_history),
        "delete should record both histories, got {result:?}"
    );
    assert!(
        matches!(result, Ok(Dispatch::Changed(ref c)) if c.interaction.tool),
        "delete should report the drag reset, got {result:?}"
    );
    assert_eq!(
        state.select_tool_state,
        SelectToolState::Idle,
        "deleting an anchor ends the gesture"
    );
    let edited = state.document.shape(id).cloned();
    assert_changed(&mut state, Action::SelectionUndo);
    assert_eq!(
        state.selection, selected,
        "selection undo restores the selected anchor"
    );
    assert_eq!(
        state.document.shape(id),
        edited.as_ref(),
        "selection undo leaves edited geometry alone"
    );
    assert_changed(&mut state, Action::Undo);
    assert_ne!(
        state.document.shape(id),
        edited.as_ref(),
        "document undo restores the missing anchor"
    );
    assert_eq!(
        state.selection, selected,
        "document undo leaves selection alone"
    );
    assert_changed(&mut state, Action::SelectionRedo);
    assert!(
        state.selection.is_empty(),
        "selection redo clears the selection"
    );
    assert_changed(&mut state, Action::Redo);
    assert_eq!(
        state.document.shape(id),
        edited.as_ref(),
        "document redo reapplies deletion"
    );
}

#[rstest]
fn drag_completion_records_only_the_final_movement(dragging: (EngineState, ShapeId)) {
    let (mut state, id) = dragging;
    let original = state.document.shape(id).cloned();
    let outcome = state.handle_tool_input_event(ToolInputEvent::SelectPointerMove {
        input: Box::new(SelectPointerMoveInput {
            is_dragging: true,
            has_primary_button: true,
            cursor_world: Vec2::new(4.0, 5.0),
        }),
    });
    assert!(
        matches!(outcome, Ok(Dispatch::Changed(_))),
        "tool input should change state, got {outcome:?}"
    );
    assert_ne!(
        state.document.shape(id),
        original.as_ref(),
        "preview must update the drawing"
    );
    assert!(
        !state.can_undo_document(),
        "preview must not consume an undo step"
    );
    let finish = Vec2::new(12.0, 14.0);
    let release_outcome = state.handle_tool_input_event(ToolInputEvent::SelectPointerUp {
        input: Box::new(SelectPointerUpInput {
            state: state.select_tool_state.clone(),
            is_primary_button: true,
            cursor_world: finish,
        }),
    });
    assert!(
        matches!(release_outcome, Ok(Dispatch::Changed(_))),
        "tool input should change state, got {release_outcome:?}"
    );
    let position = state
        .document
        .shape(id)
        .and_then(|shape| shape.path.anchors.first())
        .map(|anchor| anchor.pos);
    assert_eq!(
        position,
        Some(finish),
        "commit must use the drag origin without adding the preview twice"
    );
    assert_eq!(
        state.document_history_len(),
        1,
        "one drag should yield one undo step"
    );
    assert_eq!(
        state.select_tool_state,
        SelectToolState::Idle,
        "release must end the gesture"
    );
    assert_changed(&mut state, Action::Undo);
    assert_eq!(
        state.document.shape(id),
        original.as_ref(),
        "undo should restore the pre-preview shape"
    );
}

#[rstest]
#[case::undo_available(false)]
#[case::redo_available(true)]
fn opening_a_document_discards_prior_interactions(
    dragging: (EngineState, ShapeId),
    #[case] undo_before_open: bool,
) {
    let (mut state, id) = dragging;
    state.active_path = Some(id);
    let outcome = state.apply_tool_commands([ToolCommand::ApplyDocumentCommand(Box::new(
        Command::MoveShapes {
            movements: vec![ShapeMovement {
                shape_id: id,
                delta: Vec2::new(1.0, 2.0),
            }],
        },
    ))]);
    assert!(
        matches!(outcome, Ok(Dispatch::Changed(_))),
        "tool input should change state, got {outcome:?}"
    );
    assert!(
        state.can_undo_document() && state.can_undo_selection(),
        "opening must start with populated histories"
    );
    if undo_before_open {
        assert_changed(&mut state, Action::SelectionUndo);
        assert_changed(&mut state, Action::Undo);
        assert!(
            state.can_redo_document() && state.can_redo_selection(),
            "redo stacks should both be populated"
        );
    }
    state.open_document(
        Document::new(),
        ResourceStore::new(),
        Some("metadata".into()),
    );
    assert_eq!(
        state.gauss_metadata_block.as_deref(),
        Some("metadata"),
        "open must install the new metadata"
    );
    assert!(state.document.is_empty(), "open replaces the drawing");
    assert!(
        state.active_path.is_none() && state.selection.is_empty(),
        "open must drop stale targets"
    );
    assert_eq!(
        state.select_tool_state,
        SelectToolState::Idle,
        "open cancels the gesture"
    );
    for action in [
        Action::Undo,
        Action::Redo,
        Action::SelectionUndo,
        Action::SelectionRedo,
    ] {
        assert_eq!(
            state.dispatch(action),
            Ok(Dispatch::Unchanged),
            "open must reset {action:?}"
        );
    }
}

#[rstest]
fn pending_selection_redo_survives_a_new_selection(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    assert_changed(&mut state, Action::SelectAll);
    assert_changed(&mut state, Action::DeselectAll);
    assert_changed(&mut state, Action::SelectionUndo);
    assert!(
        state.can_redo_selection(),
        "selection undo must make redo available"
    );
    assert_changed(&mut state, Action::DeleteSelection);
    assert!(
        state.can_redo_selection(),
        "recording a new selection must preserve pending redo"
    );
    assert_changed(&mut state, Action::SelectionRedo);
    assert!(!state.can_redo_selection(), "redo consumes the transition");
    assert!(
        state.document.shape(id).is_none(),
        "selection replay must not recreate shapes"
    );
}

#[rstest]
fn modes_are_completed_in_the_editor(square: (EngineState, ShapeId)) {
    let (mut state, _) = square;
    for (action, mode) in [
        (Action::ActivatePenTool, ToolMode::Draw),
        (Action::ActivateSelectTool, ToolMode::Manipulate),
    ] {
        assert!(
            matches!(state.dispatch(action), Ok(Dispatch::Changed(ref c)) if c.interaction.tool),
            "switching to {mode:?} must report a tool change"
        );
        assert_eq!(
            state.tool_mode, mode,
            "the tool must change without shell intervention"
        );
        assert_eq!(
            state.dispatch(action),
            Ok(Dispatch::Unchanged),
            "activating the same mode twice should be a no-op"
        );
    }
}

#[rstest]
fn failed_tool_command_reports_prior_selection_and_stops(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    state.document.clear();
    let mut selection = state.selection.clone();
    selection.items.push(SelItem::Shape(id));
    let result = state.apply_tool_commands([
        ToolCommand::SetSelection(selection),
        ToolCommand::ApplyDocumentCommand(Box::new(Command::MoveShapes {
            movements: vec![ShapeMovement {
                shape_id: id,
                delta: Vec2::new(1.0, 0.0),
            }],
        })),
        ToolCommand::SetToolMode(ToolMode::Draw),
    ]);
    assert!(
        matches!(
            result,
            Err(DispatchError::Application {
                changes: Changes {
                    previous_selection: Some(_),
                    document_history: false,
                    document: false,
                    ..
                },
                ..
            })
        ),
        "failure must retain only prior changes, got {result:?}"
    );
    assert_eq!(
        state.tool_mode,
        ToolMode::Manipulate,
        "commands after the failure must not run"
    );
}
