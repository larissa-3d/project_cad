//! What a step of matter still stands on once the drawing has moved under it.
//!
//! An integration test rather than a colocated one: every door it goes
//! through is a public one, and it is the whole chain — the click naming the
//! area, the cuts carrying that name, the replay asking the drawing for it —
//! rather than any single piece of it.
//!
//! Closes #345.
//! - an area whose drawing is dragged raises the same matter as before —
//!   `an_extrusion_follows_the_area_out_from_under_the_place_it_was_clicked`
//! - an area whose drawing is dimensioned out from under the place clicked
//!   keeps its matter —
//!   `an_extrusion_holds_its_area_when_a_value_moves_the_drawing_off_it`
//! - an area one of whose bounding traits is rounded or chamfered raises the
//!   same matter as before —
//!   `rounding_a_corner_of_an_extruded_shape_keeps_the_matter`,
//!   `chamfering_a_corner_of_an_extruded_shape_keeps_the_matter`
//! - an area one of whose bounding traits is divided raises the same matter
//!   as before, whether that trait bordered it alone or was shared with the
//!   area next to it — `dividing_a_border_of_an_extruded_shape_keeps_the_matter`,
//!   `dividing_a_border_two_areas_share_keeps_the_matter`
//! - an area one of whose bounding traits is erased raises nothing —
//!   `erasing_a_border_of_an_extruded_shape_leaves_no_matter`
//! - the name is taken at the click and never worked out again later —
//!   `an_area_drawn_after_the_click_is_not_the_one_that_was_clicked`
//! - a revolution follows its area the way an extrusion does —
//!   `a_revolution_follows_its_area_out_from_under_the_place_clicked`
//! - found on the way: a revolution whose axis trait is erased afterwards
//!   keeps its matter —
//!   `a_revolution_keeps_its_matter_once_its_axis_trait_is_erased`
//! - undo, redo and going back to a step are unchanged — no test:
//!   `crates/part/src/history/tests.rs` walks the cursor, and nothing here
//!   touches it; a name lives in the operation, which the cursor only
//!   includes or leaves out

use std::cell::RefCell;
use std::f64::consts::PI;
use std::path::Path;

use chrono::Utc;
use glam::DVec2;
use larissa_part::history::{ExtrusionMode, Operation, PointRef, RevolutionAxis};
use larissa_part::{FileError, Files, History, PartDocument, PartState};
use larissa_sketch::{
    Chamfer, Corner, DimensionTarget, Element, PointId, SegmentId, SketchAxis, WorkPlane,
};
use larissa_solid::Body;

fn volume(body: &Body) -> f64 {
    body.volume()
}

/// A drawing holding one rectangle, ten across and twenty up from the origin.
fn a_rectangle() -> History {
    let mut history = History::default();
    history.push(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    history.push(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(10.0, 20.0)),
        construction: false,
    });
    history
}

/// Raises four millimetres from the area the place falls in.
fn raise(history: &mut History, place: DVec2) {
    history.push(Operation::Extrude {
        sketch: 0,
        areas: PartState::rebuild(history).areas_at(0, &[place]),
        distance: 4.0.into(),
        mode: ExtrusionMode::Add,
    });
}

#[test]
fn an_extrusion_follows_the_area_out_from_under_the_place_it_was_clicked() {
    let mut history = a_rectangle();
    let clicked = DVec2::new(5.0, 10.0);
    raise(&mut history, clicked);

    // The four corners, not the origin the drawing owns, which is point 0.
    history.push(Operation::MoveMany {
        sketch: 0,
        points: (1..5).map(PointId).collect(),
        by: DVec2::new(100.0, 100.0),
    });

    let state = PartState::rebuild(&history);
    let drawn = &state.sketches[0];
    assert!(
        !drawn.regions()[0].contains(clicked),
        "the drawing has to have left the place clicked behind, or this \
         proves nothing",
    );
    assert!(
        (volume(&state.body) - 800.0).abs() < 1.0,
        "the area is named by the four traits bounding it, and they are the \
         four traits still: {}",
        volume(&state.body),
    );
}

