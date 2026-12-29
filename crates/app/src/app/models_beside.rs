//! The application reached by the models that work beside it.

use std::time::Duration;

use super::CaoApp;
use crate::adapters::local_socket::Address;
use crate::screens::Screen;

impl CaoApp {
    /// Heard at that address by the models from now on; `ctx` is woken when one
    /// speaks. Taken by another application, this one is reached by none, and
    /// says nothing of it. Never called, nothing listens.
    pub fn be_reached_at(&mut self, at: &Address, ctx: &egui::Context) {
        let shown = match &self.screen {
            Screen::PartOpened(part) => Some(&**part),
            Screen::StartMenu => None,
        };
        self.models.be_reached_at(at, shown, ctx);
    }

    /// How long a command waits for the user's hand: 20 seconds unless this is
    /// called.
    pub fn wait_for_the_hand_at_most(&mut self, at_most: Duration) {
        self.models.wait_for_the_hand_at_most(at_most);
    }

    /// How long a command waits for the window itself, which a dialog of the
    /// system's holds with no frame drawn: 20 seconds unless this is called. It
    /// is then refused from another thread, and never lands.
    pub fn wait_for_the_window_at_most(&mut self, at_most: Duration) {
        self.models.wait_for_the_window_at_most(at_most);
    }

    /// `called` on the thread that computes a command, before each time it is
    /// tried on a copy of the part.
    #[cfg(feature = "test-support")]
    pub fn before_each_try(&mut self, called: impl Fn() + Send + Sync + 'static) {
        self.models.before_each_try(called);
    }

    /// What the models gave to do, at the top of a frame, or with no frame drawn
    /// while the window is hidden.
    pub(super) fn carry_on_with_the_models(&mut self) {
        let part = match &mut self.screen {
            Screen::PartOpened(part) => Some(&mut **part),
            Screen::StartMenu => None,
        };
        if let Some(failed) = self.models.carry_on(part, self.remembered.lang()) {
            self.error = Some(failed);
        }
    }

    /// What the frame just drawn left on the screen, and whether it ended what
    /// a command was waiting for.
    pub(super) fn look_again_at_the_models(&self) {
        let part = match &self.screen {
            Screen::PartOpened(part) => Some(&**part),
            Screen::StartMenu => None,
        };
        self.models.look_again(part);
    }
}
