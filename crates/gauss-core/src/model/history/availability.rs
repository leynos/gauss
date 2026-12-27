//! Inspect the next replay step without advancing the historical cursor.

use undo_2::CommandItem;

use super::{DocumentUndoHistory, HistoryError, ReplayDirection};

impl DocumentUndoHistory {
    /// Check the group lock and the next undo marker using the same gate for
    /// inspection and replay. A retained branch can undo a prior undo even
    /// when the realized entry count is zero.
    pub(in crate::model) fn replay_available(
        &self,
        direction: ReplayDirection,
    ) -> Result<bool, HistoryError> {
        self.check_replay_group(direction)?;
        Ok(match direction {
            ReplayDirection::Undo => self.has_undo_target(),
            ReplayDirection::Redo => self.can_redo(),
        })
    }

    /// The group must finish before the history cursor can move.
    pub(super) const fn check_replay_group(
        &self,
        direction: ReplayDirection,
    ) -> Result<(), HistoryError> {
        if self.active_group.is_none() {
            return Ok(());
        }
        Err(match direction {
            ReplayDirection::Undo => HistoryError::UndoWhileGroupActive,
            ReplayDirection::Redo => HistoryError::RedoWhileGroupActive,
        })
    }

    /// The trailing marker covers the preceding count plus one items. There
    /// must be an earlier item beyond that range for a further undo.
    fn has_undo_target(&self) -> bool {
        match self.commands.last() {
            None => false,
            Some(CommandItem::Command(_)) => true,
            Some(CommandItem::Undo(count)) => *count < self.commands.len().saturating_sub(2),
        }
    }
}
