//! An undo and a redo rebuild the part once, whoever asks and wherever what
//! they take back stands: slice 1 of #1436, second design. A part of 61
//! extrusions with a model's work after them took three rebuilds for one undo.
//!
//! The rebuilds are counted by what they allocate rather than timed: replaying
//! the same history allocates as many times whatever else the machine does.
//! - `an_undo_or_a_redo_out_of_order_rebuilds_the_part_once`
//! - `an_undo_at_the_end_rebuilds_the_part_once`, which is what one hand at
//!   work has today: the measure the other is held to

mod two_at_work;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use glam::DVec2;
use larissa_part::{ExtrusionMode, Operation, PartDocument, PartState, PointRef};
use two_at_work::{
    a_line, a_sketch, an_empty_part, by_a_model, by_hand, the_model_redoes, the_model_undoes,
};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTER: Counting = Counting;

fn allocations<T>(work: impl FnOnce() -> T) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    black_box(work());
    ALLOCATIONS.with(Cell::get) - before
}

/// How many times over the part, as it stands now, `work` replayed it.
fn rebuilds(part: &mut PartDocument, work: impl FnOnce(&mut PartDocument) -> bool) -> f64 {
    let mut did = false;
    let allocated = allocations(|| did = work(part));
    assert!(did, "there is something to go over");
    let once = allocations(|| PartState::rebuild(&part.history));
    allocated as f64 / once as f64
}

const EXTRUSIONS: usize = 12;

fn blocks_in_a_row() -> PartDocument {
    let mut part = an_empty_part();
    for sketch in 0..EXTRUSIONS {
        let x = 50.0 * sketch as f64;
        by_hand(&mut part, a_sketch());
        let rectangle = Operation::AddRectangle {
            sketch,
            corner: PointRef::New(DVec2::new(x, 0.0)),
            opposite: PointRef::New(DVec2::new(x + 30.0, 20.0)),
            construction: false,
        };
        by_hand(&mut part, rectangle);
        let raised = Operation::Extrude {
            sketch,
            areas: part.areas_at(sketch, &[DVec2::new(x + 15.0, 10.0)]),
            distance: 10.0.into(),
            mode: ExtrusionMode::Add,
        };
        by_hand(&mut part, raised);
    }
    part
}

/// Past a half, one more rebuild is hidden in it; the marks and the copy a
/// model works in cost far less than one.
const ONE_REBUILD: f64 = 1.5;

type Goes = fn(&mut PartDocument) -> bool;

fn told_rebuilt_once(part: &mut PartDocument, asked: &[(&str, Goes)]) {
    let each = asked
        .iter()
        .map(|(what, goes)| (*what, rebuilds(part, goes)));
    let each: Vec<(&str, f64)> = each.collect();
    assert!(
        each.iter().all(|(_, times)| *times < ONE_REBUILD),
        "rebuilt so many times over: {each:.2?}",
    );
}

#[test]
fn an_undo_or_a_redo_out_of_order_rebuilds_the_part_once() {
    let mut part = blocks_in_a_row();
    let last = EXTRUSIONS - 1;
    by_a_model(&mut part, a_line(last, (900.0, 0.0), (930.0, 0.0)));
    by_a_model(&mut part, a_line(last, (900.0, 10.0), (930.0, 10.0)));

    told_rebuilt_once(
        &mut part,
        &[
            ("the user undoes", PartDocument::undo),
            ("and again", PartDocument::undo),
            ("the model undoes", the_model_undoes),
            ("the user redoes", PartDocument::redo),
            ("the model redoes", the_model_redoes),
            ("the user redoes the last", PartDocument::redo),
        ],
    );
}

#[test]
fn an_undo_at_the_end_rebuilds_the_part_once() {
    told_rebuilt_once(
        &mut blocks_in_a_row(),
        &[
            ("undone", PartDocument::undo),
            ("undone again", PartDocument::undo),
            ("redone", PartDocument::redo),
        ],
    );
}
