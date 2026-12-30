//! What is asked before the history is gone back over.

use larissa_part::PartDocument;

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
}