#[test]
fn an_extrusion_holds_its_area_when_a_value_moves_the_drawing_off_it() {
    let mut history = a_rectangle();
    // The first value typed is what fixes what a world unit is worth. Ten
    // millimetres on a side already ten units long leaves the shape alone and
    // makes one unit one millimetre.
    history.push(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(0)),
        value: 10.0.into(),
        placement: None,
    });
    let clicked = DVec2::new(5.0, 10.0);
    raise(&mut history, clicked);

    history.push(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(1)),
        value: 2.0.into(),
        placement: None,
    });

    let state = PartState::rebuild(&history);
    let area = &state.sketches[0].regions()[0];
    assert!(
        !area.contains(clicked),
        "the shape has to have moved out from under the place clicked, or \
         this proves nothing",
    );
    // Nothing holds this rectangle down, so where the solver puts it is its
    // own business. What is held is that the matter raised is the area the
    // drawing encloses now, and not the one it enclosed at the click.
    let enclosed: f64 = area
        .face_triangles()
        .iter()
        .map(|[a, b, c]| (b - a).perp_dot(c - a).abs() * 0.5)
        .sum();
    assert!(
        (volume(&state.body) - enclosed * 4.0).abs() < 1.0,
        "{} raised from an area of {enclosed}",
        volume(&state.body),
    );
}

#[test]
fn rounding_a_corner_of_an_extruded_shape_keeps_the_matter() {
    let mut history = a_rectangle();
    raise(&mut history, DVec2::new(5.0, 10.0));

    history.push(Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::Between(SegmentId(0).into(), SegmentId(1).into())],
        radius: 2.0.into(),
        construction: false,
    });

    let state = PartState::rebuild(&history);
    let raised = volume(&state.body);
    let sliver = 2.0 * 2.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 4.0;
    assert!(
        (raised - (800.0 - sliver)).abs() < 1e-9 * 800.0,
        "the rounded corner takes its sliver off and nothing more: {raised}",
    );
}

#[test]
fn chamfering_a_corner_of_an_extruded_shape_keeps_the_matter() {
    let mut history = a_rectangle();
    raise(&mut history, DVec2::new(5.0, 10.0));

    history.push(Operation::Chamfer {
        sketch: 0,
        corners: vec![Corner::Between(SegmentId(0).into(), SegmentId(1).into())],
        mode: Chamfer::Equal(2.0).into(),
        construction: false,
    });

    let state = PartState::rebuild(&history);
    let raised = volume(&state.body);
    assert!(
        (raised - 792.0).abs() < 0.1,
        "the cut corner takes its sliver off and nothing more: {raised}",
    );
}

#[test]
fn dividing_a_border_of_an_extruded_shape_keeps_the_matter() {
    let mut history = a_rectangle();
    raise(&mut history, DVec2::new(5.0, 10.0));

    // A trait laid across one side, and both cut where they meet: the side
    // the area was named by becomes two traits, and both still bound it.
    history.push(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(5.0, -5.0)),
        end: PointRef::New(DVec2::new(5.0, -1.0)),
        construction: false,
    });
    history.push(Operation::MovePoint {
        sketch: 0,
        point: PointId(5),
        position: DVec2::new(5.0, 5.0),
        merged_into: None,
        let_go: false,
        on: Vec::new(),
    });
    history.push(Operation::Split {
        sketch: 0,
        segments: vec![SegmentId(0), SegmentId(4)],
        arcs: Vec::new(),
        at: DVec2::new(5.0, 0.0),
    });

    let state = PartState::rebuild(&history);
    assert!(
        (volume(&state.body) - 800.0).abs() < 1.0,
        "both pieces of the divided side still bound the area: {}",
        volume(&state.body),
    );
}

#[test]
fn erasing_a_border_of_an_extruded_shape_leaves_no_matter() {
    let mut history = a_rectangle();
    raise(&mut history, DVec2::new(5.0, 10.0));

    history.push(Operation::EraseMany {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });

    let state = PartState::rebuild(&history);
    assert_eq!(
        state.body.triangles().len(),
        0,
        "the area has lost a border: the step stands on nothing, rather than \
         quietly raising some other area",
    );
}

#[test]
fn an_area_drawn_after_the_click_is_not_the_one_that_was_clicked() {
    let mut history = a_rectangle();
    let clicked = DVec2::new(5.0, 10.0);
    raise(&mut history, clicked);

    // A smaller rectangle drawn inside the first, around the very place that
    // was clicked. The place now falls in the small one, which is innermost
    // and is what looking for the place again would find; the name says the
    // four traits that bounded what was really clicked, and the drawing has
    // left those bounding a shape with a hole in it.
    history.push(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(2.0, 5.0)),
        opposite: PointRef::New(DVec2::new(8.0, 15.0)),
        construction: false,
    });

    let state = PartState::rebuild(&history);
    let raised = volume(&state.body);
    assert!(
        (raised - 560.0).abs() < 1.0,
        "the ring of matter around the hole, 140 mm² four deep — not the \
         240 the small rectangle alone would give: {raised}",
    );
}

