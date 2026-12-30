//! What the sweeps of the solver go through on this thread, counted rather than
//! timed, and Newton's steps after them. What a visit is, and what stands
//! against one left uncounted, is said in `visits/tests.rs`.

use std::cell::{Cell, RefCell};

/// What one sweep went through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Visits {
    /// Correcting the rows that are off: the columns, points, blocks and
    /// circles looked at to work a movement out and to make it.
    pub(crate) correcting: usize,
    /// Writing the rows, off or not: the columns cleared and the pins looked at.
    pub(crate) reading: usize,
}

thread_local! {
    static UNDER_WAY: Cell<Option<Visits>> = const { Cell::new(None) };
    static SWEEPS: RefCell<Vec<Visits>> = const { RefCell::new(Vec::new()) };
    static STEPS: Cell<usize> = const { Cell::new(0) };
}

/// A sweep under way, over once dropped. Rows are written outside of the sweeps
/// too, and count for nothing there.
pub(super) struct Sweep;

pub(super) fn a_sweep() -> Sweep {
    UNDER_WAY.set(Some(Visits::default()));
    Sweep
}

impl Drop for Sweep {
    fn drop(&mut self) {
        SWEEPS.with(|sweeps| sweeps.borrow_mut().extend(UNDER_WAY.take()));
    }
}

fn visit(add: impl Fn(&mut Visits)) {
    if let Some(mut visits) = UNDER_WAY.get() {
        add(&mut visits);
        UNDER_WAY.set(Some(visits));
    }
}

pub(crate) fn correcting(count: usize) {
    visit(|visits| visits.correcting += count);
}

pub(crate) fn reading(count: usize) {
    visit(|visits| visits.reading += count);
}

pub(super) fn a_newton_step() {
    STEPS.set(STEPS.get() + 1);
}

#[cfg(test)]
mod tests;
