//! Borrow editor data for adapters without exposing mutable engine internals.

use super::{
    Action,
    Document,
    EdgeMode,
    EngineState,
    PathGeom,
    ResourceStore,
    SelectToolState,
    Selection,
    ShapeId,
    ToolMode,
    Viewport,
};

/// Availability of the two navigation directions for one history.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HistoryAvailability {
    /// An undo request has a target and can start.
    pub undo: bool,
    /// A redo request has a target and can start.
    pub redo: bool,
}

/// A read-only view valid until the next edit. Borrowed collections remain
/// in the editor and no document or history snapshot is copied.
#[derive(Clone, Copy)]
pub struct EditorView<'a>(&'a EngineState);

impl EngineState {
    /// Borrow the editor for rendering, accessibility or headless inspection.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{Action, EngineState};
    /// let state = EngineState::new();
    /// let view = state.inspect();
    /// assert!(view.document().is_empty(), "a new document is empty");
    /// assert!(
    ///     !view.is_applicable(Action::DeleteSelection),
    ///     "no deletion target"
    /// );
    /// ```
    #[must_use]
    pub const fn inspect(&self) -> EditorView<'_> { EditorView(self) }
}

impl<'a> EditorView<'a> {
    /// Inspect shapes in draw order or look up a stable identifier.
    #[must_use]
    pub const fn document(self) -> &'a Document { &self.0.document }

    /// Borrow the path of a live shape. A deleted shape has no geometry.
    #[must_use]
    pub fn geometry(self, id: ShapeId) -> Option<&'a PathGeom> {
        self.document().shape(id).map(|shape| &shape.path)
    }

    /// Inspect gradients, patterns and symbols.
    #[must_use]
    pub const fn resources(self) -> &'a ResourceStore { &self.0.resources }

    /// Inspect selections in their original order, including sub-shape targets.
    #[must_use]
    pub const fn selection(self) -> &'a Selection { &self.0.selection }

    /// Read the current world-to-screen transform.
    #[must_use]
    pub const fn viewport(self) -> Viewport { self.0.viewport }

    /// Read the active editor tool.
    #[must_use]
    pub const fn tool_mode(self) -> ToolMode { self.0.tool_mode }

    /// Read the segment mode used by the pen.
    #[must_use]
    pub const fn edge_mode(self) -> EdgeMode { self.0.edge_mode }

    /// Read the path currently being drawn, if any.
    #[must_use]
    pub const fn active_path(self) -> Option<ShapeId> { self.0.active_path }

    /// Inspect the current selection gesture without cloning its drag snapshot.
    #[must_use]
    pub const fn select_tool_state(self) -> &'a SelectToolState { &self.0.select_tool_state }

    /// Read available document operations, accounting for an open command group.
    #[must_use]
    pub fn document_history(self) -> HistoryAvailability {
        HistoryAvailability {
            undo: self.is_applicable(Action::Undo),
            redo: self.is_applicable(Action::Redo),
        }
    }

    /// Read available selection operations independently of document replay.
    #[must_use]
    pub fn selection_history(self) -> HistoryAvailability {
        HistoryAvailability {
            undo: self.is_applicable(Action::SelectionUndo),
            redo: self.is_applicable(Action::SelectionRedo),
        }
    }

    /// Check whether dispatch has a target and passes preparation. An action
    /// may still fail during application, for example when replaying a stale edit.
    /// Document actions can allocate temporary command data during preparation.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::model::{Action, EngineState};
    /// let state = EngineState::new();
    /// assert!(
    ///     !state.inspect().is_applicable(Action::Undo),
    ///     "no recorded edits"
    /// );
    /// ```
    #[must_use]
    pub fn is_applicable(self, action: Action) -> bool { self.0.action_available(action) }
}
