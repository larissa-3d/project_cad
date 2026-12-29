//! A fillet or a chamfer made while the part is read through an earlier step
//! goes in there, as a sketch or an extrusion does, and the steps after it
//! replay on top of it.
//!
//! Slice 1 of #1370, its criterion "A fillet and a chamfer can be inserted in
//! the middle of the history". The hand's half, « Congé » at the reading point,
//! is in `crates/app/tests/the_step_reader.rs`.
//!
//! The names asserted are those there are:
//! - `PartDocument::insert_after(key_step, Operation::Blend { .. })` puts the
//!   blend in after that key step, instead of at the end. Its edges are named on
//!   the part as `shown_through(key_step)` shows it. One the kernel declines
//!   there records nothing, drops nothing that could be redone, and comes back
//!   as `Outcome::BlendDeclined`, as from `apply`;
//! - a blend is still no key step: it stands on the key step before it, with the
//!   blends already there. So `shown_through(key_step)` shows them, where it
//!   used to hide them until the next key step, and `insert_after(key_step, ..)`
//!   puts anything in after them: what was just made is seen, and what is made
//!   next stands on it.
//!
//! What is held:
//! - the matter is that of the part drawn in that order from the start, and the
//!   later steps replay on it —
//!   `a_blend_put_in_gives_the_part_drawn_in_that_order_from_the_start`
//! - a step made next at the same place goes in after the blends —
//!   `what_is_put_in_next_at_the_same_step_goes_after_the_blends_there`
//! - read through its step, the blend is seen —
//!   `read_through_a_step_the_part_shows_the_blends_that_stand_on_it`
//! - a later step whose edge is gone is reported broken, not dropped —
//!   `a_later_blend_whose_edge_is_gone_is_said_broken_and_kept`
//! - declined — `a_blend_declined_where_it_is_put_in_records_nothing`
//! - undone and redone — `undo_takes_the_blend_out_and_redo_puts_it_back_in_its_place`
//! - saved — `a_part_with_a_blend_put_in_opens_as_it_was_saved_or_put_away`
//! - compacted — `compacting_keeps_the_blend_in_its_place`
//! - the numbers and the ranks the others are named by do not move —
//!   `what_the_other_steps_are_named_by_does_not_move`

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, SectionAsked, SideDrawing, StepKind};
use larissa_part::{ExtrusionMode, FileError, Files, Operation, Outcome, PartDocument, PointRef};
use larissa_sketch::WorkPlane;
use larissa_solid::{Body, EdgeName};

/// Planes and cylinders the exact kernel computes: what is left between two
/// replays of the same steps is rounding.
const EXACT: f64 = 1e-9;

const BLOCK: DVec3 = DVec3::new(30.0, 10.0, 20.0);
const SIZE: f64 = 2.0;

/// The block's extrusion, as the part counts its key steps.
const THE_BLOCK: usize = 1;

const BOTH: [BlendShape; 2] = [BlendShape::Fillet, BlendShape::Chamfer];

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
}

fn at_height(height: f64) -> WorkPlane {
    WorkPlane {
        origin: DVec3::new(0.0, 0.0, height),
        ..WorkPlane::XY
    }
}

/// A sketch on `plane`, a rectangle in it, and that rectangle raised.
fn raise(part: &mut PartDocument, plane: WorkPlane, [low, high]: [DVec2; 2], height: f64) {
    part.apply(Operation::CreateSketch { plane, on: None });
    raise_in_the_last_sketch(part, [low, high], height);
}

fn raise_in_the_last_sketch(part: &mut PartDocument, [low, high]: [DVec2; 2], height: f64) {
    let sketch = part.sketches().len() - 1;
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    });
    part.apply(Operation::Extrude {
        sketch,
        areas: part.areas_at(sketch, &[(low + high) / 2.0]),
        distance: height.into(),
        mode: ExtrusionMode::Add,
    });
}

/// A block 30 along X, 10 along Y, raised 20 from XY: key steps 0 and 1.
fn a_block() -> PartDocument {
    let mut part = PartDocument::new("Block", at_nine());
    raise(
        &mut part,
        WorkPlane::XY,
        [DVec2::ZERO, BLOCK.truncate()],
        BLOCK.z,
    );
    part
}

