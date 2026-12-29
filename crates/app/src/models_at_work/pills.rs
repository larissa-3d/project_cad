//! The pills of the models at work, and what their buttons do to them.

use larissa_part::PartDocument;

use super::ModelsAtWork;
use crate::lang::Catalogue;
use crate::screens::model_pill::{self, Asks, pills};

impl ModelsAtWork {
    /// Draws the pills over `view`: while a server that gave a command is
    /// there, what the models hold and the way to stop them, below the one of a
    /// sketch when `a_sketch_is_open`; and what they broke of the user's. Says
    /// what is asked of the part, stopping being done here.
    pub fn show_the_pills(
        &mut self,
        ctx: &egui::Context,
        (view, a_sketch_is_open): (egui::Rect, bool),
        part: &PartDocument,
        lang: &Catalogue,
    ) -> Option<Asks> {
        let broken = self.broken.still(part);
        let pills = pills(self.callers.stand(), part, broken, lang);
        let asked = model_pill::show(ctx, (view, a_sketch_is_open), &pills)?;
        ctx.request_repaint();
        match asked {
            Asks::Stop => self.callers.stop(),
            Asks::LetGoOn => self.callers.let_go_on(),
            Asks::Show(step) => {
                self.broken.is_shown(step);
                return Some(asked);
            }
            Asks::TakeBack(_) => return Some(asked),
        }
        None
    }
}
