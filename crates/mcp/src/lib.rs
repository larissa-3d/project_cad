//! What a model asks of a part, and the server that hears it.
//!
//! A command is a plain value, read by [`Command::read`] and carried out by a
//! [`Session`], which knows nothing of the protocol; [`serve`] is the thin
//! layer that speaks it over stdin and stdout.

mod areas;
mod attempt;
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
mod instructions;
mod matter;
mod measures;
mod names;
mod not_built;
mod not_exported;
mod not_made_editable;
mod not_shown;
mod on_disk;
mod pictures;
mod place;
mod refusal;
mod report;
mod section_names;
mod server;
mod session;
mod steps;
mod variable_words;

pub use command::{Command, Tool};
pub use cut_values::CutKind;
pub use file_words::{FileWhy, StepWhy, StlWhy};
pub use measures::Size;
pub use not_built::NotBuilt;
pub use not_exported::NotExported;
pub use not_made_editable::NotMadeEditable;
pub use not_shown::NotShown;
pub use pictures::{Asked, Named, NoPicture, Pictures, Shown, Taken, Thing, View};
pub use place::{Place, Spot};
pub use refusal::{BadFormula, Refusal};
pub use report::{Note, Report};
pub use server::{ServeError, serve};
pub use session::Session;