/// A boss across the middle of the block's top front edge, from 15 to 25: laid
/// after a blend of that edge it fills it there, laid before it cuts the edge
/// in two.
fn raise_a_boss_over_the_edge(part: &mut PartDocument) {
    raise(
        part,
        at_height(15.0),
        [DVec2::new(10.0, -3.0), DVec2::new(20.0, 3.0)],
        10.0,
    );
}

/// The one face facing `normal` whose plane stands `level` along it.
fn face(body: &Body, normal: DVec3, level: f64) -> usize {
    let faces: Vec<usize> = (0..body.faces_end())
        .filter(|face| {
            body.plane_of(*face).is_some_and(|plane| {
                plane.normal.distance(normal) < EXACT
                    && (plane.corners[0].dot(normal) - level).abs() < EXACT
            })
        })
        .collect();
    assert_eq!(
        faces.len(),
        1,
        "one face facing {normal} at {level}: {faces:?}"
    );
    faces[0]
}

/// The edge of the block's top towards that side.
fn the_top_edge(body: &Body, towards: DVec3, level: f64) -> EdgeName {
    let (top, side) = (
        face(body, DVec3::Z, BLOCK.z) as u32,
        face(body, towards, level) as u32,
    );
    let sides = [vec![top.min(side)], vec![top.max(side)]];
    let named: Vec<EdgeName> = body
        .edge_names()
        .into_iter()
        .filter(|name| name.between == sides)
        .collect();
    assert_eq!(named.len(), 1, "one edge between {top} and {side}");
    named[0].clone()
}

fn a_blend(edge: EdgeName, shape: BlendShape, size: f64) -> Operation {
    Operation::Blend {
        edges: vec![edge],
        shape,
        size: size.into(),
    }
}

fn of_the_front_edge(shape: BlendShape) -> Operation {
    a_blend(the_top_edge(a_block().body(), -DVec3::Y, 0.0), shape, SIZE)
}

fn of_the_back_edge(shape: BlendShape) -> Operation {
    a_blend(
        the_top_edge(a_block().body(), DVec3::Y, BLOCK.y),
        shape,
        SIZE,
    )
}

/// The block and the boss, then the front edge blended right after the block:
/// the part, and the number of the blend.
fn a_blend_put_in_before_the_boss(shape: BlendShape) -> (PartDocument, u32) {
    let mut part = a_block();
    raise_a_boss_over_the_edge(&mut part);
    let number = part.history.next_number();
    let outcome = part.insert_after(THE_BLOCK, of_the_front_edge(shape));
    assert_eq!(outcome, None, "{shape:?} put in after the block");
    (part, number)
}

fn faces_of(body: &Body) -> usize {
    (0..body.faces_end())
        .filter(|face| body.has_face(*face))
        .count()
}

/// What differs between `made` and `expected`, as sentences: nothing when they
/// hold the same matter.
fn how_the_bodies_differ(made: &Body, expected: &Body) -> Vec<String> {
    let mut wrong = Vec::new();
    if (made.volume() - expected.volume()).abs() > EXACT * expected.volume() {
        wrong.push(format!(
            "it holds {}, not {}",
            made.volume(),
            expected.volume()
        ));
    }
    if faces_of(made) != faces_of(expected) {
        wrong.push(format!(
            "it has {} faces, not {}",
            faces_of(made),
            faces_of(expected)
        ));
    }
    if made.drawn_edges().len() != expected.drawn_edges().len() {
        wrong.push(format!(
            "it draws {} edges, not {}",
            made.drawn_edges().len(),
            expected.drawn_edges().len(),
        ));
    }
    let bounds = |body: &Body| body.bounds().expect("some matter");
    let ((low, high), (wanted_low, wanted_high)) = (bounds(made), bounds(expected));
    if !(low.abs_diff_eq(wanted_low, EXACT) && high.abs_diff_eq(wanted_high, EXACT)) {
        wrong.push(format!(
            "it stands from {low} to {high}, not from {wanted_low} to {wanted_high}"
        ));
    }
    wrong
}

