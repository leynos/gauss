//! An oversized second file must not replace a live editing session.

use std::path::PathBuf;

use gauss::{
    model::{Command, Document, ResourceStore, SelItem, Selection, ShapeMovement, Vec2},
    svg::{
        import::{ImportUnit, SvgImportError},
        source::MAX_SOURCE_BYTES,
    },
    ui::Phase0Shell,
};
use gpui::TestAppContext;
use rstest_bdd_macros::{then, when};
use test_support::{TestSupportError, TestSupportResult};

use super::{TempSvgFile, shell, with_state};

#[derive(Debug, PartialEq)]
pub(super) struct Snapshot {
    document: Document,
    resources: ResourceStore,
    metadata: Option<String>,
    selection: Selection,
    history: usize,
    opened: Option<PathBuf>,
}

fn capture(view: &Phase0Shell) -> Snapshot {
    Snapshot {
        document: view.document().clone(),
        resources: view.resources().clone(),
        metadata: view.gauss_metadata_block().map(str::to_owned),
        selection: view.selection().clone(),
        history: view.document_history_len_for_tests(),
        opened: view.last_opened_path().map(std::path::Path::to_path_buf),
    }
}

fn edit(view: &mut Phase0Shell) -> TestSupportResult<Snapshot> {
    let shape_id = view
        .document()
        .shape_id_at(0)
        .ok_or_else(|| TestSupportError::expectation("expected a loaded shape"))?;
    let mut selection = Selection::empty();
    selection.toggle(SelItem::Shape(shape_id));
    view.replace_selection_for_tests(selection);
    view.set_gauss_metadata_block_for_tests(Some("<gauss:edit/>".to_owned()));
    view.apply_command_for_tests(Command::MoveShapes {
        movements: vec![ShapeMovement {
            shape_id,
            delta: Vec2::new(1.0, 0.0),
        }],
    })
    .map_err(|error| TestSupportError::expectation(format!("failed to edit: {error}")))?;
    let snapshot = capture(view);
    if snapshot.opened.is_none() {
        return Err(TestSupportError::expectation(
            "expected the original file path",
        ));
    }
    if snapshot.history == 0 || snapshot.selection.is_empty() {
        return Err(TestSupportError::expectation(
            "expected an edit in history and a non-empty selection",
        ));
    }
    Ok(snapshot)
}

#[when("the drawing is edited and a different oversized SVG is prepared")]
fn prepare_excess(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    prepare_rejection(cx, &format!("<svg/>{}", " ".repeat(MAX_SOURCE_BYTES)))
}

#[when("the drawing is edited and a different SVG exceeds opaque storage")]
fn prepare_opaque_excess(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    let content = "x".repeat(MAX_SOURCE_BYTES.saturating_sub(64));
    let source = format!("<svg><metadata>{content}</metadata></svg>");
    gauss::svg::source::check_source_size(source.len()).map_err(|error| {
        TestSupportError::expectation(format!("fixture must fit the byte limit: {error}"))
    })?;
    prepare_rejection(cx, &source)
}

fn prepare_rejection(cx: &mut TestAppContext, source: &str) -> TestSupportResult<()> {
    let snapshot = shell()?.with_visual_cx(cx, |visual, entity| {
        entity.update(visual, |view, _cx| edit(view))
    })?;
    let file = TempSvgFile::create("gauss-excess-open")?;
    file.write(source)?;
    super::cleanup_temp_svg()?;
    with_state(|state| {
        state.before_rejection = Some(snapshot);
        state.temp_svg = Some(file);
    });
    Ok(())
}

#[then("the byte limit error leaves the previous editing session intact")]
fn verify_rejection(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    verify_preservation(cx, &SvgImportError::SourceTooLarge)
}

#[then("the opaque storage error leaves the previous editing session intact")]
fn verify_opaque_rejection(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    verify_preservation(cx, &SvgImportError::LimitExceeded(ImportUnit::OpaqueBytes))
}

fn verify_preservation(cx: &TestAppContext, error: &SvgImportError) -> TestSupportResult<()> {
    let handles = shell()?;
    let actual = cx.read(|app| capture(handles.entity.read(app)));
    let expected = with_state(|state| state.before_rejection.take());
    if Some(actual) != expected {
        return Err(TestSupportError::expectation(
            "failed open changed the editing session",
        ));
    }
    if super::open_error(cx)? != Some(error.to_string()) {
        return Err(TestSupportError::expectation(format!(
            "expected rejection for {error}"
        )));
    }
    Ok(())
}
