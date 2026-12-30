//! What a frame of a drag costs, counted rather than timed: the sweeps over
//! the whole drawing, and Newton's steps, each the cube of its equations.

use std::cell::Cell;

/// The work of the solver on this thread: sweeps, then steps.
type Effort = [usize; 2];

thread_local!(static SO_FAR: Cell<Effort> = const { Cell::new([0; 2]) });

pub(super) fn a_sweep() {
    let [sweeps, steps] = SO_FAR.get();
    SO_FAR.set([sweeps + 1, steps]);
}

pub(super) fn a_step() {
    let [sweeps, steps] = SO_FAR.get();
    SO_FAR.set([sweeps, steps + 1]);
}

#[cfg(test)]
mod tests;
