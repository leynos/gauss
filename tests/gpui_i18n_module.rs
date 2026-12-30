//! GPUI behavioural scenarios for localized Phase 0 shell status text.

#[path = "common/gpui_i18n_module.rs"]
mod common;

use std::{cell::RefCell, collections::HashMap};

use common::{init_test_app, make_test_catalog, test_french_catalog};
use gauss::{
    i18n::{Catalog, Locale, Localizer},
    model::ToolMode,
    ui::phase0_shell::Phase0Shell,
};
use gpui::{Entity, TestAppContext};
use rstest::fixture;
use rstest_bdd_macros::{given, scenario, then, when};
use serial_test::serial;
use test_support::TestSupportError;

#[derive(Default)]
struct ScenarioState {
    shell: Option<Entity<Phase0Shell>>,
    /// Address of the harness-injected context recorded by the Given step so
    /// direct shared-context steps can prove they observe the same instance.
    context_pointer: Option<usize>,
}

// The shell entity is shared across Given/When/Then steps through this
// `thread_local!` cell rather than an rstest fixture. This is the sanctioned
// v0.6 interim "stateful GPUI" pattern, not incidental global state: a step
// that borrows the harness-provided `&mut TestAppContext` cannot also take a
// second fixture parameter for the shared state, because the generated wrapper
// would hold a `borrow_ref`/`borrow_mut` pair on the same `StepContext` and
// rustc rejects it (E0502) — reshaping the fixture to `&T` with interior
// mutability does not help, since the conflict is on the `StepContext` handle,
// not the fixture value. See docs/rstest-bdd-users-guide.md ("stateful GPUI
// scenarios") and the identical pattern in tests/gpui_draw_undo_bdd.rs. The
// thread-local shape is retired by the rstest-bdd v0.7.0 redesign. Each such
// scenario is `#[serial]` and resets on both sides (before assigning fresh
// handles and via a `Drop` guard after the scenario).
thread_local! {
    static SCENARIO_STATE: RefCell<ScenarioState> = RefCell::new(ScenarioState::default());
}

fn with_state<R>(f: impl FnOnce(&mut ScenarioState) -> R) -> R {
    SCENARIO_STATE.with(|cell| f(&mut cell.borrow_mut()))
}

fn reset_state() { with_state(|state| *state = ScenarioState::default()); }

struct ScenarioStateCleanup;

impl Drop for ScenarioStateCleanup {
    fn drop(&mut self) { reset_state(); }
}

#[fixture]
fn scenario_state_cleanup() -> ScenarioStateCleanup {
    reset_state();
    ScenarioStateCleanup
}

/// Builds the bilingual localizer shape shared by these scenarios: a French and
/// an English catalogue with en-GB as the default (and therefore fallback)
/// locale. Keeping the default locale in one place avoids repeating it per
/// helper.
fn build_localizer(french: Catalog, english: Catalog) -> Localizer {
    let catalogs = HashMap::from([(Locale::fr_fr(), french), (Locale::en_gb(), english)]);
    Localizer::with_catalogs(catalogs, Locale::en_gb())
}

fn setup_localizer() -> Localizer {
    build_localizer(test_french_catalog(), Catalog::default_en_gb())
}

fn partial_french_localizer() -> Localizer {
    // The French catalogue is deliberately incomplete: only `tool_mode.draw` is
    // present, so every other key must fall back to en-GB. The en-GB catalogue
    // uses a distinctive `edge_mode.line` marker so the fallback path is
    // observable in the mode status.
    let partial_fr_catalog = make_test_catalog(&[("tool_mode.draw", "Dessiner")]);
    let en_catalog = make_test_catalog(&[
        ("tool_mode.draw", "Draw"),
        ("tool_mode.manipulate", "Manipulate"),
        ("edge_mode.line", "Line via en-GB catalogue"),
        ("edge_mode.bezier_auto", "Bezier (auto)"),
        ("tool.status.mode_with_edge", "Mode: {tool} ({edge})"),
        ("tool.status.mode", "Mode: {tool}"),
    ]);
    build_localizer(partial_fr_catalog, en_catalog)
}

fn assign_shell(cx: &mut TestAppContext, localizer: Localizer, locale: Locale) {
    reset_state();
    let context_pointer = std::ptr::from_ref(&*cx) as usize;
    init_test_app(cx);
    let (shell, _visual_cx) = cx.add_window_view(|_window, view_cx| {
        let mut shell_instance = Phase0Shell::new(view_cx);
        shell_instance.set_localizer(localizer);
        shell_instance.set_locale(locale);
        shell_instance
    });
    with_state(|state| {
        state.shell = Some(shell);
        state.context_pointer = Some(context_pointer);
    });
}