fn assert_alike(made: &Body, expected: &Body, what: &str) {
    let wrong = how_the_bodies_differ(made, expected);
    assert!(wrong.is_empty(), "{what}: {}", wrong.join(", "));
}

/// The kind of each step in effect, blends included, in the order of the part.
fn kinds(part: &PartDocument) -> Vec<StepKind> {
    let history = &part.history;
    history
        .steps()
        .iter()
        .filter(|step| {
            let opening = history.position_of(step.operations()[0]);
            opening.is_some_and(|at| at < history.applied())
        })
        .map(|step| step.kind())
        .collect()
}

fn through(part: &PartDocument, key_step: usize) -> Body {
    part.shown_through(&BTreeMap::new(), key_step).body
}

/// Whether both parts are made of the same steps and hold the same matter, read
/// through each key step and whole.
fn assert_the_same_part(made: &PartDocument, expected: &PartDocument, what: &str) {
    assert_eq!(kinds(made), kinds(expected), "{what}: its steps");
    for key_step in 0..expected.history.key_steps().count() {
        let wanted = through(expected, key_step);
        if wanted.is_empty() {
            assert!(
                through(made, key_step).is_empty(),
                "{what}: matter read through key step {key_step}",
            );
            continue;
        }
        assert_alike(
            &through(made, key_step),
            &wanted,
            &format!("{what}, read through key step {key_step}"),
        );
    }
    assert_alike(made.body(), expected.body(), what);
}

#[test]
fn a_blend_put_in_gives_the_part_drawn_in_that_order_from_the_start() {
    for shape in BOTH {
        let (part, number) = a_blend_put_in_before_the_boss(shape);

        let mut in_order = a_block();
        assert_eq!(in_order.apply(of_the_front_edge(shape)), None);
        raise_a_boss_over_the_edge(&mut in_order);

        assert_the_same_part(&part, &in_order, &format!("a {shape:?} put in"));
        assert_eq!(
            part.broken_steps().len(),
            0,
            "a {shape:?} put in: {number} or a step after it does not hold",
        );
    }
}

#[test]
fn what_is_put_in_next_at_the_same_step_goes_after_the_blends_there() {
    let (mut part, _) = a_blend_put_in_before_the_boss(BlendShape::Fillet);

    let on_the_back = of_the_back_edge(BlendShape::Chamfer);
    assert_eq!(part.insert_after(THE_BLOCK, on_the_back.clone()), None);
    part.insert_after(
        THE_BLOCK,
        Operation::CreateSketch {
            plane: WorkPlane::XZ,
            on: None,
        },
    );

    use StepKind::{Blend, Extrusion, Sketch};
    assert_eq!(
        kinds(&part),
        [Sketch, Extrusion, Blend, Blend, Sketch, Sketch, Extrusion],
        "a chamfer then a sketch put in after the block, where a fillet stands already",
    );
    let shapes: Vec<BlendShape> = part
        .history
        .replay_order()
        .into_iter()
        .filter_map(|(_, operation)| match operation {
            Operation::Blend { shape, .. } => Some(*shape),
            _ => None,
        })
        .collect();
    assert_eq!(
        shapes,
        [BlendShape::Fillet, BlendShape::Chamfer],
        "the chamfer put in second is replayed before the fillet put in first",
    );

    let mut in_order = a_block();
    in_order.apply(of_the_front_edge(BlendShape::Fillet));
    in_order.apply(on_the_back);
    raise_a_boss_over_the_edge(&mut in_order);
    assert_alike(part.body(), in_order.body(), "the two blends put in");
}

#[test]
fn read_through_a_step_the_part_shows_the_blends_that_stand_on_it() {
    let (part, _) = a_blend_put_in_before_the_boss(BlendShape::Fillet);

    let mut rounded = a_block();
    rounded.apply(of_the_front_edge(BlendShape::Fillet));

    assert_alike(
        &through(&part, THE_BLOCK),
        rounded.body(),
        "read through the block, the fillet put in after it",
    );
    assert!(
        through(&part, 0).is_empty(),
        "read through the block's sketch, the part already holds matter",
    );
}

