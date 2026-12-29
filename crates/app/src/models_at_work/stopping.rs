//! The pill of the models at work, and what its button does to them.

use super::ModelsAtWork;
use crate::lang::Catalogue;
use crate::screens::model_pill::{self, ModelPill, Standing};

impl ModelsAtWork {
    /// Draws the pill over `view` while a server that gave a command is there,
    /// below the one of a sketch when `a_sketch_is_open`.
    pub fn show_the_pill(
        &mut self,
        ctx: &egui::Context,
        (view, a_sketch_is_open): (egui::Rect, bool),
        lang: &Catalogue,
    ) {
        let Some(stands) = self.callers.stand() else {
            return;
        };
        let pill = ModelPill::of(stands, lang);
        if model_pill::show(ctx, (view, a_sketch_is_open), &pill) {
            match stands {
                Standing::AtWork => self.callers.stop(),
                Standing::Stopped => self.callers.let_go_on(),
            }
            ctx.request_repaint();
        }
    }
}
