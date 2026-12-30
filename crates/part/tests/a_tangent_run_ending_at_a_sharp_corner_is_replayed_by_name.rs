//! A teardrop, and a plate with one corner left sharp, drawn as the application
//! draws them and raised; the run of tangent edges round their top, which ends
//! at that sharp corner, chamfered or rounded by the name of one of its edges
//! and replayed.
//!
//! The fixture `tests/fixtures/a_plate_whose_blend_ends_at_a_sharp_corner.lpart`
//! was written by `PartDocument::put_away` at af81d2d1, before such a run was
//! blended: `the_part_the_fixture_was_saved_from` with a chamfer of 0.8, its
//! blend declined there. It holds that geometry with the design, and is never
//! to be written again.
//!
//! Closes #1467 — the whole transcription is in
//! `crates/solid/tests/a_tangent_run_ending_at_a_sharp_corner_is_chamfered_or_rounded_whole.rs`;
//! these are the part's.
//! - The top edge of the teardrop is rounded and chamfered along the whole run,
//!   replayed by name as its height and its value change, reduced or declined
//!   and back, the faces after it keeping their numbers —
//!   `a_teardrop_s_blend_is_read_again_and_what_is_laid_after_it_keeps_its_face_and_its_edge`
//! - The same for a rounded rectangle with one corner left sharp —
//!   `a_plate_with_one_sharp_corner_is_blended_again_as_its_rounds_change_and_once_opened`
//! - A later blend of another edge of that run is told lost —
//!   `a_later_blend_of_another_edge_of_the_run_is_told_lost_and_the_body_stands_without_it`
//! - A part saved with such a step declined opens with it built —
//!   `a_part_saved_while_such_a_blend_was_declined_opens_with_it_built`

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::path::{Path, PathBuf};

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, Operation, PointRef};
use larissa_part::{
    ExtrusionMode, FileError, Files, Formula, Outcome, PartDocument, VariableChange, VariableId,
};
use larissa_sketch::{ArcId, Constraint, Corner, LaidFrom, SegmentId, WorkPlane};
use larissa_solid::{Body, Declined, EdgeName};

/// The drawing is solved within a billionth of its size: what a volume is held
/// to is ten times that.
const SOLVED: f64 = 1e-8;

/// How near a level or a length a point or an edge is taken to be at it.
const NEAR: f64 = 1e-6;

const HIGH: f64 = 6.0;
const CORNER: f64 = 3.0;
const SIZE: f64 = 0.8;

const SHAPES: [BlendShape; 2] = [BlendShape::Chamfer, BlendShape::Fillet];

/// The variables the parts are drawn with.
const HEIGHT: usize = 0;
const ROUND: usize = 1;
const BLEND: usize = 2;
const NAMES: [&str; 3] = ["height", "corner", "blend"];

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-30T09:00:00Z".parse().expect("a date")
}

fn read(part: &PartDocument, variable: usize) -> Formula {
    let name = NAMES[variable];
    part.variables().read(name).expect("the variable reads")
}

fn set(part: &mut PartDocument, variable: usize, value: f64) {
    part.apply(Operation::Variable(VariableChange::Edited {
        variable: VariableId(variable),
        name: NAMES[variable].to_string(),
        formula: Formula::Number(value),
    }));
}

fn a_part_with_its_variables(name: &str) -> PartDocument {
    let mut part = PartDocument::new(name, at_nine());
    for (name, value) in NAMES.into_iter().zip([HIGH, CORNER, SIZE]) {
        part.apply(Operation::Variable(VariableChange::Added {
            name: name.to_string(),
            formula: Formula::Number(value),
        }));
    }
    part
}

fn sketch_on(part: &mut PartDocument, plane: WorkPlane) -> usize {
    part.apply(Operation::CreateSketch { plane, on: None });
    part.sketches().len() - 1
}

fn raise(part: &mut PartDocument, sketch: usize, inside: DVec2, distance: Formula) {
    let areas = part.areas_at(sketch, &[inside]);
    assert_eq!(areas.len(), 1, "one area to raise");
    let outcome = part.apply(Operation::Extrude {
        sketch,
        areas,
        distance,
        mode: ExtrusionMode::Add,
    });
    assert_eq!(outcome, None, "raised");
}

/// An outline: how long it is, what it encloses, how far its arcs turn in all,
/// and `2·cot(θ/2)` for the inside angle θ of its tip.
struct Outline {
    around: f64,
    encloses: f64,
    turning: f64,
    tip: f64,
}

