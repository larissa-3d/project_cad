//! The pills that say what the models do on the part: that they work on it, what
//! each holds, what they broke of the user's, with the way to stop them, to take
//! a step back and to see what is broken.

mod state;
mod view;

pub use state::{Asks, Standing, pills};
pub use view::show;
