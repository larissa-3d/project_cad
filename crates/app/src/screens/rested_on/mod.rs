//! The question asked before a model's task goes with something of the part resting
//! on it: what that needs is kept, it is broken knowingly, or nothing is done.

mod state;
mod view;

pub use state::{Answer, RestedOn};
pub use view::ask;
