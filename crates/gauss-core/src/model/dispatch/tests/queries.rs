//! Check borrowed editor queries against dispatch and independent history replay.

use rstest::rstest;

use super::square;
use crate::model::{
    Action,
    Dispatch,
    DispatchError,
    EditorView,
    EngineState,
    HistoryAvailability,
    PatternResource,
    SelItem,
    SelectToolState,
    ShapeId,
    ToolMode,
    Vec2,
};

/// Verify a live request has an effect, including during fixture preparation.
fn apply_change(state: &mut EngineState, action: Action) {
    assert!(
        state.inspect().is_applicable(action),
        "{action:?} should be available"
    );
    let result = state.dispatch(action);
    assert!(
        matches!(result, Ok(Dispatch::Changed(_))),
        "{action:?} should change state, got {result:?}"
    );
}

#[rstest]
#[case::delete_shape(Action::DeleteSelection, ToolMode::Draw, true)]
#[case::activate_pen(Action::ActivatePenTool, ToolMode::Manipulate, true)]
#[case::same_tool(Action::ActivateSelectTool, ToolMode::Manipulate, false)]
#[case::same_selection(Action::SelectAll, ToolMode::Draw, false)]
#[case::clear_selection(Action::DeselectAll, ToolMode::Draw, true)]
#[case::already_at_top(Action::RaiseSelection, ToolMode::Manipulate, false)]
#[case::unsupported(Action::ToggleNoFill, ToolMode::Draw, false)]
fn applicability_matches_dispatch_for_a_selected_shape(
    square: (EngineState, ShapeId),
    #[case] action: Action,
    #[case] mode: ToolMode,
    #[case] expected: bool,
) {
    let (mut state, id) = square;
    state.tool_mode = mode;
    state.selection.items.push(SelItem::Shape(id));
    let available = state.inspect().is_applicable(action);
    assert_eq!(
        available, expected,
        "wrong availability for {action:?} in {mode:?}"
    );
    let result = state.dispatch(action);
    assert_eq!(
        matches!(result, Ok(Dispatch::Changed(_))),
        available,
        "dispatch and inspection disagree for {action:?}, got {result:?}"
    );
}

#[rstest]
fn anchor_deletion_needs_manipulate_mode_and_a_live_shape(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    state.selection.items.push(SelItem::Anchor {
        shape: id,
        anchor: 0,
    });
    state.tool_mode = ToolMode::Draw;
    assert!(
        !state.inspect().is_applicable(Action::DeleteSelection),
        "draw mode protects selected anchors"
    );
    assert_eq!(
        state.dispatch(Action::DeleteSelection),
        Ok(Dispatch::Unchanged),
        "draw mode must preserve geometry"
    );
    apply_change(&mut state, Action::ActivateSelectTool);
    let original = state.inspect().geometry(id).cloned();
    apply_change(&mut state, Action::DeleteSelection);
    assert_ne!(
        state.inspect().geometry(id),
        original.as_ref(),
        "deleting an anchor changes the path"
    );
    apply_change(&mut state, Action::Undo);
    assert_eq!(
        state.inspect().geometry(id),
        original.as_ref(),
        "undo restores the path"
    );
    apply_change(&mut state, Action::SelectionUndo);
    state.document.clear();
    assert!(
        !state.inspect().is_applicable(Action::DeleteSelection),
        "a stale target fails preparation"
    );
    assert!(
        matches!(
            state.dispatch(Action::DeleteSelection),
            Err(DispatchError::Preparation(_))
        ),
        "dispatch must reject the stale anchor"
    );
}

/// Selection replay restores the target and resets any active gesture.
fn assert_restored_selection(view: EditorView<'_>, id: ShapeId) {
    assert!(
        view.selection().contains(&SelItem::Shape(id)),
        "selection undo must restore the target"
    );
    assert_eq!(
        view.tool_mode(),
        ToolMode::Manipulate,
        "inspection must preserve tool mode"
    );
    assert_eq!(
        view.select_tool_state(),
        &SelectToolState::Idle,
        "selection replay resets the gesture"
    );
    assert!(
        view.is_applicable(Action::DeleteSelection),
        "the restored selection can be deleted"
    );
}

