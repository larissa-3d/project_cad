//! What the ticks of a block cost when the part changes: one rebuild at the most
//! for all of them, and nothing once the block is out of sight.
//!
//! #1436, slice 3; what the ticks do is in
//! `keeping_a_part_of_a_model_s_task.rs`. What each line kept needs is worked out
//! again when the part changed, and each took a rebuild of its own.
//!
//! The rebuilds are counted by what they allocate, as
//! `crates/part/tests/one_rebuild_for_each_undo.rs` does: the same Ctrl+Z is
//! pressed in the window with lines ticked and with none, and what the first
//! allocates over the second is told in rebuilds of that part. A test of the
//! driver draws its frames on its own thread, the only one counted.
//! - `the_ticks_of_a_block_take_one_rebuild_at_the_most_for_all_of_them`
//! - `the_ticks_of_a_block_out_of_sight_cost_nothing`

mod a_model_beside;
mod driver;
mod meeting;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use a_model_beside::blocks::{a_circle, a_sketch_on, by_hand, by_the_model, stands, undo};
use a_model_beside::held::fold_the_history;
use a_model_beside::{in_the_file, open_on, the_block};
use driver::App;
use glam::DVec2;
use larissa_part::{ExtrusionMode, Operation, PartDocument, PartState, PointRef};
use larissa_sketch::WorkPlane;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // One made while the thread ends is no one's.
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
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

const EXTRUSIONS: usize = 6;

/// The model's lines, all circles of a drawing nothing is raised from, so that the
/// part costs as much to rebuild without them: none needs another.
const TICKED: usize = 4;

/// The block, others in a row after it, then a drawing with the model's circles
/// and a last one of the user's, which Ctrl+Z takes back.
fn a_long_part() -> PartDocument {
    let mut part = the_block();
    for sketch in 1..EXTRUSIONS {
        let x = 150.0 * sketch as f64;
        by_hand(&mut part, a_sketch_on(WorkPlane::XY));
        let rectangle = Operation::AddRectangle {
            sketch,
            corner: PointRef::New(DVec2::new(x, 0.0)),
            opposite: PointRef::New(DVec2::new(x + 100.0, 60.0)),
            construction: false,
        };
        by_hand(&mut part, rectangle);
        let raised = Operation::Extrude {
            sketch,
            areas: part.areas_at(sketch, &[DVec2::new(x + 50.0, 30.0)]),
            distance: 10.0.into(),
            mode: ExtrusionMode::Add,
        };
        by_hand(&mut part, raised);
    }
    by_hand(&mut part, a_sketch_on(WorkPlane::XY));
    for rank in 0..TICKED {
        by_the_model(
            &mut part,
            a_circle(EXTRUSIONS, 15.0 + 15.0 * rank as f64, 3.0),
        );
    }
    by_hand(&mut part, a_circle(EXTRUSIONS, 90.0, 3.0));
    part
}

type Goes = fn(&mut App);

/// What Ctrl+Z on the user's own allocates with that many lines ticked, in
/// rebuilds of the part; `seen_to` is done once they are.
fn an_undo_with(ticked: usize, test: &str, seen_to: Goes) -> f64 {
    let test = format!("{test}_{ticked}");
    let mut app = open_on(&test, a_long_part());
    driver::click_the_block(&mut app, 0);
    let boxes: Vec<String> = driver::boxes(&app)
        .into_iter()
        .map(|(line, ..)| line)
        .collect();
    assert_eq!(boxes.len(), TICKED, "the fixture");
    for line in &boxes[..ticked] {
        driver::tick(&mut app, line);
    }
    let are_ticked = driver::boxes(&app).iter().filter(|(_, on, _)| *on).count();
    assert_eq!(are_ticked, ticked, "the fixture");
    driver::press(&mut app, egui::Key::Escape);
    seen_to(&mut app);
    let whole = stands(&test);

    let allocated = allocations(|| undo(&mut app));

    let left = stands(&test);
    assert_eq!(left, whole[..whole.len() - 1], "the user's last circle");
    let part = in_the_file(&test, "Bloc");
    let once = allocations(|| PartState::rebuild(&part.history));
    allocated as f64 / once as f64
}

/// What the ticks add to it.
fn told_for_the_ticks(test: &str, seen_to: Goes) -> f64 {
    an_undo_with(TICKED, test, seen_to) - an_undo_with(0, test, seen_to)
}

#[test]
fn the_ticks_of_a_block_take_one_rebuild_at_the_most_for_all_of_them() {
    let added = told_for_the_ticks("the_ticks_seen", |_| {});
    // Past a half, one more is hidden in it.
    assert!(added < 1.5, "{TICKED} ticks took {added:.2} rebuilds");
}

#[test]
fn the_ticks_of_a_block_out_of_sight_cost_nothing() {
    let ways: [(&str, Goes); 2] = [
        ("the_history_folded", fold_the_history),
        ("the_panel_shut", |app| {
            driver::click_the_button(app, "Pièce");
        }),
    ];
    let each = ways.map(|(way, goes)| (way, told_for_the_ticks(way, goes)));
    assert!(
        each.iter().all(|(_, added)| *added < 0.5),
        "{TICKED} ticks out of sight took so many rebuilds: {each:.2?}"
    );
}
