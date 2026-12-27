//! Cursor movement and surviving document effects during history replay.

use rstest::rstest;

use super::square;
use crate::{
    model::{
        Action,
        Changes,
        Command,
        DispatchError,
        EngineState,
        HistoryError,
        ShapeId,
        ShapeMovement,
        UserError,
        Vec2,
    },
    test_helpers::{shape_id_from_seed, square_shape},
};

/// Record one movement so that removing its target invalidates replay.
fn move_shape(state: &mut EngineState, shape_id: ShapeId) -> Result<(), UserError> {
    state.apply_document_command(Command::MoveShapes {
        movements: vec![ShapeMovement {
            shape_id,
            delta: Vec2::new(1.0, 0.0),
        }],
    })
}

#[rstest]
fn open_group_blocks_replay_before_cursor_movement(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    move_shape(&mut state, id).expect("a valid shape should move");
    state
        .begin_document_history_group()
        .expect("group should open");
    assert_eq!(
        state.dispatch(Action::Undo),
        Err(DispatchError::History {
            source: HistoryError::UndoWhileGroupActive,
            changes: Changes::default(),
        }),
        "open groups block undo before any change"
    );
    assert!(
        state.can_undo_document(),
        "the prior entry must remain available"
    );
    assert!(
        !state.can_redo_document(),
        "blocked undo must not create redo"
    );
}

#[rstest]
#[case::only_cursor_moves(false)]
#[case::surviving_group_member(true)]
fn replay_failure_reports_independent_cursor_and_document_changes(
    square: (EngineState, ShapeId),
    #[case] include_valid_move: bool,
) {
    let (mut state, valid) = square;
    let original = state.document.shape(valid).cloned();
    let stale = state.document.append_shape(square_shape(
        shape_id_from_seed(2),
        Vec2::new(2.0, 2.0),
        Vec2::new(4.0, 4.0),
    ));
    state
        .begin_document_history_group()
        .expect("group should open");
    if include_valid_move {
        move_shape(&mut state, valid).expect("the surviving shape should move");
        assert_ne!(
            state.document.shape(valid),
            original.as_ref(),
            "the valid move must affect the document"
        );
    }
    move_shape(&mut state, stale).expect("the target must initially exist");
    state
        .end_document_history_group()
        .expect("group should close");
    state
        .document
        .remove_shape_by_id(stale)
        .expect("remove one replay target");
    let result = state.dispatch(Action::Undo);
    assert!(
        matches!(result, Err(DispatchError::History {
        source: HistoryError::UndoReplayFailed { .. },
        changes: Changes { document, document_history: true, previous_selection: None, .. }
    }) if document == include_valid_move),
        "replay must report its actual net effects, got {result:?}"
    );
    assert_eq!(
        state.document.shape(valid),
        original.as_ref(),
        "the surviving member must be restored"
    );
    assert!(
        state.can_redo_document(),
        "failed replay still advanced the cursor"
    );
}
