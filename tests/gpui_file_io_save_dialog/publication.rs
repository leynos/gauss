//! Observe native save, cancellation and admission failure at a real destination.

use gauss::svg::import::import_svg_with_resources;
use gpui::TestAppContext;
use rstest_bdd_macros::{then, when};
use test_support::{TestSupportError, TestSupportResult};

use super::{TempSvgFile, require_save_error, saved_contents, shell};

#[then("the save error reports excess source bytes")]
fn excess_source_error(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    require_save_error(cx, "SVG source exceeds")
}

#[then("the saved drawing reopens with its original geometry")]
fn reopen(#[from(rstest_bdd_harness_context)] cx: &mut TestAppContext) -> TestSupportResult<()> {
    let reopened = import_svg_with_resources(&saved_contents()?).map_err(|error| {
        TestSupportError::expectation(format!("failed to reopen save: {error}"))
    })?;
    let handles = shell()?;
    let same = cx.read(|app| {
        let view = handles.entity.read(app);
        !view.document().is_empty()
            && reopened
                .document
                .iter_in_draw_order()
                .eq(view.document().iter_in_draw_order())
            && &reopened.resources == view.resources()
            && reopened.gauss_metadata_block.is_none()
    });
    if !same {
        return Err(TestSupportError::expectation(
            "native save changed the drawing",
        ));
    }
    Ok(())
}

#[when("the drawing gains too much metadata to reopen")]
fn extend_metadata(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    shell()?.with_visual_cx(cx, |visual, entity| {
        entity.update(visual, |view, _cx| {
            view.set_gauss_metadata_block_for_tests(Some("x".repeat(4 * 1024 * 1024 + 1)));
        });
        Ok(())
    })
}

#[when("the save prompt is cancelled")]
fn cancel(#[from(rstest_bdd_harness_context)] cx: &mut TestAppContext) {
    cx.simulate_new_path_selection(|_| None);
    cx.run_until_parked();
}

#[when("an existing second destination is selected")]
fn refuse_overwrite(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    let target = TempSvgFile::create("gauss-existing-drawing")?;
    let original = "<svg><metadata>original</metadata></svg>";
    target.write(original)?;
    cx.simulate_new_path_selection(|_| Some(target.path().as_std_path().to_path_buf()));
    cx.run_until_parked();
    if target.read_to_string()? != original {
        return Err(TestSupportError::expectation(
            "failed save replaced the destination",
        ));
    }
    target.cleanup()
}

#[then("the save error reports the opaque content limit")]
fn rejected_metadata(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> TestSupportResult<()> {
    require_save_error(cx, "opaque bytes")?;
    let handles = shell()?;
    let retained = cx.read(|app| {
        handles
            .entity
            .read(app)
            .gauss_metadata_block()
            .map(str::len)
    });
    if retained != Some(4 * 1024 * 1024 + 1) {
        return Err(TestSupportError::expectation(
            "failed save discarded unsaved metadata",
        ));
    }
    Ok(())
}