impl Outline {
    fn raised(&self, high: f64) -> f64 {
        self.encloses * high
    }

    /// What a blend of `size` takes off the whole run: its section along each
    /// edge, by Pappus on the arcs, each line stopped at the tip on the plane
    /// halving the corner.
    fn taken_off(&self, shape: BlendShape, size: f64) -> f64 {
        let (area, moment) = match shape {
            BlendShape::Chamfer => (size.powi(2) / 2.0, size.powi(3) / 6.0),
            BlendShape::Fillet => (
                size.powi(2) * (1.0 - PI / 4.0),
                size.powi(3) * (10.0 - 3.0 * PI) / 12.0,
            ),
        };
        area * self.around - (self.turning + self.tip) * moment
    }
}

/// Two lines of 20 from the tip, at 3 for 4, and an arc of 15.
fn the_teardrop() -> Outline {
    let turning = TAU - 2.0 * 0.6f64.acos();
    Outline {
        around: 40.0 + 15.0 * turning,
        encloses: 300.0 + 112.5 * turning,
        turning,
        tip: 8.0 / 3.0,
    }
}

/// 20 by 16, three corners rounded by `corner`.
fn the_plate(corner: f64) -> Outline {
    Outline {
        around: 72.0 - 3.0 * (2.0 - PI / 2.0) * corner,
        encloses: 320.0 - 3.0 * (1.0 - PI / 4.0) * corner * corner,
        turning: 3.0 * PI / 2.0,
        tip: 2.0,
    }
}

/// Lines and an arc held tangent, raised by `height`.
fn a_teardrop() -> PartDocument {
    let mut part = a_part_with_its_variables("Teardrop");
    let sketch = sketch_on(&mut part, WorkPlane::XY);
    let [tip, up, down] = [[35.0, 20.0], [19.0, 32.0], [19.0, 8.0]].map(DVec2::from);
    part.apply(Operation::AddSegment {
        sketch,
        start: PointRef::New(tip),
        end: PointRef::New(up),
        construction: false,
    });
    let first = part.sketches()[sketch].segments()[0];
    part.apply(Operation::AddSegment {
        sketch,
        start: PointRef::New(down),
        end: PointRef::Existing(first.start),
        construction: false,
    });
    let second = part.sketches()[sketch].segments()[1];
    part.apply(Operation::AddArc {
        sketch,
        center: PointRef::New(DVec2::new(10.0, 20.0)),
        start: PointRef::Existing(first.end),
        end: PointRef::Existing(second.start),
        construction: false,
    });
    for segment in [0, 1] {
        let outcome = part.apply(Operation::Constrain {
            sketch,
            constraint: Constraint::ArcTangent {
                arc: ArcId(0),
                segment: SegmentId(segment),
                at: None,
                from: LaidFrom::Curve,
            },
        });
        assert_eq!(outcome, None, "the arc is held tangent to line {segment}");
    }
    let height = read(&part, HEIGHT);
    raise(&mut part, sketch, DVec2::new(10.0, 20.0), height);
    holds(&part, the_teardrop().raised(HIGH), "before any blend");
    part
}

/// A rectangle 20 by 16 raised by `height`, its corners sharp.
fn a_sharp_plate() -> (PartDocument, usize) {
    let mut part = a_part_with_its_variables("Plate");
    let sketch = sketch_on(&mut part, WorkPlane::XY);
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(20.0, 16.0)),
        construction: false,
    });
    let height = read(&part, HEIGHT);
    raise(&mut part, sketch, DVec2::splat(8.0), height);
    (part, sketch)
}

/// Rounds in the sketch, by `corner`, every corner but the one at the origin.
fn three_corners_rounded(part: &mut PartDocument, sketch: usize) {
    let drawn = &part.sketches()[sketch];
    let corners: Vec<Corner> = (drawn.segments().iter())
        .map(|side| side.start)
        .filter(|&corner| drawn.points()[corner.0].length() > 1.0)
        .map(Corner::At)
        .collect();
    assert_eq!(corners.len(), 3, "three corners to round");
    let radius = read(part, ROUND);
    part.apply(Operation::Fillet {
        sketch,
        corners,
        radius,
        construction: false,
    });
}

fn holds(part: &PartDocument, expected: f64, what: &str) {
    let volume = part.body().volume();
    assert!(
        part.body().is_exact() && (volume - expected).abs() <= SOLVED * expected,
        "{what}: it holds {volume}, where the arithmetic gives {expected}"
    );
}