#[test]
fn dividing_a_border_two_areas_share_keeps_the_matter() {
    let mut history = History::default();
    history.push(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    history.push(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(20.0, 10.0)),
        construction: false,
    });
    // An upright straight through it, so the two halves share the bottom
    // trait, the top trait and the upright itself.
    history.push(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, -2.0)),
        end: PointRef::New(DVec2::new(10.0, 12.0)),
        construction: false,
    });
    history.push(Operation::Extrude {
        sketch: 0,
        areas: PartState::rebuild(&history).areas_at(0, &[DVec2::new(5.0, 5.0)]),
        distance: 4.0.into(),
        mode: ExtrusionMode::Add,
    });
    assert!((volume(&PartState::rebuild(&history).body) - 400.0).abs() < 1.0);

    history.push(Operation::Split {
        sketch: 0,
        segments: vec![SegmentId(0), SegmentId(4)],
        arcs: Vec::new(),
        at: DVec2::new(10.0, 0.0),
    });

    assert!(
        (volume(&PartState::rebuild(&history).body) - 400.0).abs() < 1.0,
        "the bottom trait was cut in two and only one piece borders this \
         half: asking for both would lose it, and asking for neither would \
         lose what a border means — {}",
        volume(&PartState::rebuild(&history).body),
    );
}

#[test]
fn a_revolution_follows_its_area_out_from_under_the_place_clicked() {
    let mut history = History::default();
    history.push(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    history.push(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(4.0, 0.0)),
        opposite: PointRef::New(DVec2::new(8.0, 6.0)),
        construction: false,
    });
    let clicked = DVec2::new(6.0, 3.0);
    history.push(Operation::Revolve {
        sketch: 0,
        areas: PartState::rebuild(&history).areas_at(0, &[clicked]),
        axis: RevolutionAxis::Sketch(SketchAxis::V),
        angle: 360.0.into(),
        mode: ExtrusionMode::Add,
    });
    let swept = volume(&PartState::rebuild(&history).body);
    assert!(swept > 1.0, "the ring was swept at all: {swept}");

    history.push(Operation::MoveMany {
        sketch: 0,
        points: (1..5).map(PointId).collect(),
        by: DVec2::new(40.0, 0.0),
    });

    let state = PartState::rebuild(&history);
    assert!(
        !state.sketches[0].regions()[0].contains(clicked),
        "the drawing has to have left the place clicked behind",
    );
    assert!(
        volume(&state.body) > swept,
        "a ring swept further out holds more than the one before it: \
         {swept} then {}",
        volume(&state.body),
    );
}

/// One file that never leaves the process.
#[derive(Default)]
struct OneFile(RefCell<Option<Vec<u8>>>);

impl Files for OneFile {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0
            .borrow()
            .clone()
            .ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        *self.0.borrow_mut() = Some(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        self.0.borrow().is_some()
    }
}

#[test]
fn a_revolution_keeps_its_matter_once_its_axis_trait_is_erased() {
    let mut document = PartDocument::new("part", Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, -10.0)),
        end: PointRef::New(DVec2::new(0.0, 10.0)),
        construction: true,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(3.0, 0.0)),
        opposite: PointRef::New(DVec2::new(5.0, 2.0)),
        construction: false,
    });
    document.apply(Operation::Revolve {
        sketch: 0,
        areas: document.areas_at(0, &[DVec2::new(4.0, 1.0)]),
        axis: RevolutionAxis::Segment(SegmentId(0)),
        angle: 360.0.into(),
        mode: ExtrusionMode::Add,
    });
    let ring = PI * (5.0 * 5.0 - 3.0 * 3.0) * 2.0;
    let assert_the_ring = |body: &Body, when: &str| {
        assert!(
            (volume(body) - ring).abs() < 1e-6 * ring,
            "{when}, the ring holds {}, not {ring}",
            volume(body),
        );
    };
    assert_the_ring(document.body(), "its axis still drawn");
    let traits = document.sketches()[0].live_segments().count();

    document.apply(Operation::EraseMany {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });

    assert_eq!(
        document.sketches()[0].live_segments().count(),
        traits - 1,
        "the fixture wants the axis gone from the drawing",
    );
    assert_the_ring(document.body(), "its axis erased, live");

    let files = OneFile::default();
    let path = Path::new("/parts/ring.lpart");
    document
        .save(&files, path, Utc::now())
        .expect("the part is saved");
    let reopened = PartDocument::load(&files, path).expect("the part opens again");
    // A part opens on its cache, which would answer without replaying a step.
    assert_the_ring(
        &PartState::rebuild(&reopened.history).body,
        "its axis erased, replayed from the file",
    );
}
