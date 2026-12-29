//! A plate drawn as the application draws one — a rectangle whose corners are
//! rounded in the sketch, or lines and arcs its rules hold tangent — raised, and
//! the closed run of tangent edges round its top chamfered or rounded by the
//! name of one of them.
//!
//! Closes #1403 — the whole transcription is in
//! `crates/solid/tests/a_closed_run_of_tangent_edges_is_chamfered_or_rounded_whole.rs`;
//! this is the part's criterion.
//! - The step replays by name, also after the height of the block or the
//!   radius of its corners is changed —
//!   `a_blend_named_by_a_line_or_an_arc_of_a_sketched_plate_follows_its_height_and_its_corners`,
//!   on the three planes, and through the file by
//!   `a_plate_blended_by_the_name_of_one_edge_opens_again_as_it_was_saved_or_put_away`;
//!   on the rounds a sketch lays between slanted sides by
//!   `a_blend_goes_round_a_plate_of_slanted_sides_rounded_in_the_sketch`,
//!   and on lines and arcs its rules hold tangent by
//!   `a_blend_goes_round_a_slot_of_lines_and_arcs_held_tangent_and_dimensioned`
//! - What must not break: the run answers to one number, so that a later step
//!   keeps the face and the edge it named whatever becomes of the run —
//!   `what_is_laid_after_a_blended_run_keeps_its_face_and_its_edge_as_the_run_is_changed_or_declined`
//!   and `the_foot_of_a_plate_blended_after_its_top_stays_blended_as_the_top_s_blend_is_changed`
//!
//! Closes #1417 — the whole transcription is in
//! `crates/solid/tests/a_run_asked_for_more_than_its_least_corner_is_blended_at_that_corner_s_radius.rs`;
//! this is the part's criterion.
//! - The step replays by name, the limit read again when the corners change —
//!   `a_blend_wider_than_the_plate_s_corners_is_reduced_to_them_and_read_again_as_they_change`,
//!   which holds what the step says it was reduced to, on two planes and
//!   through the file; and a sketch on the flat top keeps its face on both
//!   sides of the limit, by
//!   `what_is_laid_after_a_blended_run_keeps_its_face_and_its_edge_as_the_run_is_changed_or_declined`
//!
//! Closes #1423 — the whole transcription is in
//! `crates/solid/tests/a_run_asked_for_more_than_its_walls_height_is_blended_down_to_its_foot.rs`;
//! this is the part's criterion.
//! - The faces after the step keep their numbers, though the walls are gone,
//!   and the step replays when the height changes, both ways across the limit —
//!   `a_blend_higher_than_the_plate_is_reduced_to_its_height_and_read_again_as_it_changes`;
//!   a sketch on the flat top and the steps after keep theirs by
//!   `what_is_laid_after_a_blended_run_keeps_its_face_and_its_edge_as_the_run_is_changed_or_declined`;
//!   what named a wall is adrift or lost, and never moved, by
//!   `a_sketch_on_a_wall_is_adrift_while_the_blend_takes_it_whole` and
//!   `the_foot_of_a_plate_blended_after_its_top_stays_blended_as_the_top_s_blend_is_changed`
//!
//! Closes #1431 — the whole transcription is in
//! `crates/solid/tests/a_key_asked_for_more_than_half_its_width_is_blended_until_its_top_is_gone.rs`;
//! this is the part's criterion.
//! - The step replays when the width changes across the limit, both ways; a
//!   sketch on the top that is gone is told adrift —
//!   `a_key_s_blend_is_read_again_as_its_width_changes_and_a_sketch_on_its_top_is_adrift_while_it_is_gone`,
//!   with a block beside whose chamfer and whose sketch keep their edge and
//!   their face; and on a plate whose corners are rounded until its ends are
//!   half circles by
//!   `a_plate_rounded_into_a_key_is_blended_at_half_its_width`

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::path::{Path, PathBuf};

use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, ChamferAsked, CutAsked, CutChange, FaceAnchor, Operation, PointRef,
};
use larissa_part::{
    ExtrusionMode, FileError, Files, Formula, PartDocument, VariableChange, VariableId,
};
use larissa_sketch::{ArcId, Constraint, Corner, DimensionTarget, LaidFrom, SegmentId, WorkPlane};
use larissa_solid::{Body, Declined, EdgeName};

/// The drawing is solved within a billionth of its size: what a volume is held
/// to is ten times that.
const SOLVED: f64 = 1e-8;

/// How near a level or a length a point or an edge is taken to be at it.
const NEAR: f64 = 1e-6;

const LONG: f64 = 24.2;
const WIDE: f64 = 16.3;
const HIGH: f64 = 6.0;
const CORNER: f64 = 3.0;
const SIZE: f64 = 0.8;

