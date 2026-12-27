//! Observe net changes across a possibly partial history replay.

use super::EngineState;
use crate::model::{Changes, Dispatch, DispatchError, history::ReplayDirection};

impl EngineState {
    /// A blocked history group disables replay just like an exhausted cursor.
    pub(in crate::model) fn can_replay(&self, direction: ReplayDirection) -> bool {
        matches!(self.document_history.replay_available(direction), Ok(true))
    }

    /// Any group member can change arbitrary geometry, even after an earlier
    /// member fails. Compare the final shapes separately from cursor movement.
    pub(in crate::model) fn dispatch_replay(
        &mut self,
        direction: ReplayDirection,
    ) -> Result<Dispatch, DispatchError> {
        let mut before = None;
        let result = self
            .document_history
            .replay(&mut self.document, direction, |document| {
                before = Some(document.iter_in_draw_order().as_slice().to_vec());
            });
        let changes = Changes {
            document_history: before.is_some(),
            document: before
                .is_some_and(|shapes| shapes != self.document.iter_in_draw_order().as_slice()),
            ..Changes::default()
        };
        match result {
            Ok(()) if changes.document_history => Ok(Dispatch::Changed(changes)),
            Ok(()) => Ok(Dispatch::Unchanged),
            Err(source) => Err(DispatchError::History { source, changes }),
        }
    }
}
