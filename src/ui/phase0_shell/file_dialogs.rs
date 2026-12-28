//! Phase 0 native file dialog wiring.
//!
//! Phase 0 uses GPUI’s platform prompts for selecting paths, because they are
//! "ready-made" and can be exercised in headless `#[gpui::test]` tests.
//!
//! Note: GPUI 0.2.2’s test platform does not implement `prompt_for_paths`. For
//! the “Open…” test we route selection through `prompt_for_new_path` instead,
//! which allows us to test the rest of the pipeline (action dispatch, async
//! wiring, file read, parse, and state update).

use std::path::{Path, PathBuf};

use futures::channel::oneshot;
use gpui::{AsyncWindowContext, Context, PathPromptOptions, WeakEntity, Window};

use super::{
    super::phase0_support::{SaveIntent, load_document_from_path, save_document_to_path},
    Phase0Shell,
};
use crate::model::{FileError, FileOutcome, OpenDocument};

/// Channel that yields the path chosen by a save prompt.
type SavePathPromptReceiver = oneshot::Receiver<gpui::Result<Option<PathBuf>>>;
/// Channel that yields the paths chosen by an open prompt.
type OpenPathsPromptReceiver = oneshot::Receiver<gpui::Result<Option<Vec<PathBuf>>>>;
/// Channel that yields a single path from the test-only new-path prompt.
#[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
type OpenPathPromptReceiver = SavePathPromptReceiver;

/// Pending open prompt, whose shape depends on the active prompt mode.
enum OpenPromptReceiver {
    /// Pending multi-path picker used by the native prompt.
    Paths(OpenPathsPromptReceiver),
    /// Pending new-path prompt used by the test-only mode.
    #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
    NewPath(OpenPathPromptReceiver),
}

/// Strategy used to prompt for a document to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpenPromptMode {
    /// Use the platform file picker for selecting existing paths.
    ///
    /// This is the desired behaviour for real runs of the application.
    Native,
    /// In tests, prompt for a single path using the “new path” prompt.
    ///
    /// GPUI 0.2.2's test platform does not implement `prompt_for_paths`, so
    /// this mode lets us cover the rest of the open pipeline (action dispatch,
    /// async wiring, file read, parse, and state update).
    #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
    TestNewPath,
}

impl OpenPromptMode {
    /// Issue the prompt for this mode and return its pending receiver.
    fn prompt(self, cx: &mut Context<Phase0Shell>) -> OpenPromptReceiver {
        match self {
            Self::Native => OpenPromptReceiver::Paths(cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Open SVG".into()),
            })),
            #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
            Self::TestNewPath => {
                OpenPromptReceiver::NewPath(cx.prompt_for_new_path(Path::new("."), None))
            }
        }
    }
}

/// Show an open prompt and load the chosen document once the user responds.
pub(super) fn request_open(
    mode: OpenPromptMode,
    window: &mut Window,
    cx: &mut Context<Phase0Shell>,
) {
    let rx = mode.prompt(cx);

    cx.spawn_in(
        window,
        move |this: WeakEntity<Phase0Shell>, async_window_cx: &mut AsyncWindowContext| {
            let async_cx = async_window_cx.clone();
            apply_open_prompt(this, async_cx, rx)
        },
    )
    .detach();
}

/// Show a save prompt for the metadata-preserving SVG export.
pub(super) fn request_save(window: &mut Window, cx: &mut Context<Phase0Shell>) {
    request_save_for_intent(window, cx, SaveIntent::PreserveMetadata);
}

/// Show a save prompt for the web-ready SVG export.
pub(super) fn request_web_ready_export(window: &mut Window, cx: &mut Context<Phase0Shell>) {
    request_save_for_intent(window, cx, SaveIntent::WebReady);
}

/// Prompt for a destination path and start the export for `intent`.
fn request_save_for_intent(window: &mut Window, cx: &mut Context<Phase0Shell>, intent: SaveIntent) {
    // Use a trivial initial directory for Phase 0. Once we have document state,
    // this can be "current document directory" or similar.
    let rx = cx.prompt_for_new_path(Path::new("."), Some(intent.suggested_name()));

    cx.spawn_in(
        window,
        move |this: WeakEntity<Phase0Shell>, async_window_cx: &mut AsyncWindowContext| {
            let async_cx = async_window_cx.clone();
            apply_save_path(this, async_cx, rx, intent)
        },
    )
    .detach();
}

