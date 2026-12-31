//! Typed localization and fallback tests for the Phase 0 shell view.
//!
//! These tests force lookup failures through the `set_localizer` test seam and
//! verify that the typed lookup reports errors instead of silently discarding
//! them, while render-boundary helpers use their documented fallbacks.

use std::collections::HashMap;

use gpui::{Entity, TestAppContext, VisualTestContext};

use super::{super::lookup_template, setup_phase0_shell, update_shell};
use crate::{
    i18n::{Catalog, I18nError, Locale, Localizer, MessageId},
    ui::Phase0Shell,
};

/// Build a localizer whose en-GB catalogue contains only `entries`.
///
/// Keys absent from `entries` are absent from the sole catalogue, so lookups
/// for them must fail rather than fall back to the default locale.
fn localizer_with_entries(entries: &[(&str, &str)]) -> Localizer {
    let messages = entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let mut catalogs = HashMap::new();
    catalogs.insert(Locale::en_gb(), Catalog::from_messages(messages));
    Localizer::with_catalogs(catalogs, Locale::en_gb())
}

/// Build a shell whose injected localizer contains only `entries`.
///
/// Every test below depends on the shell reading the injected localizer rather
/// than the built-in catalogue, so this seam is shared rather than restated.
fn shell_with_entries<'a>(
    cx: &'a mut TestAppContext,
    entries: &[(&str, &str)],
) -> (Entity<Phase0Shell>, &'a mut VisualTestContext) {
    let localizer = localizer_with_entries(entries);
    let (view, visual_cx) = setup_phase0_shell(cx);
    update_shell(visual_cx, &view, move |shell| {
        shell.set_localizer(localizer);
    });
    (view, visual_cx)
}

/// A known key localizes through the injected catalogue.
///
/// The injected value differs from the built-in catalogue so an
/// implementation that bypasses the injected localizer fails the assertion.
#[gpui::test]
fn localize_returns_ok_for_known_key(cx: &mut TestAppContext) {
    let (view, visual_cx) = shell_with_entries(cx, &[("tool_mode.draw", "Injected Draw")]);

    let result = visual_cx.read(|app| view.read(app).localize(&MessageId::tool_mode_draw()));
    assert_eq!(
        result,
        Ok("Injected Draw".to_owned()),
        "expected the typed lookup to return the injected catalogue value"
    );
}

/// A key missing from every catalogue surfaces an explicit error.
#[gpui::test]
fn localize_returns_message_not_found_for_missing_key(cx: &mut TestAppContext) {
    let (view, visual_cx) = shell_with_entries(cx, &[]);

    let message_id = MessageId::from("missing.key");
    let result = visual_cx.read(|app| view.read(app).localize(&message_id));
    assert_eq!(
        result,
        Err(I18nError::MessageNotFound {
            message_id: "missing.key".to_owned(),
            locale: "en-gb".to_owned(),
        }),
        "expected the typed lookup to report the missing message"
    );
}

/// The render-boundary helper returns a translation when one exists.
#[gpui::test]
fn localize_or_key_returns_translation_for_known_key(cx: &mut TestAppContext) {
    let (view, visual_cx) = shell_with_entries(cx, &[("tool_mode.draw", "Injected Draw")]);

    let label = visual_cx.read(|app| view.read(app).localize_or_key(&MessageId::tool_mode_draw()));
    assert_eq!(
        label, "Injected Draw",
        "expected the helper to return the injected translation, not the key"
    );
}

/// The render-boundary helper falls back to the raw message identifier.
#[gpui::test]
fn localize_or_key_falls_back_to_message_id(cx: &mut TestAppContext) {
    let (view, visual_cx) = shell_with_entries(cx, &[]);

    let message_id = MessageId::from("missing.key");
    let label = visual_cx.read(|app| view.read(app).localize_or_key(&message_id));
    assert_eq!(
        label, "missing.key",
        "expected the fallback to return the raw message identifier"
    );
}

