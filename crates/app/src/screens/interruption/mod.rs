//! The question asked before the user goes back over what a model holds: the
//! model is interrupted, or nothing is done.

mod state;
mod view;

pub use state::{GoingBack, Interruption};
pub use view::ask;
