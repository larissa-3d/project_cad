//! What a model asks of a part, and the server that hears it.
//!
//! A command is a plain value, read by [`Command::read`] and carried out by a
//! [`Session`], which knows nothing of the protocol; [`serve`] is the thin
//! layer that speaks it over stdin and stdout.

mod application;
mod areas;
mod attempt;
mod bad_formula;
mod base64;
mod body_names;
mod called_off;
mod ceilings;
mod command;
mod consequences;
mod content;
mod copies;
mod cut_values;
mod describing;
mod file_words;
mod gone;
mod held;
mod instructions;
mod its_own_doing;
mod matter;
mod measures;
mod messages;
mod names;
mod not_again;
mod not_built;
mod not_exported;
mod not_held;
mod not_made_editable;
mod not_shown;
mod on_disk;
mod on_the_screen;
mod part_read;
mod part_told;
mod pictures;
mod place;
mod refusal;
mod report;
mod section_names;
mod selection;
mod server;
mod session;
mod steps;
mod variable_words;
mod workplace;

pub use application::{Busy, NoAnswer, RunningApplication, Unanswered};
pub use bad_formula::BadFormula;
pub use command::{Command, Tool};
pub use cut_values::CutKind;
pub use file_words::{FileWhy, PatchWhy, StepWhy, StlWhy};
pub use held::Held;
pub use measures::Size;
pub use messages::{Answer, PartOnScreen, Question};
pub use not_again::{NotAgain, RefusedInARow};
pub use not_built::NotBuilt;
pub use not_exported::NotExported;
pub use not_held::{HoldLost, Unheld};
pub use not_made_editable::NotMadeEditable;
pub use not_shown::NotShown;
pub use on_the_screen::{Beside, Done, carry_out_on_the_screen};
pub use part_told::{PartTold, StepTold, with_what_changed};
pub use pictures::{Asked, Named, NoPicture, Pictures, Shown, Taken, Thing, View};
pub use place::{Place, Spot};
pub use refusal::Refusal;
pub use report::{Note, Report, Where};
pub use selection::{NotSelected, Selected};
pub use server::{ServeError, serve};
pub use session::Session;