#[test]
fn a_later_blend_whose_edge_is_gone_is_said_broken_and_kept() {
    let mut part = a_block();
    raise(
        &mut part,
        WorkPlane::XY,
        [DVec2::new(40.0, 0.0), DVec2::new(50.0, 10.0)],
        5.0,
    );
    let later = part.history.next_number();
    assert_eq!(part.apply(of_the_front_edge(BlendShape::Fillet)), None);
    let before = part.clone();
    assert!(
        part.broken_steps().is_empty(),
        "the fixture wants every step to hold before the chamfer is put in",
    );

    let outcome = part.insert_after(THE_BLOCK, of_the_front_edge(BlendShape::Chamfer));

    assert_eq!(outcome, None, "the chamfer put in is built");
    assert_eq!(
        part.broken_steps().into_iter().collect::<Vec<_>>(),
        [later],
        "the steps said broken, the fillet of the same edge being {later}",
    );
    assert!(
        part.since(&before)
            .broken
            .contains(&larissa_part::Broken::Operation(later)),
        "what the insertion did besides does not say it broke the fillet: {:?}",
        part.since(&before),
    );
    use StepKind::{Blend, Extrusion, Sketch};
    assert_eq!(
        kinds(&part),
        [Sketch, Extrusion, Blend, Sketch, Extrusion, Blend],
        "the fillet that lost its edge is still a step of the part",
    );

    let mut chamfered = a_block();
    chamfered.apply(of_the_front_edge(BlendShape::Chamfer));
    raise(
        &mut chamfered,
        WorkPlane::XY,
        [DVec2::new(40.0, 0.0), DVec2::new(50.0, 10.0)],
        5.0,
    );
    assert_alike(
        part.body(),
        chamfered.body(),
        "the chamfer put in, the fillet doing nothing",
    );
}

#[test]
fn a_blend_declined_where_it_is_put_in_records_nothing() {
    let mut part = a_block();
    raise_a_boss_over_the_edge(&mut part);
    let (top, side) = (
        face(part.body(), DVec3::Z, 25.0) as u32,
        face(part.body(), -DVec3::Y, 3.0) as u32,
    );
    let sides = [vec![top.min(side)], vec![top.max(side)]];
    let of_the_boss = part
        .body()
        .edge_names()
        .into_iter()
        .find(|name| name.between == sides)
        .expect("the boss's top front edge");
    raise(
        &mut part,
        WorkPlane::XY,
        [DVec2::new(40.0, 0.0), DVec2::new(50.0, 10.0)],
        5.0,
    );
    part.undo();
    let before = part.clone();

    let outcome = part.insert_after(THE_BLOCK, a_blend(of_the_boss, BlendShape::Fillet, SIZE));

    assert!(
        matches!(outcome, Some(Outcome::BlendDeclined(_))),
        "an edge of the boss, which comes after, rounded right after the block: {outcome:?}",
    );
    assert_eq!(part.history, before.history, "the declined fillet left");
    assert!(
        part.history.can_redo(),
        "what was undone can no longer be redone"
    );
    assert_alike(part.body(), before.body(), "the fillet declined");
    assert!(part.broken_steps().is_empty(), "a step is said broken");
}

#[test]
fn undo_takes_the_blend_out_and_redo_puts_it_back_in_its_place() {
    for shape in BOTH {
        let mut without = a_block();
        raise_a_boss_over_the_edge(&mut without);
        let (mut part, _) = a_blend_put_in_before_the_boss(shape);
        let with = part.clone();
        use StepKind::{Blend, Extrusion, Sketch};
        assert_eq!(
            kinds(&part),
            [Sketch, Extrusion, Blend, Sketch, Extrusion],
            "the {shape:?} was not put in after the block",
        );

        part.undo();
        assert_the_same_part(&part, &without, &format!("the {shape:?} undone"));
        part.redo();
        assert_the_same_part(&part, &with, &format!("the {shape:?} redone"));
    }
}

/// Files that never leave the process.
#[derive(Default)]
struct Memory(RefCell<HashMap<PathBuf, Vec<u8>>>);

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }
}

