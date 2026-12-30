//! The pills of the models at work, and what their buttons do to them.

use larissa_part::PartDocument;

use super::ModelsAtWork;
use crate::lang::Catalogue;
use crate::screens::model_pill::{self, Asks, AtWork, pills};

impl ModelsAtWork {
    /// Draws the pills over the view: while a server that gave a command is
    /// there, what the models hold and the way to stop them, clear of the
    /// orientation `cube` and of what floats there; what blocked one, what one
    /// wants to do again and what they broke of the user's. Says what is asked of
    /// the part, stopping being done here.
    pub fn show_the_pills(
        &mut self,
        ctx: &egui::Context,
        over: (egui::Rect, egui::Rect),
        part: &PartDocument,
        lang: &Catalogue,
    ) -> Option<Asks> {
        let broken = self.broken.still(part);
        let at_work = AtWork {
            stands: self.callers.stand(),
            blocked: &self.said_blocked,
            wants_again: self
                .wanted_again
                .filter(|number| part.is_taken_out_by_the_user(*number)),
            broken,
        };
        let pills = pills(&at_work, part, lang);
        let asked = model_pill::show(ctx, over, &pills)?;
        ctx.request_repaint();
        match asked {
            Asks::Stop => self.callers.stop(),
            Asks::LetGoOn => self.callers.let_go_on(),
            Asks::LetOneGoOn(by) => {
                self.callers.let_one_go_on(by);
                self.said_blocked.remove(&by);
            }
            Asks::PutAside => self.wanted_again = None,
            Asks::Show(step) => {
                self.broken.is_shown(step);
                return Some(asked);
            }
            Asks::TakeBack(_) | Asks::Allow(_) => return Some(asked),
        }
        None
    }
}