/// The edges drawn at `level` along `normal`, each with its length.
fn edges_at(body: &Body, normal: DVec3, level: f64) -> Vec<(EdgeName, f64)> {
    (body.drawn_edges().into_iter())
        .filter(|edge| (edge.points.iter()).all(|point| (point.dot(normal) - level).abs() < NEAR))
        .map(|edge| {
            let length = body.length_of(&edge.name).expect("the edge has a length");
            (edge.name, length)
        })
        .collect()
}

/// Lays a blend of the variable `blend` on `edges` and hands back the number
/// of its step, built.
fn blended(part: &mut PartDocument, edges: &[EdgeName], shape: BlendShape, what: &str) -> u32 {
    let size = read(part, BLEND);
    let outcome = part.apply(Operation::Blend {
        edges: edges.to_vec(),
        shape,
        size,
    });
    assert_eq!(outcome, None, "{what}: the blend is built");
    part.history.steps().last().expect("a step").operations()[0]
}

/// Holds what the step says of a value the outline does not give, and nothing
/// where they give it.
fn says_it_was_reduced(part: &PartDocument, step: u32, [asked, most]: [f64; 2], what: &str) {
    assert_eq!(part.declined_because(step), None, "{what}");
    match part.reduced_at(step) {
        None => assert!(
            asked <= most + NEAR,
            "{what}: reduced, and it does not say so"
        ),
        Some(reduced) => assert!(
            asked > most && reduced.asked == asked && (reduced.taken - most).abs() < NEAR,
            "{what}: {reduced:?}"
        ),
    }
}

#[derive(Default)]
struct Memory(RefCell<HashMap<PathBuf, Vec<u8>>>);

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        let files = self.0.borrow();
        let held = files.get(path).cloned();
        held.ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        let mut files = self.0.borrow_mut();
        files.insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }
}

/// The one face facing up at `level`, further along X than `from`.
fn level_face(body: &Body, level: f64, from: f64) -> usize {
    let faces: Vec<usize> = (0..body.faces_end())
        .filter(|&face| {
            body.plane_of(face).is_some_and(|plane| {
                plane.normal.distance(DVec3::Z) < NEAR
                    && (plane.corners.iter()).all(|at| (at.z - level).abs() < NEAR && at.x > from)
            })
        })
        .collect();
    let [face] = faces[..] else {
        panic!("one face up at {level} past x = {from}, where {faces:?} are");
    };
    face
}

/// A block 5 by 5 beside the part, 9 high.
const BESIDE: [f64; 2] = [40.0, 45.0];
const BESIDE_HIGH: f64 = 9.0;

/// What it holds once chamfered.
const BESIDE_HOLDS: f64 = 5.0 * 5.0 * BESIDE_HIGH - 2.5;

fn a_block_beside(part: &mut PartDocument) -> (u32, usize) {
    let sketch = sketch_on(part, WorkPlane::XY);
    let [low, high] = BESIDE;
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::new(low, 0.0)),
        opposite: PointRef::New(DVec2::new(high, 5.0)),
        construction: false,
    });
    let inside = DVec2::new(low + 1.0, 1.0);
    raise(part, sketch, inside, BESIDE_HIGH.into());
    let front = (part.body().drawn_edges().into_iter())
        .find(|edge| {
            (edge.points.iter()).all(|at| {
                (at.z - BESIDE_HIGH).abs() < NEAR && at.y.abs() < NEAR && at.x > low - 1.0
            })
        })
        .expect("the block's top front edge");
    let outcome = part.apply(Operation::Blend {
        edges: vec![front.name],
        shape: BlendShape::Chamfer,
        size: 1.0.into(),
    });
    assert_eq!(outcome, None, "the block beside is chamfered");
    let chamfer = part.history.steps().last().expect("a step").operations()[0];
    let face = level_face(part.body(), BESIDE_HIGH, low - 1.0);
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: Some(FaceAnchor { face, up: DVec3::Y }),
    });
    (chamfer, part.sketches().len() - 1)
}

fn a_sketch_on_the_top(part: &mut PartDocument) -> usize {
    let face = level_face(part.body(), HIGH, -100.0);
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: Some(FaceAnchor { face, up: DVec3::Y }),
    });
    part.sketches().len() - 1
}