fn current_shell() -> Result<Entity<Phase0Shell>, TestSupportError> {
    with_state(|state| state.shell.clone()).ok_or_else(|| {
        TestSupportError::missing(
            "Phase 0 shell",
            "a Given step must assign the shell before it is used",
        )
    })
}

fn status_line(cx: &TestAppContext) -> Result<String, TestSupportError> {
    let shell_entity = current_shell()?;
    Ok(shell_entity.read_with(cx, |shell, _cx| shell.mode_status_line_for_tests()))
}

/// Read the shell through a shared `TestAppContext` reference and prove the
/// harness injected the same context instance as the mutable Given step.
fn assert_shared_harness_context(cx: &TestAppContext) -> Result<(), TestSupportError> {
    let recorded = with_state(|state| state.context_pointer).ok_or_else(|| {
        TestSupportError::missing(
            "harness context pointer",
            "a Given step must record the context before a shared-context step",
        )
    })?;
    let actual = std::ptr::from_ref(cx) as usize;
    if actual != recorded {
        return Err(TestSupportError::expectation(format!(
            "expected shared harness context {recorded:#x}, got {actual:#x}"
        )));
    }
    let status = status_line(cx)?;
    if !status.contains("Mode:") {
        return Err(TestSupportError::expectation(format!(
            "expected shared context to read the shell status, got: {status}"
        )));
    }
    Ok(())
}

#[given("a fresh Phase 0 shell using the default English catalogue")]
fn default_english_shell(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    assign_shell(cx, Localizer::new(), Locale::en_gb());
    current_shell()?;
    Ok(())
}

#[given("a fresh Phase 0 shell using the test French catalogue")]
fn test_french_shell(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    assign_shell(cx, setup_localizer(), Locale::fr_fr());
    current_shell()?;
    Ok(())
}

#[given("a fresh Phase 0 shell with English and French catalogues")]
fn bilingual_shell(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    assign_shell(cx, setup_localizer(), Locale::en_gb());
    current_shell()?;
    Ok(())
}

#[given("a fresh Phase 0 shell with a partial French catalogue")]
fn partial_french_shell(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    assign_shell(cx, partial_french_localizer(), Locale::fr_fr());
    current_shell()?;
    Ok(())
}

#[when("the shell locale is switched to French")]
fn switch_locale_to_french(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    current_shell()?.update(cx, |shell, _cx| shell.set_locale(Locale::fr_fr()));
    Ok(())
}

#[when("the shell tool mode is changed to manipulate")]
fn switch_to_manipulate(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    current_shell()?.update(cx, |shell, _cx| {
        shell.set_tool_mode_for_tests(ToolMode::Manipulate);
    });
    Ok(())
}

fn status_contains(
    cx: &TestAppContext,
    expected: &str,
    description: &str,
) -> Result<(), TestSupportError> {
    let status = status_line(cx)?;
    if status.contains(expected) {
        return Ok(());
    }
    Err(TestSupportError::expectation(format!(
        "expected {description} '{expected}' in mode status, got: {status}"
    )))
}

#[then("the mode status shows the tool label {label}")]
fn mode_status_shows_tool_label(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
    label: String,
) -> Result<(), TestSupportError> {
    status_contains(cx, &label, "tool label")
}

#[then("the mode status shows the edge label {label}")]
fn mode_status_shows_edge_label(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
    label: String,
) -> Result<(), TestSupportError> {
    status_contains(cx, &label, "edge label")
}

#[then("the mode status shows the fallback edge label")]
fn mode_status_shows_fallback_edge_label(
    #[from(rstest_bdd_harness_context)] cx: &mut TestAppContext,
) -> Result<(), TestSupportError> {
    status_contains(cx, "Line via en-GB catalogue", "fallback edge label")
}

#[then("the mode status omits the edge mode")]
fn mode_status_omits_edge_mode(
    #[from(rstest_bdd_harness_context)] cx: &TestAppContext,
) -> Result<(), TestSupportError> {
    assert_shared_harness_context(cx)?;
    let status = status_line(cx)?;
    // Manipulate mode renders the tool-only template with no edge fragment.
    // Assert the whole status so any spurious edge suffix is rejected in either
    // locale (e.g. "Mode: Manipuler (Line)" or "(Ligne)"), not just the French
    // edge label. The French catalogue localizes the tool label to "Manipuler"
    // and falls back to the en-GB "Mode: {tool}" status template.
    let expected = "Mode: Manipuler";
    if status == expected {
        return Ok(());
    }
    Err(TestSupportError::expectation(format!(
        "expected manipulate mode status '{expected}' with no edge fragment, got: {status}"
    )))
}

