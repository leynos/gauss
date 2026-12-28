//! Exchange decoded drawings and file results with host adapters.
//! File names, codecs and operating-system handles stay in the host.

use super::{Document, EngineState, ResourceStore};

/// A complete drawing ready to replace the current session.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenDocument {
    /// Shapes in draw order.
    pub document: Document,
    /// Shared resources referenced by the drawing.
    pub resources: ResourceStore,
    /// Opaque Gauss metadata retained for native round trips.
    pub gauss_metadata_block: Option<String>,
}

/// Persistent fields borrowed together for a single save or export.
#[derive(Clone, Copy, Debug)]
pub struct SaveDocument<'a> {
    /// Shapes in draw order.
    pub document: &'a Document,
    /// Shared resources referenced by the drawing.
    pub resources: &'a ResourceStore,
    /// Opaque Gauss metadata, omitted by web-ready exports.
    pub gauss_metadata_block: Option<&'a str>,
}

/// A cancelled prompt is distinct from a successful read or write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOutcome {
    /// The editor installed the drawing or the writer confirmed success.
    Completed,
    /// The host returned no selection.
    Cancelled,
}

/// Failure stage and host diagnostic. Adapters keep private paths out of messages.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// The platform failed to return a choice.
    #[error("file prompt failed")]
    Prompt,
    /// The source could not be read.
    #[error("{0}")]
    Read(String),
    /// The input did not decode to a complete drawing.
    #[error("{0}")]
    Decode(String),
    /// The drawing could not be serialized.
    #[error("{0}")]
    Encode(String),
    /// The destination rejected the write.
    #[error("{0}")]
    Write(String),
}

impl EngineState {
    /// Apply a host's open result. Only a complete drawing resets both histories.
    ///
    /// # Errors
    ///
    /// Propagates prompt, read and decode failures without changing the session.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{EngineState, FileOutcome};
    /// let mut state = EngineState::new();
    /// assert_eq!(
    ///     state.complete_open(Ok(None)),
    ///     Ok(FileOutcome::Cancelled),
    ///     "no file was chosen"
    /// );
    /// ```
    pub fn complete_open(
        &mut self,
        result: Result<Option<OpenDocument>, FileError>,
    ) -> Result<FileOutcome, FileError> {
        let Some(drawing) = result? else {
            return Ok(FileOutcome::Cancelled);
        };
        self.open_document(
            drawing.document,
            drawing.resources,
            drawing.gauss_metadata_block,
        );
        Ok(FileOutcome::Completed)
    }

    /// Give a selected destination and current drawing to the host exactly once.
    /// No writer runs on cancellation or prompt failure.
    ///
    /// # Errors
    ///
    /// Propagates destination, encoding and write failures. The host owns any
    /// recovery needed if the destination accepted a partial write.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{EngineState, FileOutcome};
    /// let state = EngineState::new();
    /// let mut saved = None;
    /// let result = state.save_with(Ok(Some(&mut saved)), |slot, drawing| {
    ///     *slot = Some(drawing.document.clone());
    ///     Ok(())
    /// });
    /// assert_eq!(result, Ok(FileOutcome::Completed), "writer succeeded");
    /// assert_eq!(saved.as_ref(), Some(&state.document), "saved the drawing");
    /// ```
    pub fn save_with<T>(
        &self,
        destination: Result<Option<T>, FileError>,
        write: impl FnOnce(T, SaveDocument<'_>) -> Result<(), FileError>,
    ) -> Result<FileOutcome, FileError> {
        let Some(target) = destination? else {
            return Ok(FileOutcome::Cancelled);
        };
        let drawing = SaveDocument {
            document: &self.document,
            resources: &self.resources,
            gauss_metadata_block: self.gauss_metadata_block.as_deref(),
        };
        write(target, drawing)?;
        Ok(FileOutcome::Completed)
    }
}