/// Holds each sketch on the face at its level.
fn stand_at(part: &PartDocument, sketches: [(usize, f64); 2], what: &str) {
    for (sketch, level) in sketches {
        let plane = part.sketches()[sketch].plane;
        assert!(
            !part.is_adrift(sketch) && (plane.origin.z - level).abs() < NEAR,
            "{what}: the sketch on the face at {level} stands at {}",
            plane.origin
        );
    }
}

#[test]
fn a_teardrop_s_blend_is_read_again_and_what_is_laid_after_it_keeps_its_face_and_its_edge() {
    let outline = the_teardrop();
    let edges = edges_at(a_teardrop().body(), DVec3::Z, HIGH);
    assert_eq!(edges.len(), 3, "the teardrop's top has three edges");
    for shape in SHAPES {
        for (name, length) in &edges {
            let what = format!("{shape:?} named by the edge {length} long");
            let mut part = a_teardrop();
            let before = part.body().faces_end();
            let run = blended(&mut part, std::slice::from_ref(name), shape, &what);
            assert_eq!(
                part.body().faces_end(),
                before + 1,
                "{what}: the run answers to the one number a step of one edge keeps"
            );
            let on_the_top = a_sketch_on_the_top(&mut part);
            let (chamfer, on_the_block) = a_block_beside(&mut part);

            // Its round is 15: a blend of that leaves nothing of the top.
            for (high, size, most) in [
                (HIGH, SIZE, Some(HIGH)),
                (HIGH, 5.9, Some(HIGH)),
                (HIGH, 7.5, Some(HIGH)),
                (20.0, 14.0, Some(20.0)),
                (20.0, 16.0, None),
                (HIGH, SIZE, Some(HIGH)),
                (2.5, 40.0, Some(2.5)),
                (20.0, 15.0, None),
                (3.0, 1.2, Some(3.0)),
            ] {
                set(&mut part, HEIGHT, high);
                set(&mut part, BLEND, size);
                let what = format!("{what}, {high} high, by {size}");
                let gone = match most {
                    Some(most) => {
                        says_it_was_reduced(&part, run, [size, most], &what);
                        outline.taken_off(shape, size.min(most))
                    }
                    None => {
                        let declined = part.declined_because(run);
                        assert_eq!(declined, Some(Declined::Unsupported), "{what}");
                        0.0
                    }
                };
                assert_eq!(part.declined_because(chamfer), None, "{what}: after it");
                holds(&part, outline.raised(high) - gone + BESIDE_HOLDS, &what);
                let sketches = [(on_the_top, high), (on_the_block, BESIDE_HIGH)];
                stand_at(&part, sketches, &what);
            }
        }
    }
}

#[test]
fn a_plate_with_one_sharp_corner_is_blended_again_as_its_rounds_change_and_once_opened() {
    let files = Memory::default();
    let path = Path::new("/parts/Plate.lpart");
    let (mut plate, sketch) = a_sharp_plate();
    three_corners_rounded(&mut plate, sketch);
    holds(&plate, the_plate(CORNER).raised(HIGH), "before any blend");
    let edges = edges_at(plate.body(), DVec3::Z, HIGH);
    assert_eq!(edges.len(), 7, "the plate's top has seven edges");
    for shape in SHAPES {
        for (name, length) in &edges {
            let what = format!("{shape:?} named by an edge {length} long");
            let mut part = plate.clone();
            let run = blended(&mut part, std::slice::from_ref(name), shape, &what);
            for (high, corner, size) in [
                (HIGH, CORNER, SIZE),
                (HIGH, 5.5, 4.0),
                (HIGH, 1.1, 4.0),
                (2.0, CORNER, 4.0),
                (HIGH, CORNER, SIZE),
            ] {
                set(&mut part, HEIGHT, high);
                set(&mut part, ROUND, corner);
                set(&mut part, BLEND, size);
                let what = format!("{what}, {high} high, rounded by {corner}, by {size}");
                let most = high.min(corner);
                says_it_was_reduced(&part, run, [size, most], &what);
                let outline = the_plate(corner);
                let left = outline.raised(high) - outline.taken_off(shape, size.min(most));
                holds(&part, left, &what);
            }

            part.save(&files, path, at_nine()).expect("it is written");
            let opened = PartDocument::load(&files, path).expect("it opens");
            assert_eq!(opened.declined_because(run), None, "{what}, opened again");
            let outline = the_plate(CORNER);
            let left = outline.raised(HIGH) - outline.taken_off(shape, SIZE);
            holds(&opened, left, &format!("{what}, opened again"));
            assert_eq!(
                opened.body().edge_names(),
                part.body().edge_names(),
                "{what}: its edges named as the step left them"
            );
        }
    }
}

