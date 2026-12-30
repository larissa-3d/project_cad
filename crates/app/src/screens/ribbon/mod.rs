mod answering;
pub(crate) mod icons;
mod pressed;
mod questions;
mod state;
mod view;

pub(crate) use state::changes_the_part;
pub use state::{Ribbon, is_enabled};
pub use view::Drawn;
