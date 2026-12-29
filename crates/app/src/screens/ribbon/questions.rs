//! What is asked before the history is gone back over, or written again.

use larissa_part::PartDocument;
use larissa_prefs::Command;

use super::state::Ribbon;
use crate::screens::interruption::{GoingBack, Interruption};

impl Ribbon {
    /// Asks whether to interrupt the model that kept `document` from going
    /// back, when one just did. Says whether one did.
    pub fn asks_to_interrupt(&mut self, document: &mut PartDocument, before: GoingBack) -> bool {
        let held_off = document.take_held_off();
        if let Some(held_off) = held_off {
            let by = held_off.by;
            self.interruption = Some(Interruption { by, before });
        }
        held_off.is_some()
    }

    /// Asks to confirm a compaction, once no model holds anything: every step
    /// is written again.
    pub fn ask_to_compact(&mut self, document: &PartDocument) {
        match document.holders().first() {
            Some(by) => {
                self.interruption = Some(Interruption {
                    by: *by,
                    before: GoingBack::By(Command::CompactHistory),
                });
            }
            None => self.history_compact_confirm = true,
        }
    }
}