const SHAPES: [BlendShape; 2] = [BlendShape::Chamfer, BlendShape::Fillet];

/// The variables the plate is drawn with.
const HEIGHT: usize = 0;
const ROUND: usize = 1;
const BLEND: usize = 2;
const NAMES: [&str; 3] = ["height", "corner", "blend"];

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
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

fn a_part_with_its_variables() -> PartDocument {
    let mut part = PartDocument::new("Plate", at_nine());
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

/// A rectangle drawn off the grid and dimensioned, 24.2 by 16.3, its four
/// corners rounded in one gesture by the variable `corner`, raised by
/// `height`.
fn a_plate(plane: WorkPlane) -> PartDocument {
    let mut part = a_part_with_its_variables();
    let sketch = sketch_on(&mut part, plane);
    let low = DVec2::new(-7.31, 2.17);
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low),
        opposite: PointRef::New(low + DVec2::new(LONG, 17.0)),
        construction: false,
    });
    for (side, length) in [(0, LONG), (1, WIDE)] {
        part.apply(Operation::SetDimension {
            sketch,
            target: DimensionTarget::Length(SegmentId(side)),
            value: length.into(),
            placement: None,
        });
    }
    let corners = (0..4)
        .map(|side| Corner::At(part.sketches()[sketch].segments()[side].start))
        .collect();
    let radius = read(&part, ROUND);
    part.apply(Operation::Fillet {
        sketch,
        corners,
        radius,
        construction: false,
    });
    let height = read(&part, HEIGHT);
    raise(&mut part, sketch, low + DVec2::splat(8.0), height);
    holds(&part, plate(HIGH, CORNER), "the plate before any blend");
    part
}

/// What the plate holds, `high` and its corners rounded by `corner`.
fn plate(high: f64, corner: f64) -> f64 {
    (LONG * WIDE - (4.0 - PI) * corner * corner) * high
}

/// What a blend of `size` takes off the run round an outline `around` long,
/// the matter within it: its section times the length the section's centroid
/// goes, by Pappus — `size` less far back a full turn takes `2π` times as much
/// off that length, whatever the outline.
fn taken_off(shape: BlendShape, size: f64, around: f64) -> f64 {
    let (area, back) = match shape {
        BlendShape::Chamfer => (size * size / 2.0, size / 3.0),
        BlendShape::Fillet => (
            size * size * (1.0 - PI / 4.0),
            size * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI),
        ),
    };
    area * (around - TAU * back)
}

