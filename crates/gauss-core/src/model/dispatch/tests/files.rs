//! Exercise file results against populated editor histories without any I/O.

use rstest::{fixture, rstest};

use super::{apply_change, square};
use crate::model::{
    Action,
    EngineState,
    FileError,
    FileOutcome,
    HistoryAvailability,
    OpenDocument,
    PatternResource,
    SelItem,
    ShapeId,
    Vec2,
};

/// Leave two live redo targets and a non-empty selection that a reset would lose.
#[fixture]
fn edited(square: (EngineState, ShapeId)) -> (EngineState, ShapeId) {
    let (mut state, id) = square;
    state.gauss_metadata_block = Some("original".to_owned());
    state.viewport.pan = Vec2::new(4.0, 7.0);
    for action in [
        Action::SelectAll,
        Action::DeleteSelection,
        Action::Undo,
        Action::SelectionUndo,
    ] {
        apply_change(&mut state, action);
    }
    (state, id)
}

/// Replay stored entries to detect lost content even when counts agree.
fn assert_preserved(state: &mut EngineState, id: ShapeId) {
    let view = state.inspect();
    assert!(view.geometry(id).is_some(), "open lost the previous shape");
    assert!(
        view.selection().contains(&SelItem::Shape(id)),
        "selection was cleared"
    );
    assert_eq!(
        view.viewport().pan,
        Vec2::new(4.0, 7.0),
        "viewport was reset"
    );
    assert_eq!(
        state.gauss_metadata_block.as_deref(),
        Some("original"),
        "lost metadata"
    );
    apply_change(state, Action::SelectionRedo);
    assert!(
        state.selection.is_empty(),
        "selection redo should clear the target"
    );
    apply_change(state, Action::Redo);
    assert!(
        state.document.is_empty(),
        "redo should delete the original shape"
    );
}

#[rstest]
#[case::cancel(None)]
#[case::prompt(Some(FileError::Prompt))]
#[case::read(Some(FileError::Read("unavailable".to_owned())))]
#[case::decode(Some(FileError::Decode("invalid".to_owned())))]
fn unsuccessful_open_preserves_the_session(
    edited: (EngineState, ShapeId),
    #[case] failure: Option<FileError>,
) {
    let (mut state, id) = edited;
    let input = failure.clone().map_or(Ok(None), Err);
    let expected = failure.map_or(Ok(FileOutcome::Cancelled), Err);
    assert_eq!(state.complete_open(input), expected, "wrong open outcome");
    assert_preserved(&mut state, id);
}

#[rstest]
#[case::cancel(Ok(None), Ok(FileOutcome::Cancelled))]
#[case::prompt(Err(FileError::Prompt), Err(FileError::Prompt))]
fn no_destination_skips_the_writer(
    edited: (EngineState, ShapeId),
    #[case] target: Result<Option<()>, FileError>,
    #[case] expected: Result<FileOutcome, FileError>,
) {
    let (mut state, id) = edited;
    let mut wrote = false;
    let result = state.save_with(target, |(), _| {
        wrote = true;
        Ok(())
    });
    assert_eq!(result, expected, "wrong save outcome");
    assert!(!wrote, "a missing destination cannot accept a write");
    assert_preserved(&mut state, id);
}

#[rstest]
#[case::encode(FileError::Encode("bad paint".to_owned()))]
#[case::write(FileError::Write("full".to_owned()))]
fn rejected_save_preserves_the_session(edited: (EngineState, ShapeId), #[case] failure: FileError) {
    let (mut state, id) = edited;
    let result = state.save_with(Ok(Some(())), |(), _| Err(failure.clone()));
    assert_eq!(result, Err(failure), "writer failure must propagate");
    assert_preserved(&mut state, id);
}

#[rstest]
fn round_trip_replaces_persistent_data_and_resets_history(edited: (EngineState, ShapeId)) {
    let (mut state, id) = edited;
    let mut source = EngineState::new();
    source.gauss_metadata_block = Some("replacement".to_owned());
    let _pattern = source
        .resources
        .insert_pattern(PatternResource::new("dots", "<circle/>"));
    let mut stored = None;
    let saved = source.save_with(Ok(Some(&mut stored)), |slot, drawing| {
        *slot = Some(OpenDocument {
            document: drawing.document.clone(),
            resources: drawing.resources.clone(),
            gauss_metadata_block: drawing.gauss_metadata_block.map(str::to_owned),
        });
        Ok(())
    });
    assert_eq!(
        saved,
        Ok(FileOutcome::Completed),
        "expected a confirmed save"
    );
    assert_eq!(
        state.complete_open(Ok(stored)),
        Ok(FileOutcome::Completed),
        "expected a replacement"
    );
    let view = state.inspect();
    assert!(view.geometry(id).is_none(), "old shape survived open");
    assert!(view.selection().is_empty(), "old selection survived open");
    assert_eq!(
        view.document_history(),
        HistoryAvailability::default(),
        "old document history survived open"
    );
    assert_eq!(
        view.selection_history(),
        HistoryAvailability::default(),
        "old selection history survived open"
    );
    assert_eq!(
        state.gauss_metadata_block, source.gauss_metadata_block,
        "wrong metadata"
    );
    assert_eq!(
        view.resources(),
        &source.resources,
        "wrong shared resources"
    );
}