/// Template lookups prefer a catalogue template and otherwise use their fallback.
///
/// Both facets are one contract: the caller-supplied fallback is only a
/// fallback, so a present catalogue template must win over it.
#[gpui::test]
fn lookup_template_prefers_catalogue_then_falls_back(cx: &mut TestAppContext) {
    let (view, visual_cx) = shell_with_entries(cx, &[("tool.status.mode", "Catalogue: {tool}")]);

    let preferred = visual_cx.read(|app| {
        lookup_template(
            view.read(app),
            &MessageId::tool_status_mode(),
            "Fallback: {tool}",
        )
    });
    assert_eq!(
        preferred, "Catalogue: {tool}",
        "expected the template lookup to prefer the catalogue template"
    );

    let message_id = MessageId::from("missing.template");
    let fallback =
        visual_cx.read(|app| lookup_template(view.read(app), &message_id, "Mode: {tool}"));
    assert_eq!(
        fallback, "Mode: {tool}",
        "expected the template lookup to use its caller fallback"
    );
}

/// Building the complete chrome must route each translation to its own control.
#[gpui::test]
fn chrome_uses_injected_control_text(cx: &mut TestAppContext) {
    use crate::ui::phase0_shell::control_text::capture;

    let controls = [
        ("recent", "chrome.titlebar.recent", "Injected recent"),
        ("title", "doc.untitled", "Injected title"),
        ("zoom-in", "status.zoom_in", "Injected closer"),
        ("zoom-out", "status.zoom_out", "Injected farther"),
        ("zoom-area", "status.zoom_area", "Injected area"),
        ("snap-to-grid", "status.snap_grid", "Injected grid"),
        ("tool-select", "tool.tooltip.select", "Injected select"),
        ("tool-draw-line", "tool.tooltip.draw_path", "Injected path"),
        (
            "tool-draw-curve",
            "tool.tooltip.draw_curve",
            "Injected curve",
        ),
        (
            "tool-draw-square",
            "tool.tooltip.draw_rectangle",
            "Injected rectangle",
        ),
        (
            "tool-draw-circle",
            "tool.tooltip.draw_circle",
            "Injected circle",
        ),
        ("stroke", "style.stroke", "Injected stroke"),
        ("fill", "style.fill", "Injected fill"),
    ];
    let entries = controls.map(|(_, key, value)| (key, value));
    let (view, visual_cx) = shell_with_entries(cx, &entries);
    visual_cx.update(|window, app| {
        view.update(app, |shell, context| {
            shell.ensure_style_pickers(window, context);
            let labels = capture(|| {
                let _chrome = shell.chrome_view(false, context);
            });
            for (id, key, expected) in controls {
                assert_eq!(
                    labels.get(id).map(String::as_str),
                    Some(expected),
                    "control {id} should display the injected translation of {key}"
                );
            }
        });
    });
}

/// The initial row must show loading text before colour picker creation.
#[gpui::test]
fn style_row_uses_injected_placeholders(cx: &mut TestAppContext) {
    use crate::ui::phase0_shell::control_text::capture;

    let entries = [
        ("style.stroke_loading", "Preparing outline"),
        ("style.fill_loading", "Preparing interior"),
    ];
    let (view, visual_cx) = shell_with_entries(cx, &entries);
    visual_cx.update(|_window, app| {
        view.update(app, |shell, _context| {
            shell.stroke_picker = None;
            shell.fill_picker = None;
            let labels = capture(|| {
                let _row = shell.style_picker_row();
            });
            assert_eq!(
                labels.get("stroke").map(String::as_str),
                Some("Preparing outline"),
                "the missing stroke picker should display its loading message"
            );
            assert_eq!(
                labels.get("fill").map(String::as_str),
                Some("Preparing interior"),
                "the missing fill picker should display its loading message"
            );
        });
    });
}
