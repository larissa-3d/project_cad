//! The areas of a sketch and the crossings of its curves, walked once and kept
//! until the drawing changes: a frame that changes nothing walks nothing.
//!
//! Closes #1458.
//! - ten frames with the mouse moving over an unchanged sketch cause no new
//!   walk — `ten_frames_over_an_open_sketch_walk_nothing`,
//!   `ten_frames_with_a_line_begun_walk_nothing`,
//!   `ten_frames_over_a_finished_sketch_walk_nothing`,
//!   `ten_frames_over_two_sketches_walk_nothing`; ten readings of one drawing,
//!   in `crates/sketch/src/regions/tests/kept.rs`
//! - each change causes one: held there and in
//!   `crates/part/tests/what_is_read_of_a_sketch_is_never_stale.rs`; and a frame
//!   of a drag, where the drawing changes at each one, walks its areas once at
//!   most — `a_frame_of_a_drag_walks_the_areas_once_at_most`
//!
//! The walks counted are those made on the thread that draws, by
//! `larissa_sketch::walks`: the curves cut where they cross, which the areas and
//! the crossings each ask for, and the areas held against one another. A frame
//! here is one step of the application, the mouse at rest or moved before it.

mod driver;

use driver::App;
use glam::{DVec2, DVec3};
use larissa_sketch::walks::{self, Walks};

const TEN: usize = 10;

/// A point of the plane XY a new part's eye reaches before the other two
/// planes: where `clicking_the_drawing.rs` opens its sketch on XY.
const ON_THE_XY_PLANE: DVec3 = DVec3::new(40.0, -40.0, 0.0);

/// The free end of the trait drawn across the rectangle.
const ITS_FREE_END: DVec2 = DVec2::new(150.0, 25.0);

/// Lays, in the sketch open, a rectangle down to `corner` and a trait running
/// across it.
fn draw(app: &mut App, corner: DVec2) {
    driver::click(app, "Rectangle (R)");
    driver::click_at_sketch_point(app, DVec2::new(-12.5, 50.0));
    driver::click_at_sketch_point(app, corner);
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Ligne (L)");
    driver::click_at_sketch_point(app, DVec2::new(-50.0, 12.5));
    driver::click_at_sketch_point(app, ITS_FREE_END);
    driver::press(app, egui::Key::Escape);
    driver::click(app, "Sélection (S)");
}

fn an_open_sketch(test: &str) -> App {
    let mut app = driver::open(test);
    driver::create_a_part(&mut app, "Plaque");
    driver::start_a_sketch(&mut app);
    draw(&mut app, DVec2::new(100.0, -37.5));
    assert!(driver::a_sketch_is_open(&app));
    app
}

/// Places of the drawing off its points: over its curves, in its areas, by the
/// crossing of the trait and a side, and outside.
fn places() -> [DVec2; TEN] {
    [
        [20.0, 20.0],
        [20.0, -20.0],
        [37.0, 21.0],
        [99.0, 19.0],
        [101.0, 21.5],
        [120.0, 60.0],
        [60.0, 48.0],
        [-11.0, 15.0],
        [-30.0, -30.0],
        [70.0, 5.0],
    ]
    .map(DVec2::from)
}

fn since(before: Walks) -> Walks {
    let now = walks::so_far();
    Walks {
        curves_cut: now.curves_cut - before.curves_cut,
        areas_nested: now.areas_nested - before.areas_nested,
    }
}

/// The walks of ten frames at rest, then of ten with the mouse moving over
/// `over`, each place gone to once before so that nothing is new to it.
fn walked(app: &mut App, over: &[egui::Pos2]) -> [Walks; 2] {
    for at in over {
        app.hover_at(*at);
        app.step();
    }
    let before = walks::so_far();
    for _ in 0..TEN {
        app.step();
    }
    let at_rest = since(before);
    let before = walks::so_far();
    for at in over {
        app.hover_at(*at);
        app.step();
    }
    [at_rest, since(before)]
}

fn over_the_drawing(app: &App) -> Vec<egui::Pos2> {
    (places().iter())
        .map(|place| driver::sketch_point_on_screen(app, *place))
        .collect()
}

fn assert_nothing_walked(app: &mut App, over: &[egui::Pos2]) {
    assert_eq!(over.len(), TEN);
    let walked = walked(app, over);
    assert_eq!(
        walked,
        [Walks::default(); 2],
        "ten frames at rest, then ten with the mouse moving"
    );
}

#[test]
fn ten_frames_over_an_open_sketch_walk_nothing() {
    let mut app = an_open_sketch("walks_open");
    let over = over_the_drawing(&app);
    assert_nothing_walked(&mut app, &over);
}

/// The magnets of a tool in hand read the crossings at each move.
#[test]
fn ten_frames_with_a_line_begun_walk_nothing() {
    let mut app = an_open_sketch("walks_line");
    driver::click(&mut app, "Ligne (L)");
    driver::click_at_sketch_point(&mut app, DVec2::new(-50.0, -50.0));
    let over = over_the_drawing(&app);
    assert_nothing_walked(&mut app, &over);
}

/// Where the points of the drawing on YZ show once no sketch is open.
fn over_the_plane(app: &App) -> Vec<egui::Pos2> {
    (places().iter())
        .map(|place| driver::world_point_on_screen(app, DVec3::new(0.0, place.x, place.y)))
        .collect()
}

#[test]
fn ten_frames_over_a_finished_sketch_walk_nothing() {
    let mut app = an_open_sketch("walks_finished");
    driver::finish_the_sketch(&mut app);
    assert!(!driver::a_sketch_is_open(&app));
    let over = over_the_plane(&app);
    assert_nothing_walked(&mut app, &over);
}

/// One drawing kept for all would be walked again at each turn.
#[test]
fn ten_frames_over_two_sketches_walk_nothing() {
    let mut app = an_open_sketch("walks_two");
    driver::finish_the_sketch(&mut app);
    driver::click(&mut app, "Nouvelle esquisse");
    driver::click_at_world_point(&mut app, ON_THE_XY_PLANE);
    draw(&mut app, DVec2::new(100.0, -50.0));
    let over = over_the_drawing(&app);
    assert_nothing_walked(&mut app, &over);
}

#[test]
fn a_frame_of_a_drag_walks_the_areas_once_at_most() {
    let mut app = an_open_sketch("walks_drag");
    let from = driver::sketch_point_on_screen(&app, ITS_FREE_END);
    app.hover_at(from);
    app.step();
    app.drag_at(from);
    app.step();
    app.hover_at(from + egui::vec2(12.0, 12.0));
    app.step();
    let mut most = Walks::default();
    let mut moving = 0;
    for frame in 1..=TEN {
        app.hover_at(from + egui::vec2(12.0, 12.0 + 7.0 * frame as f32));
        let before = walks::so_far();
        app.step();
        let walked = since(before);
        moving += walked.areas_nested;
        most.curves_cut = most.curves_cut.max(walked.curves_cut);
        most.areas_nested = most.areas_nested.max(walked.areas_nested);
    }
    assert!(moving > 0, "the drawing changes under the hand");
    assert!(
        most.areas_nested <= 1 && most.curves_cut <= 2,
        "the most in one frame: {most:?}"
    );
}