/// The plate's front top edge chamfered while its corners were sharp, then
/// three of them rounded in its sketch, which leaves that edge in a run ending
/// at the fourth; and after that a sketch on its top, and a block beside. With
/// the blend's step, the sketch on the top, the block's chamfer and the sketch
/// on it.
fn the_part_the_fixture_was_saved_from() -> (PartDocument, [u32; 2], [usize; 2]) {
    let (mut part, sketch) = a_sharp_plate();
    let front = (part.body().drawn_edges().into_iter())
        .find(|edge| (edge.points.iter()).all(|at| at.y.abs() < NEAR && at.z > HIGH - NEAR))
        .expect("the plate's top front edge");
    let run = blended(
        &mut part,
        &[front.name],
        BlendShape::Chamfer,
        "the front alone",
    );
    three_corners_rounded(&mut part, sketch);
    let on_the_top = a_sketch_on_the_top(&mut part);
    let (chamfer, on_the_block) = a_block_beside(&mut part);
    (part, [run, chamfer], [on_the_top, on_the_block])
}

/// Two edges of the top chamfered apart while the corners were sharp: once the
/// rounds make one run of both, the first step goes round it all and the edge
/// the second named is gone.
#[test]
fn a_later_blend_of_another_edge_of_the_run_is_told_lost_and_the_body_stands_without_it() {
    for shape in SHAPES {
        let what = format!("{shape:?}");
        let (mut part, sketch) = a_sharp_plate();
        let at_the = |part: &PartDocument, side: f64| {
            let level = |at: &DVec3| (at.y - side).abs() < NEAR && at.z > HIGH - NEAR;
            let edges = part.body().drawn_edges().into_iter();
            let mut found = edges.filter(|edge| edge.points.iter().all(level));
            found.next().expect("a top edge along X").name
        };
        let [front, back] = [0.0, 16.0].map(|side| at_the(&part, side));
        let run = blended(&mut part, &[front], shape, &what);
        let later = blended(&mut part, &[back], shape, &what);
        three_corners_rounded(&mut part, sketch);

        let outline = the_plate(CORNER);
        let left = outline.raised(HIGH) - outline.taken_off(shape, SIZE);
        assert_eq!(part.declined_because(run), None, "{what}: the run");
        let declined = part.declined_because(later);
        assert!(
            matches!(declined, Some(Declined::Lost(_))),
            "{what}: the later blend, {declined:?}"
        );
        holds(&part, left, &what);

        let (mut part, sketch) = a_sharp_plate();
        three_corners_rounded(&mut part, sketch);
        let edges = edges_at(part.body(), DVec3::Z, HIGH);
        blended(&mut part, &[edges[0].0.clone()], shape, &what);
        for (name, length) in &edges {
            let outcome = part.apply(Operation::Blend {
                edges: vec![name.clone()],
                shape,
                size: 0.2.into(),
            });
            assert!(
                matches!(outcome, Some(Outcome::BlendDeclined(Declined::Lost(_)))),
                "{what}: the edge {length} long blended again, {outcome:?}"
            );
            holds(&part, left, &what);
        }
    }
}

struct Fixture;

impl Files for Fixture {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(|_| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, _bytes: &[u8]) -> Result<(), FileError> {
        panic!("a fixture is never written again, and {path:?} was about to be")
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

/// Opened as it is, then compared with the same part made now.
#[test]
fn a_part_saved_while_such_a_blend_was_declined_opens_with_it_built() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/a_plate_whose_blend_ends_at_a_sharp_corner.lpart");
    let opened = PartDocument::load(&Fixture, &path)
        .unwrap_or_else(|err| panic!("the part saved before no longer opens: {err:?}"));
    let (made, [run, chamfer], [on_the_top, on_the_block]) = the_part_the_fixture_was_saved_from();
    let outline = the_plate(CORNER);
    let gone = outline.taken_off(BlendShape::Chamfer, SIZE);
    for (part, what) in [(&opened, "opened"), (&made, "made now")] {
        let sketches = [(on_the_top, HIGH), (on_the_block, BESIDE_HIGH)];
        stand_at(part, sketches, what);
        assert_eq!(
            part.declined_because(chamfer),
            None,
            "{what}: the step after"
        );
        assert_eq!(part.declined_because(run), None, "{what}: the run's step");
        holds(part, outline.raised(HIGH) - gone + BESIDE_HOLDS, what);
    }
}
