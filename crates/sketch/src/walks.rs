//! How many times the drawings read on this thread were walked, for the tests
//! that hold it is once for each drawing. Nothing of the application asks.

use std::cell::Cell;

/// What a walk costs, each counted where it is paid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Walks {
    /// The curves of a drawing held two by two and cut where they cross: once
    /// for its areas, once for its crossings.
    pub curves_cut: usize,
    /// The areas of a drawing held two by two for which lies in which.
    pub areas_nested: usize,
}

thread_local!(static WALKS: Cell<Walks> = const {
    Cell::new(Walks { curves_cut: 0, areas_nested: 0 })
});

/// The walks made on this thread so far.
pub fn so_far() -> Walks {
    WALKS.get()
}

pub(crate) fn curves_cut() {
    let mut walks = WALKS.get();
    walks.curves_cut += 1;
    WALKS.set(walks);
}

pub(crate) fn areas_nested() {
    let mut walks = WALKS.get();
    walks.areas_nested += 1;
    WALKS.set(walks);
}
