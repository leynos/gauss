//! Shared behavioural corpus for adapters that drive the public editor API.
//! Each adapter starts from the same seed and returns an observation per input.
//! Native window state and presentation are intentionally outside the comparison.

use crate::{
    model::{
        Action,
        Dispatch,
        DispatchError,
        Document,
        EdgeMode,
        EngineState,
        FileError,
        FileOutcome,
        HistoryAvailability,
        ResourceStore,
        SelItem,
        SelectToolState,
        Selection,
        ShapeId,
        ToolMode,
        Vec2,
        Viewport,
        engine_state::SelectionHistoryState,
        history::DocumentHistoryState,
    },
    test_helpers::{shape_id_from_seed, square_shape},
};

/// Every adapter iterates this list, including future scripting harnesses.
pub const CASES: &[Case] = &[Case::Shape, Case::Anchor, Case::StaleAnchor];

/// Initial selection and action sequence for a deterministic drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Start empty and select the whole drawing before deletion.
    Shape,
    /// Start with a single selected anchor.
    Anchor,
    /// Start with a dangling anchor to exercise typed preparation failure.
    StaleAnchor,
}

/// One request supplied identically to the reference and the adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// Observe the initial state before sending anything.
    Initial,
    /// Send a model action through the adapter's own bindings.
    Action(Action),
    /// Supply the host failure directly, independently of any file system.
    OpenFailure(FileError),
}

/// Actual routed action and result, including no-ops, partial changes and errors.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The initial inspection has no editor result.
    Initial,
    /// Report the action actually received by the editor.
    Action(Action, Result<Dispatch, DispatchError>),
    /// Report the result of applying an external open response.
    Open(Result<FileOutcome, FileError>),
}

/// State immediately after one request, captured before the next request.
#[derive(Debug, PartialEq)]
pub struct Observation {
    /// Typed return value from the actual adapter call.
    pub outcome: Outcome,
    /// Draw order, geometry, styling and stable identifiers.
    document: Document,
    /// Imported resources.
    resources: ResourceStore,
    /// Document metadata retained for native saves.
    metadata: Option<String>,
    /// Ordered shapes and sub-shape targets.
    selection: Selection,
    /// Pan and zoom, independent of physical window size.
    viewport: Viewport,
    /// Active editor mode.
    tool: ToolMode,
    /// Pen segment mode.
    edge: EdgeMode,
    /// Current drawing target.
    active_path: Option<ShapeId>,
    /// Selection gesture, including any drag preview.
    gesture: SelectToolState,
    /// Document entries and cursor.
    entries: DocumentHistoryState,
    /// Availability including group locks and retained branches.
    document_history: HistoryAvailability,
    /// Complete selection transitions, including retained redo targets.
    selection_entries: SelectionHistoryState,
    /// Selection cursor availability, exercised by explicit replay steps.
    selection_history: HistoryAvailability,
}

impl Observation {
    /// Capture the adapter's own state, for example after dispatching a GPUI action.
    #[must_use]
    pub fn capture(state: &EngineState, outcome: Outcome) -> Self {
        let view = state.inspect();
        Self {
            outcome,
            document: view.document().clone(),
            resources: view.resources().clone(),
            metadata: state.gauss_metadata_block.clone(),
            selection: view.selection().clone(),
            viewport: view.viewport(),
            tool: view.tool_mode(),
            edge: view.edge_mode(),
            active_path: view.active_path(),
            gesture: view.select_tool_state().clone(),
            entries: state.document_history_state_for_tests(),
            document_history: view.document_history(),
            selection_entries: state.selection_history_state_for_tests(),
            selection_history: view.selection_history(),
        }
    }
}

/// First observable difference, including the input that exposed it.
#[derive(Debug, thiserror::Error)]
#[error("{case:?} step {step} ({input:?}) diverged: {details}")]
pub struct Divergence {
    /// Failing corpus case.
    pub case: Case,
    /// Zero denotes the initial state.
    pub step: usize,
    /// Input sent to both paths.
    pub input: Input,
    /// Expected and actual observations, formatted only on failure.
    details: String,
}

impl Case {
    /// Build a fresh editor with deterministic shape identities and non-default pan.
    #[must_use]
    pub fn initial_state(self) -> EngineState {
        let mut state = EngineState::new();
        state.viewport.pan = Vec2::new(4.0, 7.0);
        state.gauss_metadata_block = Some("parity".to_owned());
        let id = state.document.append_shape(square_shape(
            shape_id_from_seed(1),
            Vec2::new(10.0, 10.0),
            Vec2::new(90.0, 90.0),
        ));
        if self != Self::Shape {
            state.tool_mode = ToolMode::Manipulate;
            state.selection.items.push(SelItem::Anchor {
                shape: id,
                anchor: 0,
            });
        }
        if self == Self::StaleAnchor {
            state.document.clear();
        }
        state
    }

    /// Drive both histories across a failed open while redo entries are live.
    #[must_use]
    pub fn inputs(self) -> Vec<Input> {
        use Action::{
            ActivatePenTool,
            ActivateSelectTool,
            DeleteSelection,
            Redo,
            SelectAll,
            SelectionRedo,
            SelectionUndo,
            Undo,
        };
        use Input::{Action as Model, Initial, OpenFailure};
        let mut inputs = vec![Initial];
        match self {
            Self::Shape => inputs.extend([
                Model(DeleteSelection),
                Model(ActivateSelectTool),
                Model(SelectAll),
            ]),
            Self::Anchor => inputs.extend([
                Model(ActivatePenTool),
                Model(DeleteSelection),
                Model(ActivateSelectTool),
            ]),
            Self::StaleAnchor => {
                inputs.push(Model(DeleteSelection));
                return inputs;
            }
        }
        inputs.extend([
            Model(DeleteSelection),
            Model(Undo),
            Model(SelectionUndo),
            OpenFailure(FileError::Read("source unavailable".to_owned())),
            Model(SelectionRedo),
            Model(Redo),
            Model(Undo),
            Model(SelectionUndo),
        ]);
        inputs
    }

    /// Compare a fresh adapter against a separate headless editor step by step.
    ///
    /// # Errors
    ///
    /// Returns the first differing input and both observed states.
    ///
    /// # Examples
    ///
    /// ```
    /// use gauss_core::editor_parity::Case;
    /// let case = Case::Shape;
    /// let mut other = case.initial_state();
    /// case.verify(|input| input.headless(&mut other))?;
    /// # Ok::<(), gauss_core::editor_parity::Divergence>(())
    /// ```
    pub fn verify(self, mut adapter: impl FnMut(&Input) -> Observation) -> Result<(), Divergence> {
        let mut reference = self.initial_state();
        for (step, input) in self.inputs().into_iter().enumerate() {
            let expected = input.headless(&mut reference);
            let actual = adapter(&input);
            if actual != expected {
                return Err(Divergence {
                    case: self,
                    step,
                    input,
                    details: format!("expected {expected:#?}, got {actual:#?}"),
                });
            }
        }
        Ok(())
    }
}

impl Input {
    /// Execute one reference step without a platform, runtime or file system.
    #[must_use]
    pub fn headless(&self, state: &mut EngineState) -> Observation {
        let outcome = match self {
            Self::Initial => Outcome::Initial,
            Self::Action(action) => Outcome::Action(*action, state.dispatch(*action)),
            Self::OpenFailure(error) => Outcome::Open(state.complete_open(Err(error.clone()))),
        };
        Observation::capture(state, outcome)
    }
}
