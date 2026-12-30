//! The pills that say what the models do on the part: that they work on it, what
//! each holds, why one is blocked, what one wants to do again, what they broke of
//! the user's, with the way to stop them and let them go on, to take a step back,
//! to allow what they want and to see what is broken.

mod state;
mod view;

pub use state::{Asks, AtWork, Standing, pills};
pub use view::show;