#[test]
fn a_part_with_a_blend_put_in_opens_as_it_was_saved_or_put_away() {
    let (part, number) = a_blend_put_in_before_the_boss(BlendShape::Fillet);
    let steps = kinds(&part);
    assert_eq!(steps[2], StepKind::Blend, "the fillet is not in its place");
    let mut undone = part.clone();
    undone.undo();
    let files = Memory::default();
    let (saved, put_away) = (Path::new("/saved.lpart"), Path::new("/put-away.lpart"));
    part.save(&files, saved, at_nine()).expect("saved");
    part.put_away(&files, put_away, at_nine())
        .expect("put away");

    for path in [saved, put_away] {
        let mut opened = PartDocument::load(&files, path).expect("the part opens");
        let what = format!("opened from {path:?}");
        assert_the_same_part(&opened, &part, &what);
        assert!(
            matches!(opened.raised_as(number), Some(Operation::Blend { .. })),
            "{what}: {number} no longer names the fillet",
        );
        opened.undo();
        assert_the_same_part(&opened, &undone, &format!("{what} and undone"));
    }
}

#[test]
fn compacting_keeps_the_blend_in_its_place() {
    let (mut part, _) = a_blend_put_in_before_the_boss(BlendShape::Chamfer);
    let before = part.clone();
    assert_eq!(
        kinds(&part)[2],
        StepKind::Blend,
        "the chamfer is not in its place"
    );

    part.compact_history();

    assert_the_same_part(&part, &before, "the part compacted");
}

/// The block, the boss, a section along XZ, and a sketch on the boss's top with
/// a peg raised on it: what every other step is named by.
fn a_part_with_everything_named_after_the_block() -> PartDocument {
    let mut part = a_block();
    raise_a_boss_over_the_edge(&mut part);
    part.apply(Operation::SaveSection(SectionAsked {
        plane: WorkPlane::XZ,
        on: None,
        offset: 5.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }));
    let top = face(part.body(), DVec3::Z, 25.0);
    let offered = part.body().plane_of(top).expect("a flat face");
    let up = DVec3::Y;
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::from_face(&offered.corners, offered.normal, up),
        on: Some(FaceAnchor { face: top, up }),
    });
    raise_in_the_last_sketch(&mut part, [DVec2::splat(-1.0), DVec2::splat(1.0)], 4.0);
    part
}

#[test]
fn what_the_other_steps_are_named_by_does_not_move() {
    let mut part = a_part_with_everything_named_after_the_block();
    let before = part.clone();
    let blend = part.history.next_number();

    part.insert_after(THE_BLOCK, of_the_front_edge(BlendShape::Fillet));

    assert_eq!(
        kinds(&part)[2],
        StepKind::Blend,
        "the fillet is not in its place"
    );
    let operations = before.history.operations().len();
    assert_eq!(
        &part.history.operations()[..operations],
        before.history.operations(),
        "an operation already made was moved or rewritten",
    );
    for position in 0..operations {
        assert_eq!(
            part.history.number_at(position),
            before.history.number_at(position),
            "the number of the operation at {position}",
        );
    }
    assert_eq!(part.history.number_at(operations), Some(blend));
    for sketch in 0..before.sketches().len() {
        assert_eq!(
            part.sketch_number(sketch),
            before.sketch_number(sketch),
            "the number of sketch {sketch}"
        );
        assert_eq!(
            part.history.key_step_of_sketch(sketch),
            before.history.key_step_of_sketch(sketch),
            "the key step of sketch {sketch}, a blend being none",
        );
        let (now, then) = (
            part.sketches()[sketch].plane,
            before.sketches()[sketch].plane,
        );
        assert!(
            now.origin.distance(then.origin) < EXACT
                && now.normal().distance(then.normal()) < EXACT,
            "sketch {sketch} moved from {then:?} to {now:?}",
        );
    }
    assert_eq!(
        part.history.key_step_of_section(0),
        before.history.key_step_of_section(0),
        "the key step of the section",
    );
    assert!(!part.is_adrift(2), "the sketch on the boss lost its face");
    let ends = part.body().bounds().expect("matter").1.z;
    assert!(
        (ends - 29.0).abs() < EXACT,
        "the peg on the boss's top ends at {ends}, not at 29",
    );
}
