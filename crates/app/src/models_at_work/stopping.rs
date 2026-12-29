//! The pill of the models at work, and what its button does to them.

use larissa_mcp::Refusal;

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
        let Some(stands) = self.stands() else {
            return;
        };
        let pill = ModelPill::of(stands, lang);
        if model_pill::show(ctx, (view, a_sketch_is_open), &pill) {
            match stands {
                Standing::AtWork => self.stop(),
                Standing::Stopped => self.let_go_on(),
            }
            ctx.request_repaint();
        }
    }

    fn stands(&self) -> Option<Standing> {
        let mut servers = self.servers.values().peekable();
        servers.peek()?;
        Some(match servers.all(|server| server.is_stopped) {
            true => Standing::Stopped,
            false => Standing::AtWork,
        })
    }

    /// What was made stays; what is under way is called off, and every change
    /// is refused from now on.
    fn stop(&mut self) {
        for server in self.servers.values_mut() {
            server.is_stopped = true;
        }
        self.refuse(|given| !given.command.only_looks(), || Refusal::Stopped);
    }

    fn let_go_on(&mut self) {
        for server in self.servers.values_mut() {
            server.is_stopped = false;
        }
    }
}