#[scenario(
    path = "tests/features/gpui_i18n_status.feature",
    name = "Default English catalogue localizes the mode status",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn default_english_catalogue(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}

#[scenario(
    path = "tests/features/gpui_i18n_status.feature",
    name = "Injected French catalogue localizes the mode status",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn injected_french_catalogue(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}

#[scenario(
    path = "tests/features/gpui_i18n_status.feature",
    name = "Switching locale updates the mode status",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn switching_locale(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}

#[scenario(
    path = "tests/features/gpui_i18n_status.feature",
    name = "Missing French message falls back to the default locale",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn missing_french_message(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}

#[scenario(
    path = "tests/features/gpui_i18n_status.feature",
    name = "Manipulate mode omits the edge mode from the status",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn manipulate_mode_status(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}

#[cfg(test)]
mod tests {
    //! Runtime controls for failed-scenario cleanup and context isolation.

    use std::panic::{AssertUnwindSafe, catch_unwind};

    use rstest_bdd_harness_gpui::{
        GpuiHarness,
        HarnessAdapter,
        ScenarioMetadata,
        ScenarioRunRequest,
        ScenarioRunner,
    };

    use super::*;

    /// Deliberate panic text, matched so a setup assertion failure cannot be
    /// mistaken for the scenario failure this control is meant to create.
    const DELIBERATE_PANIC: &str = "intentional GPUI scenario panic for cleanup qualification";
    const FEATURE: &str = "tests/features/gpui_i18n_status.feature";

    fn metadata() -> ScenarioMetadata {
        ScenarioMetadata::new(FEATURE, "Failed scenario cleanup control", 1, Vec::new())
    }

    /// Run a scenario that creates a shell, proves the shared context helper
    /// reads it, and then panics deliberately after setup has succeeded.
    fn run_panicking_scenario() -> std::thread::Result<bool> {
        let runner = ScenarioRunner::new(|mut cx: TestAppContext| {
            let _cleanup = scenario_state_cleanup();
            assign_shell(&mut cx, Localizer::new(), Locale::en_gb());
            assert!(
                cx.windows().len() == 1,
                "Given step creates one shell window"
            );
            assert!(
                assert_shared_harness_context(&cx).is_ok(),
                "shared context reads the shell status"
            );
            panic!("{DELIBERATE_PANIC}");
        });
        let failing = ScenarioRunRequest::new(metadata(), runner);
        catch_unwind(AssertUnwindSafe(|| {
            GpuiHarness::new()
                .run(failing)
                .expect("the failing scenario should stop at its panic")
        }))
    }

    fn assert_deliberate_panic(payload: &(dyn std::any::Any + Send)) {
        let panic_message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&'static str>().copied());
        assert!(
            panic_message.is_some_and(|message| message.contains(DELIBERATE_PANIC)),
            "the failure must be the deliberate panic, got: {panic_message:?}"
        );
    }

    /// A scenario that panics must drop its cleanup guard, and the next
    /// scenario must receive a fresh GPUI context with no leaked windows.
    #[test]
    #[serial]
    fn failed_gpui_scenario_cleans_up_and_next_is_isolated() {
        let failure = run_panicking_scenario();
        let payload = failure.expect_err("the failing GPUI scenario must propagate its panic");
        assert_deliberate_panic(&*payload);
        assert!(
            with_state(|state| state.shell.is_none()),
            "cleanup clears the shell after a panic"
        );
        assert!(
            with_state(|state| state.context_pointer.is_none()),
            "cleanup clears the recorded context after a panic"
        );

        let next = ScenarioRunRequest::new(
            metadata(),
            ScenarioRunner::new(|mut cx: TestAppContext| {
                assert!(
                    with_state(|state| state.shell.is_none()),
                    "new scenario state is reset"
                );
                assert!(cx.windows().is_empty(), "new scenario has a fresh context");
                let _cleanup = scenario_state_cleanup();
                assign_shell(&mut cx, Localizer::new(), Locale::en_gb());
                status_line(&cx)
                    .expect("the fresh scenario should read the shell status")
                    .contains("Draw")
            }),
        );
        let isolated = GpuiHarness::new()
            .run(next)
            .expect("the follow-up GPUI scenario should run");
        assert!(isolated, "follow-up observes the default English status");
        assert!(
            with_state(|state| state.shell.is_none()),
            "cleanup clears the shell after success"
        );
    }
}
