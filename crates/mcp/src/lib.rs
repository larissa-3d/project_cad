//! What a model asks of a part, and the server that hears it.
//!
//! A command is a plain value, read by [`Command::read`] and carried out by a
//! [`Session`], which knows nothing of the protocol; [`serve`] is the thin
//! layer that speaks it over stdin and stdout.

mod attempt;
mod command;
mod consequences;
mod copies;
mod cut_values;
mod describing;
mod gone;
mod measures;
mod names;
mod on_disk;
mod place;
mod refusal;
mod report;
mod server;
mod session;
mod variable_words;

pub use command::{Command, Tool};
pub use cut_values::CutKind;
pub use measures::Size;
pub use place::{Place, Spot};
pub use refusal::{BadFormula, Refusal};
pub use report::{Note, Report};
pub use server::{ServeError, serve};
pub use session::Session;