/// Each undo leaves its own redo target available.
fn assert_history_cursors(view: EditorView<'_>) {
    assert_eq!(
        view.document_history(),
        HistoryAvailability {
            undo: false,
            redo: true
        },
        "document cursor moved"
    );
    assert_eq!(
        view.selection_history(),
        HistoryAvailability {
            undo: true,
            redo: true
        },
        "selection cursor moved"
    );
}

/// Replay both targets to detect inspection that changes the stored entries.
fn assert_redo_targets(state: &mut EngineState) {
    apply_change(state, Action::SelectionRedo);
    assert!(
        state.inspect().selection().is_empty(),
        "selection redo target must survive inspection"
    );
    apply_change(state, Action::Redo);
    assert!(
        state.inspect().document().is_empty(),
        "document redo target must survive inspection"
    );
    assert!(
        !state.inspect().selection_history().redo,
        "selection redo must be exhausted"
    );
    assert!(
        !state.inspect().document_history().redo,
        "document redo must be exhausted"
    );
}

#[rstest]
fn repeated_inspection_preserves_both_history_cursors(square: (EngineState, ShapeId)) {
    let (mut state, id) = square;
    let pattern = PatternResource::new("dots", "<circle/>");
    let key = state.resources.insert_pattern(pattern.clone());
    state.viewport.pan = Vec2::new(4.0, 7.0);
    let viewport = state.viewport;
    let path = state
        .inspect()
        .geometry(id)
        .cloned()
        .expect("the fixture must contain a square");
    apply_change(&mut state, Action::SelectAll);
    apply_change(&mut state, Action::DeleteSelection);
    assert!(
        state.inspect().geometry(id).is_none(),
        "deleted geometry should disappear"
    );
    apply_change(&mut state, Action::Undo);
    apply_change(&mut state, Action::SelectionUndo);
    for _ in 0..2 {
        let view = state.inspect();
        assert_eq!(
            view.document().shape_id_at(0),
            Some(id),
            "undo must restore draw order"
        );
        assert_eq!(
            view.geometry(id),
            Some(&path),
            "the restored geometry must be visible"
        );
        assert_eq!(
            view.resources().pattern(key),
            Some(&pattern),
            "resources must survive inspection"
        );
        assert_eq!(
            view.viewport(),
            viewport,
            "inspection must preserve the viewport"
        );
        assert_restored_selection(view, id);
        assert_history_cursors(view);
    }
    assert_redo_targets(&mut state);
}

#[rstest]
fn open_group_blocks_replay_but_retains_the_entry(square: (EngineState, ShapeId)) {
    let (mut state, _) = square;
    apply_change(&mut state, Action::SelectAll);
    apply_change(&mut state, Action::DeleteSelection);
    state
        .begin_document_history_group()
        .expect("open a fresh group");
    assert!(
        state.can_undo_document(),
        "an entry must exist behind the group lock"
    );
    assert_eq!(
        state.inspect().document_history(),
        HistoryAvailability::default(),
        "group blocks both directions"
    );
    assert!(
        state.inspect().selection_history().undo,
        "selection history must remain independent"
    );
    assert!(
        matches!(
            state.dispatch(Action::Undo),
            Err(DispatchError::History { .. })
        ),
        "group must reject undo"
    );
    state
        .end_document_history_group()
        .expect("close the empty group");
    apply_change(&mut state, Action::Undo);
}

#[rstest]
fn historical_undo_remains_available_across_a_branch(square: (EngineState, ShapeId)) {
    let (mut state, _) = square;
    for _ in 0..2 {
        apply_change(&mut state, Action::SelectAll);
        apply_change(&mut state, Action::DeleteSelection);
        apply_change(&mut state, Action::Undo);
    }
    assert_eq!(
        state.document_history_len(),
        0,
        "the current branch must have no realized entries"
    );
    apply_change(&mut state, Action::Undo);
    assert!(
        state.inspect().document().is_empty(),
        "undoing an undo must reapply the previous deletion"
    );
}