/// Preserve explicit cancellation while keeping platform errors and paths private.
async fn receive_choice<T>(
    rx: oneshot::Receiver<gpui::Result<Option<T>>>,
) -> Result<Option<T>, FileError> {
    rx.await
        .map_err(|_| FileError::Prompt)?
        .map_err(|_| FileError::Prompt)
}

/// Await an open prompt and return the first chosen path, if any.
async fn receive_open_path(receiver: OpenPromptReceiver) -> Result<Option<PathBuf>, FileError> {
    match receiver {
        OpenPromptReceiver::Paths(paths_rx) => Ok(receive_choice(paths_rx)
            .await?
            .and_then(|paths| paths.into_iter().next())),
        #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
        OpenPromptReceiver::NewPath(path_rx) => receive_choice(path_rx).await,
    }
}

/// Export the document to the chosen path and record the outcome on the shell.
async fn apply_save_path(
    this: WeakEntity<Phase0Shell>,
    mut cx: AsyncWindowContext,
    rx: SavePathPromptReceiver,
    intent: SaveIntent,
) {
    let choice = receive_choice(rx).await;
    let _update_result = this.update(&mut cx, move |view, view_cx| {
        let destination = choice.as_ref().map(Option::as_deref).map_err(Clone::clone);
        let result = view.state.save_with(destination, |path, drawing| {
            save_document_to_path(path, drawing, intent)
        });
        match result {
            Ok(FileOutcome::Cancelled) => return,
            Ok(FileOutcome::Completed) => {
                if let Ok(path) = choice {
                    view.last_saved_path = path;
                }
                view.last_save_error = None;
            }
            Err(error) => view.last_save_error = Some(error.to_string()),
        }
        view_cx.notify();
    });
}

/// Feed the decoded drawing or failure back through the same editor boundary.
async fn apply_open_prompt(
    this: WeakEntity<Phase0Shell>,
    mut cx: AsyncWindowContext,
    rx: OpenPromptReceiver,
) {
    let choice = receive_open_path(rx).await;
    let loaded = choice
        .as_ref()
        .map(Option::as_deref)
        .map_err(Clone::clone)
        .and_then(|path| path.map(load_document_from_path).transpose());
    let _update_result = this.update(&mut cx, move |view, view_cx| {
        match view.complete_open(loaded) {
            Ok(FileOutcome::Cancelled) => return,
            Ok(FileOutcome::Completed) => {
                if let Ok(path) = choice {
                    view.last_opened_path = path;
                }
            }
            Err(_) => {}
        }
        view_cx.notify();
    });
}

impl Phase0Shell {
    /// Apply a host result and synchronize presentation before the caller repaints.
    ///
    /// For example, `shell.complete_open(Ok(None))` returns
    /// `Ok(FileOutcome::Cancelled)` without clearing the current hover.
    ///
    /// # Errors
    ///
    /// Returns the editor's failure after recording its diagnostic for display.
    pub fn complete_open(
        &mut self,
        result: Result<Option<OpenDocument>, FileError>,
    ) -> Result<FileOutcome, FileError> {
        let outcome = self.state.complete_open(result);
        match &outcome {
            Ok(FileOutcome::Completed) => {
                self.clear_hover();
                self.last_history_error = None;
                self.last_history_error_typed = None;
                self.last_opened_path = None;
                self.last_open_error = None;
            }
            Ok(FileOutcome::Cancelled) => {}
            Err(error) => self.last_open_error = Some(error.to_string()),
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    //! Platform prompt failures must remain distinguishable from cancellation.

    use futures::{channel::oneshot, executor::block_on};
    use rstest::rstest;

    use super::{FileError, receive_choice};

    #[rstest]
    fn dismissing_the_prompt_is_not_a_broken_channel() {
        let (sender, receiver) = oneshot::channel();
        sender.send(Ok(None::<()>)).expect("live receiver");
        assert_eq!(
            block_on(receive_choice(receiver)),
            Ok(None),
            "user dismissed prompt"
        );

        let (broken, abandoned) = oneshot::channel();
        drop(broken);
        assert_eq!(
            block_on(receive_choice::<()>(abandoned)),
            Err(FileError::Prompt),
            "lost receiver response must be reported"
        );
    }
}
