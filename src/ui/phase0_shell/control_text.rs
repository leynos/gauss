//! Observe text at GPUI widget construction, before opaque elements erase it.
//!
//! Only the synchronous build inside a capture records values. In particular,
//! automatic window updates during test setup cannot satisfy an assertion.

use std::{cell::RefCell, collections::BTreeMap};

/// The control identifier distinguishes swapped translations from missing ones.
type Labels = BTreeMap<&'static str, String>;

thread_local! {
    static CAPTURE: RefCell<Option<Labels>> = const { RefCell::new(None) };
}

/// Observe the same text that the builder hands to its child, picker or tooltip.
pub(super) fn record(id: &'static str, text: &str) {
    CAPTURE.with_borrow_mut(|slot| {
        if let Some(labels) = slot {
            labels.insert(id, text.to_owned());
        }
    });
}

/// Clear the observer even if construction unwinds on a reused test thread.
struct Reset;

impl Drop for Reset {
    fn drop(&mut self) { CAPTURE.set(None); }
}

/// Collect one synchronous construction pass without driving the event loop.
pub(super) fn capture(build: impl FnOnce()) -> Labels {
    let _reset = Reset;
    CAPTURE.set(Some(Labels::new()));
    build();
    CAPTURE.take().unwrap_or_default()
}