/// How long the plate's outline is, its corners rounded by `corner`.
fn around(corner: f64) -> f64 {
    2.0 * (LONG + WIDE) - (8.0 - TAU) * corner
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

/// The eight edges of the plate's top, a line first and an arc second.
fn the_top_edges(part: &PartDocument, plane: WorkPlane) -> Vec<EdgeName> {
    let mut edges = edges_at(part.body(), plane.u.cross(plane.v), HIGH);
    assert_eq!(edges.len(), 8, "the plate's top has eight edges: {edges:?}");
    let arc = CORNER * FRAC_PI_2;
    edges.sort_by_key(|(_, length)| (length - arc).abs() < NEAR);
    edges.swap(1, 4);
    let lengths = edges.iter().map(|(_, length)| *length);
    let arcs = lengths.filter(|length| (length - arc).abs() < NEAR);
    assert_eq!(arcs.count(), 4, "four of them arcs: {edges:?}");
    edges.into_iter().map(|(name, _)| name).collect()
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
    let step = part.history.steps().last().expect("a step").operations()[0];
    assert!(part.reduced_at(step).is_none(), "{what}: nothing reduced");
    step
}

#[test]
fn a_blend_named_by_a_line_or_an_arc_of_a_sketched_plate_follows_its_height_and_its_corners() {
    for (plane_name, plane) in ["XY", "XZ", "YZ"].into_iter().zip(WorkPlane::ORIGIN_PLANES) {
        for shape in SHAPES {
            let edges = the_top_edges(&a_plate(plane), plane);
            for (named, names) in [
                ("a line", &edges[..1]),
                ("an arc", &edges[1..2]),
                ("all eight", &edges[..]),
            ] {
                let what = format!("{shape:?} on {plane_name} named by {named}");
                let mut part = a_plate(plane);
                let step = blended(&mut part, names, shape, &what);
                let laid = plate(HIGH, CORNER) - taken_off(shape, SIZE, around(CORNER));
                holds(&part, laid, &what);

                for (high, corner, size) in [
                    (11.5, CORNER, SIZE),
                    (11.5, 5.25, SIZE),
                    (2.0, 1.1, SIZE),
                    (2.0, 7.9, 1.5),
                    (HIGH, CORNER, SIZE),
                ] {
                    set(&mut part, HEIGHT, high);
                    set(&mut part, ROUND, corner);
                    set(&mut part, BLEND, size);
                    let what = format!("{what}, {high} high, corners of {corner}, by {size}");
                    assert_eq!(part.declined_because(step), None, "{what}");
                    let left = plate(high, corner) - taken_off(shape, size, around(corner));
                    holds(&part, left, &what);
                }
            }
        }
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

#[test]
fn a_plate_blended_by_the_name_of_one_edge_opens_again_as_it_was_saved_or_put_away() {
    let files = Memory::default();
    let path = Path::new("/parts/Plate.lpart");
    for shape in SHAPES {
        let mut part = a_plate(WorkPlane::XY);
        let edges = the_top_edges(&part, WorkPlane::XY);
        let step = blended(&mut part, &edges[1..2], shape, &format!("{shape:?}"));
        for how in ["saved", "put away"] {
            let what = format!("{shape:?}, {how} and opened again");
            let written = match how {
                "saved" => part.save(&files, path, at_nine()),
                _ => part.put_away(&files, path, at_nine()),
            };
            written.unwrap_or_else(|err| panic!("{what}: not written, {err:?}"));
            let opened = PartDocument::load(&files, path)
                .unwrap_or_else(|err| panic!("{what}: does not open, {err:?}"));

            assert_eq!(opened.declined_because(step), None, "{what}");
            let left = plate(HIGH, CORNER) - taken_off(shape, SIZE, around(CORNER));
            holds(&opened, left, &what);
            assert_eq!(
                opened.body().edge_names(),
                part.body().edge_names(),
                "{what}: its edges named as the step left them"
            );
        }
    }
}

/// Holds what the step says of a value the corners do not give, and nothing
/// where they give it.
fn says_it_was_reduced(part: &PartDocument, step: u32, [asked, corner]: [f64; 2], what: &str) {
    assert_eq!(part.declined_because(step), None, "{what}");
    match part.reduced_at(step) {
        None => assert!(
            asked <= corner + NEAR,
            "{what}: reduced, and it does not say so"
        ),
        Some(reduced) => assert!(
            asked > corner && reduced.asked == asked && (reduced.taken - corner).abs() < NEAR,
            "{what}: {reduced:?}"
        ),
    }
}

#[test]
fn a_blend_wider_than_the_plate_s_corners_is_reduced_to_them_and_read_again_as_they_change() {
    let files = Memory::default();
    let path = Path::new("/parts/Plate.lpart");
    for (plane_name, plane) in [("XY", WorkPlane::XY), ("YZ", WorkPlane::YZ)] {
        for shape in SHAPES {
            let edges = the_top_edges(&a_plate(plane), plane);
            for (named, names) in [
                ("a line", &edges[..1]),
                ("an arc", &edges[1..2]),
                ("all eight", &edges[..]),
            ] {
                let what = format!("{shape:?} on {plane_name} named by {named}");
                let mut part = a_plate(plane);
                set(&mut part, BLEND, 5.0);
                let size = read(&part, BLEND);
                let outcome = part.apply(Operation::Blend {
                    edges: names.to_vec(),
                    shape,
                    size,
                });
                assert_eq!(outcome, None, "{what}: 5 is laid on corners of 3");
                let step = part.history.steps().last().expect("a step").operations()[0];

                for (high, corner, asked) in [
                    (HIGH, CORNER, 5.0),
                    (HIGH, 5.5, 5.0),
                    (HIGH, CORNER, CORNER),
                    (HIGH, 1.1, 5.0),
                    (11.5, 7.0, 300.0),
                    (HIGH, CORNER, SIZE),
                    (HIGH, CORNER, 5.0),
                ] {
                    set(&mut part, HEIGHT, high);
                    set(&mut part, ROUND, corner);
                    set(&mut part, BLEND, asked);
                    let what = format!("{what}, {high} high, corners of {corner}, by {asked}");
                    says_it_was_reduced(&part, step, [asked, corner], &what);
                    let gone = taken_off(shape, asked.min(corner), around(corner));
                    holds(&part, plate(high, corner) - gone, &what);
                }

                let what = format!("{what}, saved and opened again");
                (part.save(&files, path, at_nine()))
                    .unwrap_or_else(|err| panic!("{what}: not written, {err:?}"));
                let opened = PartDocument::load(&files, path)
                    .unwrap_or_else(|err| panic!("{what}: does not open, {err:?}"));
                says_it_was_reduced(&opened, step, [5.0, CORNER], &what);
                let gone = taken_off(shape, CORNER, around(CORNER));
                holds(&opened, plate(HIGH, CORNER) - gone, &what);
            }
        }
    }
}

/// Draws a closed line through `corners`.
fn a_polygon(part: &mut PartDocument, sketch: usize, corners: &[DVec2]) {
    let mut start = PointRef::New(corners[0]);
    let side = |part: &PartDocument, side: usize| part.sketches()[sketch].segments()[side];
    for rank in 1..=corners.len() {
        let end = match corners.get(rank) {
            Some(&corner) => PointRef::New(corner),
            None => PointRef::Existing(side(part, 0).start),
        };
        part.apply(Operation::AddSegment {
            sketch,
            start,
            end,
            construction: false,
        });
        start = PointRef::Existing(side(part, rank - 1).end);
    }
}

#[test]
fn a_blend_goes_round_a_plate_of_slanted_sides_rounded_in_the_sketch() {
    let shape = [
        [-31.3, 4.7],
        [-3.9, -2.2],
        [6.1, 9.8],
        [-1.4, 21.9],
        [-22.6, 17.3],
    ];
    for grown in [1.0, 11.0] {
        let corners = shape.map(|corner| DVec2::from(corner) * grown);
        let corner = CORNER * grown;
        let mut part = a_part_with_its_variables();
        set(&mut part, ROUND, corner);
        let sketch = sketch_on(&mut part, WorkPlane::XY);
        a_polygon(&mut part, sketch, &corners);
        let rounded = (part.sketches()[sketch].segments().iter())
            .map(|side| Corner::At(side.start))
            .collect();
        let radius = read(&part, ROUND);
        part.apply(Operation::Fillet {
            sketch,
            corners: rounded,
            radius,
            construction: false,
        });
        let height = read(&part, HEIGHT);
        raise(&mut part, sketch, DVec2::new(-10.0, 10.0) * grown, height);

        let count = corners.len();
        let (mut plan, mut around) = (0.0, 0.0);
        for rank in 0..count {
            let (at, to) = (corners[rank], corners[(rank + 1) % count]);
            let after = corners[(rank + 2) % count];
            let half = (to - at).angle_to(after - to) / 2.0;
            let shorter = half.tan() - half;
            plan += at.perp_dot(to) / 2.0 - corner * corner * shorter;
            around += at.distance(to) - 2.0 * corner * shorter;
        }
        let what = format!("the slanted plate, {grown} times");
        holds(&part, plan * HIGH, &what);
        let edges = edges_at(part.body(), DVec3::Z, HIGH);
        assert_eq!(edges.len(), 10, "{what}: its top has ten edges: {edges:?}");
        for (name, length) in edges {
            for shape in SHAPES {
                let what = format!("{what}, {shape:?} named by the edge {length} long");
                let mut part = part.clone();
                blended(&mut part, std::slice::from_ref(&name), shape, &what);
                holds(&part, plan * HIGH - taken_off(shape, SIZE, around), &what);
            }
        }
    }
}

const KEY_LONG: f64 = 13.7;

/// A key of two lines and two arcs held tangent, turned in its sketch, its
/// lines 13.7 long and drawn 8 apart; with its sketch, not raised yet.
fn a_key_drawn() -> (PartDocument, usize) {
    let mut part = a_part_with_its_variables();
    let sketch = sketch_on(&mut part, WorkPlane::XY);
    let place = |x: f64, y: f64| {
        let turned = DVec2::from_angle(0.3).rotate(DVec2::new(x, y));
        PointRef::New(DVec2::new(1.7, 5.3) + turned)
    };
    for (start, end) in [
        (place(-6.0, -4.0), place(6.0, -4.0)),
        (place(6.0, 4.0), place(-6.0, 4.0)),
    ] {
        part.apply(Operation::AddSegment {
            sketch,
            start,
            end,
            construction: false,
        });
    }
    let line = |part: &PartDocument, line: usize| part.sketches()[sketch].segments()[line];
    for (center, from, to) in [(place(6.0, 0.0), 0, 1), (place(-6.0, 0.0), 1, 0)] {
        let (start, end) = (line(&part, from).end, line(&part, to).start);
        part.apply(Operation::AddArc {
            sketch,
            center,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    for (arc, segment) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
        let outcome = part.apply(Operation::Constrain {
            sketch,
            constraint: Constraint::ArcTangent {
                arc: ArcId(arc),
                segment: SegmentId(segment),
                at: None,
                from: LaidFrom::Curve,
            },
        });
        assert_eq!(outcome, None, "arc {arc} is held tangent to line {segment}");
    }
    for length in [12.0, KEY_LONG] {
        part.apply(Operation::SetDimension {
            sketch,
            target: DimensionTarget::Length(SegmentId(0)),
            value: length.into(),
            placement: None,
        });
    }
    (part, sketch)
}

#[test]
fn a_blend_goes_round_a_slot_of_lines_and_arcs_held_tangent_and_dimensioned() {
    let (mut part, sketch) = a_key_drawn();
    let height = read(&part, HEIGHT);
    raise(&mut part, sketch, DVec2::new(1.7, 5.3), height);

    let (radius, long) = (4.0, KEY_LONG);
    let whole = (2.0 * radius * long + PI * radius * radius) * HIGH;
    holds(&part, whole, "the slot before any blend");
    let edges = edges_at(part.body(), DVec3::Z, HIGH);
    assert_eq!(edges.len(), 4, "the slot's top has four edges: {edges:?}");
    for (name, length) in edges {
        for shape in SHAPES {
            let what = format!("{shape:?} named by the slot's edge {length} long");
            let mut part = part.clone();
            blended(&mut part, std::slice::from_ref(&name), shape, &what);
            let around = 2.0 * long + TAU * radius;
            holds(&part, whole - taken_off(shape, SIZE, around), &what);
        }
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

/// A block 5 by 5 beside the plate, 9 high.
const BESIDE: [f64; 2] = [30.0, 35.0];
const BESIDE_HIGH: f64 = 9.0;

/// Raises that block, chamfers by 1 the front of its top, and lays a sketch on
/// that top; the chamfer's step and the sketch.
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

#[test]
fn what_is_laid_after_a_blended_run_keeps_its_face_and_its_edge_as_the_run_is_changed_or_declined()
{
    let beside = 5.0 * 5.0 * BESIDE_HIGH - 2.5;
    let mut plain = a_plate(WorkPlane::XY);
    a_block_beside(&mut plain);
    holds(
        &plain,
        plate(HIGH, CORNER) + beside,
        "with no blend before it",
    );

    let edges = the_top_edges(&a_plate(WorkPlane::XY), WorkPlane::XY);
    for shape in SHAPES {
        for (named, names) in [("one edge", &edges[..1]), ("all eight", &edges[..])] {
            let what = format!("{shape:?} named by {named}");
            let mut part = a_plate(WorkPlane::XY);
            let before = part.body().faces_end();
            let run = blended(&mut part, names, shape, &what);
            if names.len() == 1 {
                assert_eq!(
                    part.body().faces_end(),
                    before + 1,
                    "{what}: the run answers to the one number a step of one edge keeps"
                );
            }
            let face = level_face(part.body(), HIGH, -100.0);
            part.apply(Operation::CreateSketch {
                plane: WorkPlane::XY,
                on: Some(FaceAnchor { face, up: DVec3::Y }),
            });
            let on_the_plate = part.sketches().len() - 1;
            let (chamfer, on_the_block) = a_block_beside(&mut part);

            for (high, corner, size, built) in [
                (HIGH, CORNER, SIZE, true),
                (HIGH, CORNER, 5.0, true),
                (HIGH, 5.5, 5.0, true),
                (HIGH, CORNER, CORNER, true),
                (4.0, 0.5, SIZE, true),
                // Its two ends all but half circles, 0.002 of a line between
                // their arcs: the top would come down to a sliver.
                (11.5, WIDE / 2.0 - 1e-3, 9.0, false),
                (2.0, CORNER, 5.0, true),
                (CORNER, CORNER, 5.0, true),
                (4.0, CORNER, SIZE, true),
                (7.0, 6.5, 2.25, true),
            ] {
                set(&mut part, HEIGHT, high);
                set(&mut part, ROUND, corner);
                set(&mut part, BLEND, size);
                let what = format!("{what}, {high} high, corners of {corner}, by {size}");
                let (declined, gone) = match built {
                    true => {
                        let taken = size.min(corner).min(high);
                        (None, taken_off(shape, taken, around(corner)))
                    }
                    false => (Some(Declined::Unsupported), 0.0),
                };
                assert_eq!(part.declined_because(run), declined, "{what}");
                assert_eq!(
                    part.declined_because(chamfer),
                    None,
                    "{what}: the chamfer after"
                );
                holds(&part, plate(high, corner) - gone + beside, &what);
                for (sketch, level) in [(on_the_plate, high), (on_the_block, BESIDE_HIGH)] {
                    let plane = part.sketches()[sketch].plane;
                    assert!(
                        !part.is_adrift(sketch) && (plane.origin.z - level).abs() < NEAR,
                        "{what}: the sketch on the face at {level} stands at {}",
                        plane.origin
                    );
                }
            }
        }
    }
}

#[test]
fn the_foot_of_a_plate_blended_after_its_top_stays_blended_as_the_top_s_blend_is_changed() {
    for shape in SHAPES {
        let mut part = a_plate(WorkPlane::XY);
        let edges = the_top_edges(&part, WorkPlane::XY);
        let top = blended(&mut part, &edges[1..2], shape, "the top");
        let foot = edges_at(part.body(), DVec3::Z, 0.0);
        assert_eq!(foot.len(), 8, "the plate's floor has eight edges");
        let outcome = part.apply(Operation::Blend {
            edges: vec![foot[0].0.clone()],
            shape: BlendShape::Chamfer,
            size: 0.4.into(),
        });
        assert_eq!(outcome, None, "{shape:?}: the foot is chamfered");
        let foot = part.history.steps().last().expect("a step").operations()[0];

        // The walls gone, no edge is left between one and the foot.
        for (high, corner, size, walls) in [
            (HIGH, CORNER, SIZE, true),
            (3.0, 4.5, 1.2, true),
            (HIGH, CORNER, 3.5, true),
            (2.5, CORNER, 3.5, false),
            (HIGH, CORNER, SIZE, true),
            (CORNER, CORNER, CORNER, false),
            (HIGH, CORNER, 3.5, true),
        ] {
            set(&mut part, HEIGHT, high);
            set(&mut part, ROUND, corner);
            set(&mut part, BLEND, size);
            let what = format!("{shape:?}, {high} high, corners of {corner}, by {size}");
            let around = around(corner);
            let mut gone = taken_off(shape, size.min(corner).min(high), around);
            assert_eq!(part.declined_because(top), None, "{what}: the top");
            let declined = part.declined_because(foot);
            if walls {
                gone += taken_off(BlendShape::Chamfer, 0.4, around);
                assert_eq!(declined, None, "{what}: the foot");
            } else {
                assert!(
                    matches!(declined, Some(Declined::Lost(_))),
                    "{what}: the foot, {declined:?}"
                );
            }
            holds(&part, plate(high, corner) - gone, &what);
        }
    }
}

#[test]
fn a_sketch_on_a_chamfer_s_flat_is_adrift_once_the_corners_beside_it_are_rounded_into_a_run() {
    let mut part = a_part_with_its_variables();
    let sketch = sketch_on(&mut part, WorkPlane::XY);
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(LONG, WIDE)),
        construction: false,
    });
    let corners = (0..4)
        .map(|side| Corner::At(part.sketches()[sketch].segments()[side].start))
        .collect();
    part.apply(Operation::Chamfer {
        sketch,
        corners,
        mode: ChamferAsked::Equal(CORNER.into()),
        construction: false,
    });
    raise(&mut part, sketch, DVec2::splat(8.0), HIGH.into());
    let back = (part.body().drawn_edges().into_iter())
        .find(|edge| {
            (edge.points.iter()).all(|at| (at.z - HIGH).abs() < NEAR && (at.y - WIDE).abs() < NEAR)
        })
        .expect("the top's back edge");
    let run = blended(&mut part, &[back.name], BlendShape::Chamfer, "one edge");
    let flat = part.body().faces_end() - 1;
    let plane = part.body().plane_of(flat).expect("the chamfer is one flat");
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::from_face(&plane.corners, plane.normal, DVec3::X),
        on: Some(FaceAnchor {
            face: flat,
            up: DVec3::X,
        }),
    });
    let on_it = part.sketches().len() - 1;
    assert!(
        !part.is_adrift(on_it),
        "the sketch stands on the chamfer's flat"
    );
    let recorded = part.sketches()[on_it].plane;

    let (cut, _) = (part.sketches()[sketch].live_corner_cuts())
        .next()
        .expect("the corners are cut");
    part.apply(Operation::CutChange(CutChange::Reshape {
        sketch,
        cut,
        value: CutAsked::Fillet(CORNER.into()),
    }));

    assert_eq!(
        part.declined_because(run),
        None,
        "the whole run is chamfered"
    );
    let left = plate(HIGH, CORNER) - taken_off(BlendShape::Chamfer, SIZE, around(CORNER));
    holds(&part, left, "the corners rounded, the run chamfered");
    let plane = part.sketches()[on_it].plane;
    assert!(
        part.is_adrift(on_it),
        "the run has several flats under one number, and the sketch is laid on one at {} facing \
         {}, where it was drawn at {} facing {}",
        plane.origin,
        plane.u.cross(plane.v),
        recorded.origin,
        recorded.u.cross(recorded.v)
    );
    assert_eq!(plane, recorded, "it is left on the plane it was drawn on");
}

#[test]
fn a_blend_higher_than_the_plate_is_reduced_to_its_height_and_read_again_as_it_changes() {
    let files = Memory::default();
    let path = Path::new("/parts/Low plate.lpart");
    for (plane_name, plane) in [("XY", WorkPlane::XY), ("YZ", WorkPlane::YZ)] {
        for shape in SHAPES {
            let edges = the_top_edges(&a_plate(plane), plane);
            for (named, names) in [
                ("a line", &edges[..1]),
                ("an arc", &edges[1..2]),
                ("all eight", &edges[..]),
            ] {
                let named = format!("{shape:?} on {plane_name} named by {named}");
                let mut part = a_plate(plane);
                let step = blended(&mut part, names, shape, &named);
                let end = part.body().faces_end();
                for (high, corner, asked) in [
                    (2.0, CORNER, 2.5),
                    (HIGH, CORNER, 2.5),
                    (2.5, CORNER, 2.5),
                    (0.7, CORNER, 2.5),
                    (2.6, CORNER, 2.5),
                    (CORNER, CORNER, 5.0),
                    (4.0, CORNER, 5.0),
                    (2.0, 5.5, 300.0),
                ] {
                    set(&mut part, HEIGHT, high);
                    set(&mut part, ROUND, corner);
                    set(&mut part, BLEND, asked);
                    let what = format!("{named}, {high} high, corners of {corner}, by {asked}");
                    let most = high.min(corner);
                    says_it_was_reduced(&part, step, [asked, most], &what);
                    let gone = taken_off(shape, asked.min(most), around(corner));
                    holds(&part, plate(high, corner) - gone, &what);
                    assert_eq!(part.body().faces_end(), end, "{what}: where numbers end");
                }

                let what = format!("{named}, saved and opened again");
                (part.save(&files, path, at_nine()))
                    .unwrap_or_else(|err| panic!("{what}: not written, {err:?}"));
                let mut opened = PartDocument::load(&files, path)
                    .unwrap_or_else(|err| panic!("{what}: does not open, {err:?}"));
                says_it_was_reduced(&opened, step, [300.0, 2.0], &what);
                let gone = taken_off(shape, 2.0, around(5.5));
                holds(&opened, plate(2.0, 5.5) - gone, &what);
                set(&mut opened, HEIGHT, 9.0);
                says_it_was_reduced(&opened, step, [300.0, 5.5], &what);
                let gone = taken_off(shape, 5.5, around(5.5));
                holds(&opened, plate(9.0, 5.5) - gone, &what);
            }
        }
    }
}

#[test]
fn a_sketch_on_a_wall_is_adrift_while_the_blend_takes_it_whole() {
    for shape in SHAPES {
        let mut part = a_plate(WorkPlane::XY);
        let edges = the_top_edges(&part, WorkPlane::XY);
        let run = blended(&mut part, &edges[1..2], shape, "the top");
        let front = (0..part.body().faces_end())
            .find(|&face| {
                (part.body().plane_of(face))
                    .is_some_and(|plane| plane.normal.distance(DVec3::NEG_Y) < NEAR)
            })
            .expect("the plate has a front");
        let plane = part.body().plane_of(front).expect("the front is flat");
        part.apply(Operation::CreateSketch {
            plane: WorkPlane::from_face(&plane.corners, plane.normal, DVec3::Z),
            on: Some(FaceAnchor {
                face: front,
                up: DVec3::Z,
            }),
        });
        let on_it = part.sketches().len() - 1;
        assert!(!part.is_adrift(on_it), "{shape:?}: laid on the front");
        let level = plane.corners[0].y;

        for (high, size, there) in [
            (2.0, 2.5, false),
            (HIGH, 2.5, true),
            (CORNER, 5.0, false),
            (4.0, 5.0, true),
        ] {
            set(&mut part, HEIGHT, high);
            set(&mut part, BLEND, size);
            let what = format!("{shape:?}, {high} high, by {size}");
            assert_eq!(part.declined_because(run), None, "{what}");
            assert_eq!(part.is_adrift(on_it), !there, "{what}: adrift");
            assert_eq!(part.body().has_face(front), there, "{what}: the front");
            let plane = part.sketches()[on_it].plane;
            assert!(
                plane.u.cross(plane.v).distance(DVec3::NEG_Y) < NEAR
                    && (plane.origin.y - level).abs() < NEAR,
                "{what}: the sketch was on the front at y = {level}, and stands at {} facing {}",
                plane.origin,
                plane.u.cross(plane.v)
            );
        }
    }
}

#[test]
fn a_key_s_blend_is_read_again_as_its_width_changes_and_a_sketch_on_its_top_is_adrift_while_it_is_gone()
 {
    let files = Memory::default();
    let path = Path::new("/parts/Key.lpart");
    let key = |width: f64, high: f64| (width * KEY_LONG + PI * width * width / 4.0) * high;
    let beside = 5.0 * 5.0 * BESIDE_HIGH - 2.5;
    let gone_at = |shape, width: f64, size: f64, high: f64| {
        let taken = size.min(width / 2.0).min(high);
        taken_off(shape, taken, 2.0 * KEY_LONG + PI * width)
    };
    for shape in SHAPES {
        for by_an_arc in [false, true] {
            let named = format!("{shape:?} named by an arc: {by_an_arc}");
            let (mut part, sketch) = a_key_drawn();
            set(&mut part, ROUND, 8.0);
            let width = read(&part, ROUND);
            let [near, far] = [0, 1].map(|line| part.sketches()[sketch].segments()[line]);
            part.apply(Operation::SetDimension {
                sketch,
                target: DimensionTarget::Distance {
                    from: near.end,
                    to: far.start,
                },
                value: width,
                placement: None,
            });
            let height = read(&part, HEIGHT);
            raise(&mut part, sketch, DVec2::new(1.7, 5.3), height);
            holds(&part, key(8.0, HIGH), &named);
            let edge = (edges_at(part.body(), DVec3::Z, HIGH).into_iter())
                .find(|(_, length)| ((length - KEY_LONG).abs() > NEAR) == by_an_arc)
                .expect("the key's top has lines and arcs");
            let run = blended(&mut part, &[edge.0], shape, &named);
            let top = level_face(part.body(), HIGH, -100.0);
            part.apply(Operation::CreateSketch {
                plane: WorkPlane::XY,
                on: Some(FaceAnchor {
                    face: top,
                    up: DVec3::Y,
                }),
            });
            let on_top = part.sketches().len() - 1;
            let (chamfer, on_the_block) = a_block_beside(&mut part);
            let end = part.body().faces_end();

            for (width, high, size) in [
                (8.0, HIGH, 4.0),
                (8.0, HIGH, 2.5),
                (5.0, HIGH, 2.5),
                (4.0, HIGH, 2.5),
                (5.5, HIGH, 2.5),
                (4.0, HIGH, 300.0),
                (8.0, 3.0, 300.0),
                (8.0, 4.0, 4.0),
                (6.0, 7.0, 3.1),
                (7.0, 7.0, 3.1),
            ] {
                set(&mut part, ROUND, width);
                set(&mut part, HEIGHT, high);
                set(&mut part, BLEND, size);
                let what = format!("{named}, {width} wide, {high} high, by {size}");
                let most = (width / 2.0).min(high);
                says_it_was_reduced(&part, run, [size, most], &what);
                let left = key(width, high) - gone_at(shape, width, size, high);
                holds(&part, left + beside, &what);
                assert_eq!(part.body().faces_end(), end, "{what}: where numbers end");
                assert_eq!(part.declined_because(chamfer), None, "{what}: the chamfer");
                let block = part.sketches()[on_the_block].plane;
                assert!(
                    !part.is_adrift(on_the_block) && (block.origin.z - BESIDE_HIGH).abs() < NEAR,
                    "{what}: the sketch on the block stands at {}",
                    block.origin
                );
                let is_there = size.min(high) < width / 2.0;
                assert_eq!(part.body().has_face(top), is_there, "{what}: the top");
                assert_eq!(
                    part.is_adrift(on_top),
                    !is_there,
                    "{what}: the sketch on it"
                );
                let plane = part.sketches()[on_top].plane;
                assert!(
                    plane.u.cross(plane.v).distance(DVec3::Z) < NEAR
                        && (!is_there || (plane.origin.z - high).abs() < NEAR),
                    "{what}: the sketch on the top stands at {}",
                    plane.origin
                );
            }

            set(&mut part, BLEND, 5.0);
            (part.save(&files, path, at_nine()))
                .unwrap_or_else(|err| panic!("{named}: not written, {err:?}"));
            let mut opened = PartDocument::load(&files, path)
                .unwrap_or_else(|err| panic!("{named}: does not open, {err:?}"));
            for (width, size) in [(7.0, 5.0), (12.0, 5.0)] {
                set(&mut opened, ROUND, width);
                let what = format!("{named}, opened again, {width} wide");
                says_it_was_reduced(&opened, run, [size, width / 2.0], &what);
                let left = key(width, 7.0) - gone_at(shape, width, size, 7.0);
                holds(&opened, left + beside, &what);
                let is_there = size < width / 2.0;
                assert_eq!(opened.is_adrift(on_top), !is_there, "{what}");
            }
        }
    }
}

#[test]
fn a_plate_rounded_into_a_key_is_blended_at_half_its_width() {
    let half = WIDE / 2.0;
    for shape in SHAPES {
        let mut part = a_plate(WorkPlane::XY);
        let edges = the_top_edges(&part, WorkPlane::XY);
        let run = blended(&mut part, &edges[..1], shape, "the top");
        for (high, corner, size) in [
            (11.5, half, SIZE),
            (11.5, half, half),
            (11.5, half, 9.0),
            (half, half, 9.0),
            (11.5, 5.0, 9.0),
        ] {
            set(&mut part, HEIGHT, high);
            set(&mut part, ROUND, corner);
            set(&mut part, BLEND, size);
            let what = format!("{shape:?}, {high} high, corners of {corner}, by {size}");
            says_it_was_reduced(&part, run, [size, corner], &what);
            let gone = taken_off(shape, size.min(corner), around(corner));
            holds(&part, plate(high, corner) - gone, &what);
        }
    }
}
