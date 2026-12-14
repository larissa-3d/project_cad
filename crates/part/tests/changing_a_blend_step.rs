//! A chamfer or a fillet step changed after it was laid: its size, its kind or
//! its edges given new values, the part laid again from that step, in the step
//! it already had.
//!
//! Closes #988 — the gestures, the panel and the view are in
//! `crates/app/tests/reopening_a_blend_step.rs`; these bullets are the part's
//! half, where the change is recorded and replayed.
//! - « Appliquer » on a reopened step with a new size, kind or set of edges
//!   records one `EditMatter` change; the body afterwards is the one the part
//!   gives with the step laid that way — the part's half, the step reading its
//!   new values as `raised_as` hands them to the history row, by
//!   `a_blend_step_changed_in_size_kind_or_edges_records_one_change_and_gives_the_body_laid_that_way`;
//!   the history row read on screen is in the app's file
//! - One Cmd+Z after that « Appliquer » gives back the body and the history
//!   row as they were before it — the part's half, the body and the step as
//!   `raised_as` reads it, by `one_undo_takes_back_a_change_of_blend_step`
//! - A reopened step whose new choice the kernel declines records nothing —
//!   the part's half, the decline handed back and the history untouched, by
//!   `a_change_of_blend_step_the_kernel_declines_records_nothing_and_says_why`;
//!   the panel kept open with the reason and the edges is in the app's file
//! - Taking an edge out of a reopened step of several edges leaves the face
//!   numbers of every later step as they were: a sketch laid on a face after
//!   the step stays on that face —
//!   `taking_an_edge_out_of_a_blend_step_leaves_a_sketch_laid_after_it_on_its_face`
//! - Compaction after a change writes the step down as changed, and the part
//!   replays to the same body —
//!   `compacting_the_history_keeps_the_change_of_a_blend_step`
//!
//! - found in review, beyond the issue's eleven: a step changed twice, an
//!   edge added then two taken out, replays as the part laid with the step
//!   that way, compacted or not —
//!   `a_blend_step_changed_twice_gives_the_body_laid_with_its_last_values_compacted_or_not`
//! - found in review, beyond the issue's eleven: a change naming an edge of a
//!   step put in before the blend since it was laid finds that edge again on
//!   replay, the change named on the part as it stood when it was made —
//!   `a_change_taking_an_edge_of_a_step_put_in_before_the_blend_rounds_that_edge`;
//!   compacted, the part replays the same, an edge of the block taken out or
//!   not — `compacting_keeps_a_change_taking_an_edge_of_a_step_put_in_before_the_blend`
//! - found in review: a step whose first-laid edges stand on a step that
//!   another was put in before since offers them all once reopened, named as
//!   the part now numbers its faces, and a change of its size alone gives the
//!   part laid that way, compacted or not —
//!   `a_step_laid_on_a_boss_another_was_put_in_before_offers_its_edges_and_changes_its_size`
//!
//! Closes #989 — the part's half; the panel and the view are in
//! `crates/app/tests/a_reopened_blend_step_is_drawn_rebuilt.rs`.
//! - decided on the way: a step reopened is laid alone on the part before it,
//!   kept from the reopening, and gives what « Appliquer » then rebuilds — the
//!   body, the size taken, the reason declined — a new size, a size reduced,
//!   a step put in before it, a step changed before, an edge declined —
//!   `a_step_reopened_laid_alone_gives_what_apply_rebuilds`
//!
//! Each part changed is held against the same part laid with the step that way
//! from the start.

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, Operation, PointRef, StepKind};
use larissa_part::{ExtrusionMode, Outcome, PartDocument};
use larissa_sketch::WorkPlane;
use larissa_solid::{Body, EdgeName};

/// Planes and cylinders the exact kernel computes: what is left between two
/// replays of the same step is rounding.
const EXACT: f64 = 1e-9;

const LENGTH: f64 = 30.0;
const BREADTH: f64 = 10.0;
const HEIGHT: f64 = 20.0;
const SIZE: f64 = 2.0;

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-11-17T09:00:00Z".parse().expect("a date")
}

fn rectangle(part: &mut PartDocument, sketch: usize, corner: DVec2, opposite: DVec2) {
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(corner),
        opposite: PointRef::New(opposite),
        construction: false,
    });
}

/// A block 30 along X, 10 along Y, raised 20 from XY.
fn a_block() -> PartDocument {
    let mut part = PartDocument::new("Block", at_nine());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    rectangle(&mut part, 0, DVec2::ZERO, DVec2::new(LENGTH, BREADTH));
    let areas = part.areas_at(0, &[DVec2::new(LENGTH / 2.0, BREADTH / 2.0)]);
    part.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: HEIGHT.into(),
        mode: ExtrusionMode::Add,
    });
    part
}

/// A boss 10 by 10 raised 5 from XY beside the block, from x = 40: a step of
/// matter after the blend.
fn raise_a_boss_beside(part: &mut PartDocument) {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let boss = part.sketches().len() - 1;
    rectangle(part, boss, DVec2::new(40.0, 0.0), DVec2::new(50.0, 10.0));
    part.apply(Operation::Extrude {
        sketch: boss,
        areas: part.areas_at(boss, &[DVec2::new(45.0, 5.0)]),
        distance: 5.0.into(),
        mode: ExtrusionMode::Add,
    });
}

/// The one face facing `normal` whose plane stands `level` along it.
fn face(body: &Body, normal: DVec3, level: f64) -> u32 {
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
    faces[0] as u32
}

fn the_edge_between(body: &Body, first: u32, second: u32) -> EdgeName {
    let sides = [vec![first.min(second)], vec![first.max(second)]];
    let named: Vec<EdgeName> = body
        .edge_names()
        .into_iter()
        .filter(|name| name.between == sides)
        .collect();
    assert_eq!(named.len(), 1, "one edge between {first} and {second}");
    named[0].clone()
}

/// The four edges of the block's top, towards -Y, +X, +Y and -X.
fn the_four_top_edges(body: &Body) -> Vec<EdgeName> {
    let top = face(body, DVec3::Z, HEIGHT);
    [
        (-DVec3::Y, 0.0),
        (DVec3::X, LENGTH),
        (DVec3::Y, BREADTH),
        (-DVec3::X, 0.0),
    ]
    .into_iter()
    .map(|(normal, level)| the_edge_between(body, top, face(body, normal, level)))
    .collect()
}

/// A blend of the first `count` of the block's four top edges.
fn a_blend(count: usize, shape: BlendShape, size: f64) -> Operation {
    let mut edges = the_four_top_edges(a_block().body());
    edges.truncate(count);
    Operation::Blend {
        edges,
        shape,
        size: size.into(),
    }
}

/// The block, `blend` laid on it as one step, then a boss raised beside it:
/// the part, and the number of the blend's operation.
fn a_block_blended(blend: Operation) -> (PartDocument, u32) {
    let mut part = a_block();
    let outcome = part.apply(blend.clone());
    assert_eq!(outcome, None, "{blend:?} on the block: built");
    let step = part.history.steps().last().expect("the blend");
    assert_eq!(step.kind(), StepKind::Blend, "{blend:?}: its kind");
    let number = step.operations()[0];
    raise_a_boss_beside(&mut part);
    (part, number)
}

fn faces_of(body: &Body) -> usize {
    (0..body.faces_end())
        .filter(|face| body.has_face(*face))
        .count()
}

/// What differs between `made` and `expected`, as sentences: nothing when
/// they hold the same matter.
fn how_the_bodies_differ(made: &Body, expected: &Body, expected_is: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    if (made.volume() - expected.volume()).abs() > EXACT * expected.volume() {
        wrong.push(format!(
            "the part holds {} where {expected_is} holds {}",
            made.volume(),
            expected.volume(),
        ));
    }
    if faces_of(made) != faces_of(expected) {
        wrong.push(format!(
            "{} faces where {expected_is} has {}",
            faces_of(made),
            faces_of(expected),
        ));
    }
    if made.drawn_edges().len() != expected.drawn_edges().len() {
        wrong.push(format!(
            "{} edges drawn where {expected_is} draws {}",
            made.drawn_edges().len(),
            expected.drawn_edges().len(),
        ));
    }
    let (made_low, made_high) = made.bounds().expect("some matter");
    let (low, high) = expected.bounds().expect("some matter");
    if !(made_low.abs_diff_eq(low, EXACT) && made_high.abs_diff_eq(high, EXACT)) {
        wrong.push(format!(
            "it stands from {made_low:?} to {made_high:?}, where {expected_is} stands from {low:?} \
             to {high:?}",
        ));
    }
    wrong
}

fn changes_recorded(part: &PartDocument) -> usize {
    part.history
        .applied_operations()
        .iter()
        .filter(|operation| matches!(operation, Operation::EditMatter { .. }))
        .count()
}

#[test]
fn a_blend_step_changed_in_size_kind_or_edges_records_one_change_and_gives_the_body_laid_that_way()
{
    let cases = [
        (
            "a chamfer of the four top edges given a new size",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(4, BlendShape::Chamfer, 3.0),
        ),
        (
            "a chamfer of the four top edges turned into a fillet",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(4, BlendShape::Fillet, SIZE),
        ),
        (
            "a fillet of the four top edges with one taken out",
            a_blend(4, BlendShape::Fillet, SIZE),
            a_blend(3, BlendShape::Fillet, SIZE),
        ),
        (
            "a fillet of three top edges with the fourth added",
            a_blend(3, BlendShape::Fillet, SIZE),
            a_blend(4, BlendShape::Fillet, SIZE),
        ),
    ];
    let mut failures = Vec::new();
    for (what, laid, changed) in cases {
        let (mut part, blend) = a_block_blended(laid);
        let steps = part.history.steps().len();
        let (laid_that_way, _) = a_block_blended(changed.clone());

        let outcome = part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(changed.clone()),
        });

        let mut wrong = Vec::new();
        if outcome.is_some() {
            wrong.push(format!("the change comes back {outcome:?}"));
        }
        if changes_recorded(&part) != 1 {
            wrong.push(format!(
                "{} changes are recorded where one is",
                changes_recorded(&part),
            ));
        }
        if part.history.steps().len() != steps {
            wrong.push(format!(
                "the design has {} steps where it had {steps}",
                part.history.steps().len(),
            ));
        }
        if part.raised_as(blend) != Some(&changed) {
            wrong.push(format!(
                "the step reads {:?}, not its new values",
                part.raised_as(blend),
            ));
        }
        if part.declined_because(blend).is_some() {
            wrong.push(format!(
                "the step is declined: {:?}",
                part.declined_because(blend),
            ));
        }
        wrong.extend(how_the_bodies_differ(
            part.body(),
            laid_that_way.body(),
            "the part laid that way",
        ));
        if !wrong.is_empty() {
            failures.push(format!("{what}:\n    {}", wrong.join("\n    ")));
        }
    }

    assert!(
        failures.is_empty(),
        "a blend step changed after a boss was raised beside it is not laid again from its new \
         values in its own step:\n  {}",
        failures.join("\n  "),
    );
}

/// The block with an oval raised 10 beside it, centred on (45, 5), 5 across
/// along X and 3 along Y: the four top edges of the block chamfered at
/// `SIZE` as one step, then a boss raised beside both. The part, the number
/// of the chamfer's operation, and the elliptic rim of the oval's top, which
/// the kernel declines, named on the body before the chamfer.
fn a_block_chamfered_beside_an_oval() -> (PartDocument, u32, EdgeName) {
    let mut part = a_block();
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let oval = part.sketches().len() - 1;
    part.apply(Operation::AddEllipse {
        sketch: oval,
        center: PointRef::New(DVec2::new(45.0, 5.0)),
        first: [
            PointRef::New(DVec2::new(40.0, 5.0)),
            PointRef::New(DVec2::new(50.0, 5.0)),
        ],
        second: [
            PointRef::New(DVec2::new(45.0, 2.0)),
            PointRef::New(DVec2::new(45.0, 8.0)),
        ],
        construction: false,
        drawn: None,
    });
    part.apply(Operation::Extrude {
        sketch: oval,
        areas: part.areas_at(oval, &[DVec2::new(45.0, 5.0)]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    let oval_top = face(part.body(), DVec3::Z, 10.0);
    let rim = part
        .body()
        .edge_names()
        .into_iter()
        .find(|name| name.between.contains(&vec![oval_top]))
        .expect("the rim of the oval's top");
    let mut on_the_rim = part.clone();
    assert!(
        matches!(
            on_the_rim.apply(Operation::Blend {
                edges: vec![rim.clone()],
                shape: BlendShape::Chamfer,
                size: SIZE.into(),
            }),
            Some(Outcome::BlendDeclined(_))
        ),
        "the fixture means a chamfer of the oval's rim, laid as a step, declined by the kernel",
    );
    let outcome = part.apply(Operation::Blend {
        edges: the_four_top_edges(part.body()),
        shape: BlendShape::Chamfer,
        size: SIZE.into(),
    });
    assert_eq!(outcome, None, "the chamfer of the block's top: built");
    let chamfer = part
        .history
        .steps()
        .last()
        .expect("the chamfer")
        .operations()[0];
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let boss = part.sketches().len() - 1;
    rectangle(
        &mut part,
        boss,
        DVec2::new(60.0, 0.0),
        DVec2::new(70.0, 10.0),
    );
    part.apply(Operation::Extrude {
        sketch: boss,
        areas: part.areas_at(boss, &[DVec2::new(65.0, 5.0)]),
        distance: 5.0.into(),
        mode: ExtrusionMode::Add,
    });
    (part, chamfer, rim)
}

#[test]
fn a_change_of_blend_step_the_kernel_declines_records_nothing_and_says_why() {
    let (mut part, chamfer, rim) = a_block_chamfered_beside_an_oval();
    let held = part.history.clone();
    let as_laid = part.raised_as(chamfer).cloned();
    let before = part.body().clone();

    let outcome = part.apply(Operation::EditMatter {
        raised_by: chamfer,
        to: Box::new(Operation::Blend {
            edges: vec![rim],
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        }),
    });

    let mut wrong = Vec::new();
    if !matches!(outcome, Some(Outcome::BlendDeclined(_))) {
        wrong.push(format!(
            "the change comes back {outcome:?}, not the kernel's reason"
        ));
    }
    if part.history != held {
        wrong.push(format!(
            "the history moved: {} changes are recorded",
            changes_recorded(&part),
        ));
    }
    if part.raised_as(chamfer).cloned() != as_laid {
        wrong.push(format!(
            "the step reads {:?}, not its values as laid",
            part.raised_as(chamfer),
        ));
    }
    if part.declined_because(chamfer).is_some() {
        wrong.push(format!(
            "the step stands declined: {:?}",
            part.declined_because(chamfer),
        ));
    }
    wrong.extend(how_the_bodies_differ(
        part.body(),
        &before,
        "the part before the change",
    ));

    assert!(
        wrong.is_empty(),
        "the chamfer of a block's top, changed to the rim of an oval beside it, which the kernel \
         declines, was taken:\n  {}",
        wrong.join("\n  "),
    );
}

/// The one face facing up 5 high with every corner at x = 40 or further: the
/// top of the boss raised beside the block.
fn the_boss_s_top(body: &Body) -> usize {
    let faces: Vec<usize> = (0..body.faces_end())
        .filter(|face| {
            body.plane_of(*face).is_some_and(|plane| {
                plane.normal.distance(DVec3::Z) < EXACT
                    && (plane.corners[0].z - 5.0).abs() < EXACT
                    && plane.corners.iter().all(|corner| corner.x >= 40.0 - EXACT)
            })
        })
        .collect();
    assert_eq!(faces.len(), 1, "one top to the boss: {faces:?}");
    faces[0]
}

/// Where the sketch `sketch` stands, if not on the boss's top, as a sentence.
fn off_the_boss_s_top(part: &PartDocument, sketch: usize) -> Option<String> {
    if part.is_adrift(sketch) {
        return Some("the sketch on the boss is adrift".to_string());
    }
    let plane = part.sketches()[sketch].plane;
    let facing = plane.u.cross(plane.v);
    let on_it = facing.distance(DVec3::Z) < 1e-6
        && (plane.origin.z - 5.0).abs() < 1e-6
        && plane.origin.x >= 40.0 - 1e-6;
    (!on_it).then(|| {
        format!(
            "the sketch on the boss stands at {} facing {facing}, where the boss's top stands 5 \
             high facing up from x = 40",
            plane.origin,
        )
    })
}

#[test]
fn taking_an_edge_out_of_a_blend_step_leaves_a_sketch_laid_after_it_on_its_face() {
    let mut failures = Vec::new();
    for shape in [BlendShape::Chamfer, BlendShape::Fillet] {
        let (mut part, blend) = a_block_blended(a_blend(4, shape, SIZE));
        let top = the_boss_s_top(part.body());
        part.apply(Operation::CreateSketch {
            plane: WorkPlane::XY,
            on: Some(FaceAnchor {
                face: top,
                up: DVec3::Y,
            }),
        });
        let on_the_boss = part.sketches().len() - 1;
        assert_eq!(
            off_the_boss_s_top(&part, on_the_boss),
            None,
            "{shape:?} of four edges: the fixture means a sketch laid on the boss's top",
        );

        let outcome = part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(a_blend(3, shape, SIZE)),
        });

        let mut wrong = Vec::new();
        if outcome.is_some() {
            wrong.push(format!("the change comes back {outcome:?}"));
        }
        if changes_recorded(&part) != 1 {
            wrong.push(format!(
                "{} changes are recorded where one is",
                changes_recorded(&part),
            ));
        }
        let top_now = the_boss_s_top(part.body());
        if top_now != top {
            wrong.push(format!(
                "the boss's top is face {top_now} where it was face {top}"
            ));
        }
        wrong.extend(off_the_boss_s_top(&part, on_the_boss));
        if !wrong.is_empty() {
            failures.push(format!(
                "{shape:?} of four edges, one taken out:\n    {}",
                wrong.join("\n    ")
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "an edge taken out of a blend step moved the faces of a boss raised after it:\n  {}",
        failures.join("\n  "),
    );
}

#[test]
fn one_undo_takes_back_a_change_of_blend_step() {
    let cases = [
        (
            "a chamfer of the four top edges given a new size",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(4, BlendShape::Chamfer, 3.0),
        ),
        (
            "a chamfer of the four top edges turned into a fillet",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(4, BlendShape::Fillet, SIZE),
        ),
        (
            "a fillet of the four top edges with one taken out",
            a_blend(4, BlendShape::Fillet, SIZE),
            a_blend(3, BlendShape::Fillet, SIZE),
        ),
    ];
    let mut failures = Vec::new();
    for (what, laid, changed) in cases {
        let (mut part, blend) = a_block_blended(laid);
        let as_laid = part.raised_as(blend).cloned();
        let before = part.body().clone();
        part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(changed),
        });

        let undone = part.undo();

        let mut wrong = Vec::new();
        if !undone {
            wrong.push("nothing to undo".to_string());
        }
        if changes_recorded(&part) != 0 {
            wrong.push(format!(
                "{} changes are still in effect",
                changes_recorded(&part)
            ));
        }
        if part.raised_as(blend).cloned() != as_laid {
            wrong.push(format!(
                "the step reads {:?}, not its values as laid",
                part.raised_as(blend),
            ));
        }
        wrong.extend(how_the_bodies_differ(
            part.body(),
            &before,
            "the part before the change",
        ));
        if !wrong.is_empty() {
            failures.push(format!(
                "{what}, then one undo:\n    {}",
                wrong.join("\n    ")
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "one undo does not take back a change of blend step whole:\n  {}",
        failures.join("\n  "),
    );
}

/// A sketch laid on the boss's top, a square drawn on it so that compaction
/// has a reason to keep it: its index.
fn a_sketch_drawn_on_the_boss_s_top(part: &mut PartDocument) -> usize {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: Some(FaceAnchor {
            face: the_boss_s_top(part.body()),
            up: DVec3::Y,
        }),
    });
    let sketch = part.sketches().len() - 1;
    rectangle(part, sketch, DVec2::new(-1.0, -1.0), DVec2::new(1.0, 1.0));
    assert_eq!(
        off_the_boss_s_top(part, sketch),
        None,
        "the fixture means a sketch laid on the boss's top",
    );
    sketch
}

#[test]
fn compacting_the_history_keeps_the_change_of_a_blend_step() {
    let cases = [
        (
            "a chamfer of the four top edges turned into a fillet of 3",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(4, BlendShape::Fillet, 3.0),
        ),
        (
            "a chamfer of the four top edges with one taken out",
            a_blend(4, BlendShape::Chamfer, SIZE),
            a_blend(3, BlendShape::Chamfer, SIZE),
        ),
        (
            "a fillet of the four top edges with one taken out",
            a_blend(4, BlendShape::Fillet, SIZE),
            a_blend(3, BlendShape::Fillet, SIZE),
        ),
    ];
    let mut failures = Vec::new();
    for (what, laid, changed) in cases {
        let (mut part, blend) = a_block_blended(laid.clone());
        let on_the_boss = a_sketch_drawn_on_the_boss_s_top(&mut part);
        let sketches = part.sketches().len();
        let changed_by_one_edge_less = matches!(
            (&laid, &changed),
            (Operation::Blend { edges: before, .. }, Operation::Blend { edges: after, .. })
                if after.len() < before.len()
        );
        part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(changed.clone()),
        });
        let before = part.body().clone();

        part.compact_history();

        let mut wrong = Vec::new();
        let blends: Vec<u32> = part
            .history
            .steps()
            .iter()
            .filter(|step| step.kind() == StepKind::Blend)
            .map(|step| step.operations()[0])
            .collect();
        match blends.as_slice() {
            [step] => {
                if part.raised_as(*step) != Some(&changed) {
                    wrong.push(format!(
                        "the step reads {:?}, not its new values",
                        part.raised_as(*step),
                    ));
                }
                if part.declined_because(*step).is_some() {
                    wrong.push(format!(
                        "the step is declined: {:?}",
                        part.declined_because(*step),
                    ));
                }
            }
            _ => wrong.push(format!("{} blend steps where there is one", blends.len())),
        }
        if !changed_by_one_edge_less {
            let blends: Vec<&Operation> = part
                .history
                .applied_operations()
                .iter()
                .filter(|operation| matches!(operation, Operation::Blend { .. }))
                .collect();
            if blends != [&changed] || changes_recorded(&part) != 0 {
                wrong.push(format!(
                    "the step is not written down as a blend of its new values: {blends:?}, and \
                     {} changes",
                    changes_recorded(&part),
                ));
            }
        }
        if part.sketches().len() != sketches {
            wrong.push(format!(
                "{} sketches where there were {sketches}",
                part.sketches().len()
            ));
        } else {
            wrong.extend(off_the_boss_s_top(&part, on_the_boss));
        }
        wrong.extend(how_the_bodies_differ(
            part.body(),
            &before,
            "the part before compaction",
        ));
        if !wrong.is_empty() {
            failures.push(format!(
                "{what}, then the history compacted:\n    {}",
                wrong.join("\n    ")
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "compacting the history does not keep a blend step as it was changed:\n  {}",
        failures.join("\n  "),
    );
}

/// The edge from (`LENGTH`, 0, 0) up to the block's top, between its front
/// and its side towards +X: the fifth edge of a step that rounds a corner.
fn the_front_right_upright(body: &Body) -> EdgeName {
    the_edge_between(
        body,
        face(body, -DVec3::Y, 0.0),
        face(body, DVec3::X, LENGTH),
    )
}

#[test]
fn a_blend_step_changed_twice_gives_the_body_laid_with_its_last_values_compacted_or_not() {
    let mut failures = Vec::new();
    for shape in [BlendShape::Chamfer, BlendShape::Fillet] {
        let mut five = the_four_top_edges(a_block().body());
        five.push(the_front_right_upright(a_block().body()));
        let five = Operation::Blend {
            edges: five,
            shape,
            size: SIZE.into(),
        };
        let three = a_blend(3, shape, SIZE);
        let (mut part, blend) = a_block_blended(a_blend(4, shape, SIZE));
        let (laid_that_way, _) = a_block_blended(three.clone());

        let first = part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(five),
        });
        let second = part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(three.clone()),
        });

        let mut wrong = Vec::new();
        if first.is_some() || second.is_some() {
            wrong.push(format!("the changes come back {first:?} then {second:?}"));
        }
        if part.raised_as(blend) != Some(&three) {
            wrong.push(format!(
                "the step reads {:?}, not its last values",
                part.raised_as(blend),
            ));
        }
        wrong.extend(how_the_bodies_differ(
            part.body(),
            laid_that_way.body(),
            "the part laid with three edges",
        ));
        part.compact_history();
        wrong.extend(
            how_the_bodies_differ(
                part.body(),
                laid_that_way.body(),
                "the part laid with three edges",
            )
            .into_iter()
            .map(|said| format!("compacted, {said}")),
        );
        if !wrong.is_empty() {
            failures.push(format!(
                "{shape:?} of four top edges, changed to five then to three:\n    {}",
                wrong.join("\n    ")
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "a blend step changed twice does not stand as its last change:\n  {}",
        failures.join("\n  "),
    );
}

/// The edge `body` draws along X at the foot of the face towards -Y, `high`
/// up, from x = `from` on.
fn the_front_top_from(body: &Body, high: f64, from: f64) -> EdgeName {
    let named: Vec<EdgeName> = body
        .drawn_edges()
        .into_iter()
        .filter(|edge| {
            edge.points.iter().all(|point| {
                point.y.abs() < EXACT && (point.z - high).abs() < EXACT && point.x >= from - EXACT
            })
        })
        .map(|edge| edge.name)
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one front top edge {high} high from x = {from}"
    );
    named[0].clone()
}

/// A boss `long` along X and 10 along Y, `high` up from XY at x = `from`,
/// raised from a sketch of its own: `put_in` puts the sketch and the
/// extrusion in after that many key steps rather than at the end.
fn a_boss(part: &mut PartDocument, (from, long, high): (f64, f64, f64), put_in: Option<usize>) {
    let sketch = Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    };
    match put_in {
        Some(key_step) => part.insert_after(key_step, sketch),
        None => part.apply(sketch),
    };
    let boss = part.sketches().len() - 1;
    rectangle(
        part,
        boss,
        DVec2::new(from, 0.0),
        DVec2::new(from + long, 10.0),
    );
    let raised = Operation::Extrude {
        sketch: boss,
        areas: part.areas_at(boss, &[DVec2::new(from + long / 2.0, 5.0)]),
        distance: high.into(),
        mode: ExtrusionMode::Add,
    };
    match put_in {
        Some(key_step) => part.insert_after(key_step + 1, raised),
        None => part.apply(raised),
    };
}

/// Where the boss raised after the block stands, how long and how high.
const THE_FIRST_BOSS: (f64, f64, f64) = (40.0, 10.0, 5.0);

/// The boss put in before the chamfer: longer than the first, so that its
/// front chamfered and the first boss's front chamfered hold different matter.
const THE_BOSS_PUT_IN: (f64, f64, f64) = (60.0, 15.0, 8.0);

/// The block and a first boss, the block's four top edges chamfered as one
/// step, then a longer boss put in before the chamfer, and the chamfer changed
/// to take the first `top_edges` of the block's top edges and the front of the
/// boss put in: the part, the number of the chamfer, and what the change came
/// back with.
fn a_chamfer_changed_to_take_the_front_of_a_boss_put_in_before_it(
    top_edges: usize,
) -> (PartDocument, u32, Option<Outcome>) {
    let mut part = a_block();
    a_boss(&mut part, THE_FIRST_BOSS, None);
    assert_eq!(
        part.apply(a_blend(4, BlendShape::Chamfer, SIZE)),
        None,
        "the chamfer of the block's top: built"
    );
    let blend = part
        .history
        .steps()
        .last()
        .expect("the chamfer")
        .operations()[0];
    let laid = part.history.steps().len();
    a_boss(&mut part, THE_BOSS_PUT_IN, Some(1));
    assert_eq!(
        part.history.steps().len(),
        laid + 2,
        "the fixture puts a sketch and a boss in before the chamfer",
    );
    let before_the_blend = part.shown_before(&Default::default(), blend).body;
    let mut edges = the_four_top_edges(a_block().body());
    edges.truncate(top_edges);
    edges.push(the_front_top_from(&before_the_blend, 8.0, 60.0));
    let outcome = part.apply(Operation::EditMatter {
        raised_by: blend,
        to: Box::new(Operation::Blend {
            edges,
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        }),
    });
    (part, blend, outcome)
}

#[test]
fn compacting_keeps_a_change_taking_an_edge_of_a_step_put_in_before_the_blend() {
    let mut failures = Vec::new();
    for top_edges in [4, 3] {
        let (mut part, _, outcome) =
            a_chamfer_changed_to_take_the_front_of_a_boss_put_in_before_it(top_edges);
        assert_eq!(outcome, None, "the fixture's change of the chamfer: built");
        let before = part.body().clone();

        part.compact_history();

        let what = format!("{top_edges} of the block's top edges and the front of the boss put in");
        let mut wrong = how_the_bodies_differ(part.body(), &before, "the part before compaction");
        let declined: Vec<u32> = part
            .history
            .steps()
            .iter()
            .filter(|step| step.kind() == StepKind::Blend)
            .flat_map(|step| step.operations().first().copied())
            .filter(|number| part.declined_because(*number).is_some())
            .collect();
        if !declined.is_empty() {
            wrong.push(format!("the blend steps {declined:?} are declined"));
        }
        if !wrong.is_empty() {
            failures.push(format!("{what}:\n    {}", wrong.join("\n    ")));
        }
    }

    assert!(
        failures.is_empty(),
        "compacting a chamfer changed to take the front of a boss put in before it since does \
         not replay to the same part:\n  {}",
        failures.join("\n  "),
    );
}

#[test]
fn a_change_taking_an_edge_of_a_step_put_in_before_the_blend_rounds_that_edge() {
    let (part, blend, outcome) = a_chamfer_changed_to_take_the_front_of_a_boss_put_in_before_it(4);

    let mut laid_that_way = a_block();
    a_boss(&mut laid_that_way, THE_BOSS_PUT_IN, None);
    a_boss(&mut laid_that_way, THE_FIRST_BOSS, None);
    let mut edges = the_four_top_edges(a_block().body());
    edges.push(the_front_top_from(laid_that_way.body(), 8.0, 60.0));
    assert_eq!(
        laid_that_way.apply(Operation::Blend {
            edges,
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        }),
        None,
        "the chamfer of the block's top and the put-in boss's front, laid so: built",
    );
    let mut wrong = Vec::new();
    if outcome.is_some() {
        wrong.push(format!("the change comes back {outcome:?}"));
    }
    if part.declined_because(blend).is_some() {
        wrong.push(format!(
            "the step is declined: {:?}",
            part.declined_because(blend),
        ));
    }
    wrong.extend(how_the_bodies_differ(
        part.body(),
        laid_that_way.body(),
        "the part laid with the boss's front chamfered too",
    ));

    assert!(
        wrong.is_empty(),
        "the chamfer of the block's top, changed to take the front of a boss put in before it \
         since, does not chamfer that front:\n  {}",
        wrong.join("\n  "),
    );
}

#[test]
fn a_step_laid_on_a_boss_another_was_put_in_before_offers_its_edges_and_changes_its_size() {
    let mut part = a_block();
    a_boss(&mut part, THE_FIRST_BOSS, None);
    let mut edges = the_four_top_edges(a_block().body());
    edges.push(the_front_top_from(part.body(), 5.0, 40.0));
    assert_eq!(
        part.apply(Operation::Blend {
            edges,
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        }),
        None,
        "the chamfer of the block's top and the first boss's front: built",
    );
    let blend = part
        .history
        .steps()
        .last()
        .expect("the chamfer")
        .operations()[0];
    a_boss(&mut part, THE_BOSS_PUT_IN, Some(1));
    let mut laid_that_way = a_block();
    a_boss(&mut laid_that_way, THE_BOSS_PUT_IN, None);
    a_boss(&mut laid_that_way, THE_FIRST_BOSS, None);
    let mut expected = the_four_top_edges(a_block().body());
    expected.push(the_front_top_from(laid_that_way.body(), 5.0, 40.0));

    let offered = part.edges_before(blend);
    let outcome = part.apply(Operation::EditMatter {
        raised_by: blend,
        to: Box::new(Operation::Blend {
            edges: offered.clone(),
            shape: BlendShape::Chamfer,
            size: 3.0.into(),
        }),
    });

    assert_eq!(
        laid_that_way.apply(Operation::Blend {
            edges: expected.clone(),
            shape: BlendShape::Chamfer,
            size: 3.0.into(),
        }),
        None,
        "the chamfer of 3, laid with the boss put in already standing: built",
    );
    let mut wrong = Vec::new();
    if offered != expected {
        wrong.push(format!(
            "the step offers {offered:?}, where the part before it names its edges {expected:?}"
        ));
    }
    if outcome.is_some() {
        wrong.push(format!("the change comes back {outcome:?}"));
    }
    wrong.extend(how_the_bodies_differ(
        part.body(),
        laid_that_way.body(),
        "the part laid with a chamfer of 3",
    ));
    part.compact_history();
    wrong.extend(
        how_the_bodies_differ(
            part.body(),
            laid_that_way.body(),
            "the part laid with a chamfer of 3",
        )
        .into_iter()
        .map(|said| format!("compacted, {said}")),
    );

    assert!(
        wrong.is_empty(),
        "a chamfer of the block's top and the first boss's front, a longer boss put in before \
         that boss since, then its size changed to 3 from the edges it offers:\n  {}",
        wrong.join("\n  "),
    );
}

/// The block, `blend` laid on it as its last step: the part, and the number
/// of the blend's operation.
fn a_block_ending_on(blend: Operation) -> (PartDocument, u32) {
    let mut part = a_block();
    let outcome = part.apply(blend.clone());
    assert_eq!(outcome, None, "{blend:?} on the block: built");
    let number = part.history.steps().last().expect("the blend").operations()[0];
    (part, number)
}

/// What differs between the step of number `blend` reopened and laid as `to`,
/// and `part` once « Appliquer » records that change and rebuilds: nothing
/// when they agree. A change declined records nothing; the step laid alone
/// then gives the part before it.
fn how_laying_alone_differs(part: &PartDocument, blend: u32, to: &Operation) -> Vec<String> {
    let reopened = part.step_reopened(blend);
    let tried = reopened.laid(to);
    let mut applied = part.clone();
    let outcome = applied.apply(Operation::EditMatter {
        raised_by: blend,
        to: Box::new(to.clone()),
    });
    let declined = match outcome {
        Some(Outcome::BlendDeclined(reason)) => Some(reason),
        _ => None,
    };
    let mut wrong = Vec::new();
    if tried.declined != declined {
        wrong.push(format!(
            "laid alone, it is declined {:?}, where the change applied comes back {outcome:?}",
            tried.declined,
        ));
    }
    match declined {
        Some(_) => {
            if tried.reduced.is_some() {
                wrong.push(format!("declined, it reads reduced {:?}", tried.reduced));
            }
            wrong.extend(how_the_bodies_differ(
                &tried.body,
                reopened.body(),
                "the part before the step",
            ));
        }
        None => {
            if tried.reduced != applied.reduced_at(blend) {
                wrong.push(format!(
                    "laid alone, it is reduced {:?}, where the part rebuilt reads {:?}",
                    tried.reduced,
                    applied.reduced_at(blend),
                ));
            }
            wrong.extend(how_the_bodies_differ(
                &tried.body,
                applied.body(),
                "the part rebuilt once the change is applied",
            ));
        }
    }
    wrong
}

#[test]
fn a_step_reopened_laid_alone_gives_what_apply_rebuilds() {
    let mut cases: Vec<(&str, PartDocument, u32, Operation)> = Vec::new();

    let (part, blend) = a_block_ending_on(a_blend(4, BlendShape::Fillet, SIZE));
    cases.push((
        "a fillet of the four top edges given a new size",
        part,
        blend,
        a_blend(4, BlendShape::Fillet, 3.0),
    ));

    let (part, blend) = a_block_ending_on(a_blend(1, BlendShape::Fillet, SIZE));
    let fifty = a_blend(1, BlendShape::Fillet, 50.0);
    let mut reduced = part.clone();
    reduced.apply(Operation::EditMatter {
        raised_by: blend,
        to: Box::new(fifty.clone()),
    });
    assert!(
        reduced.reduced_at(blend).is_some(),
        "the fixture's fillet of 50 on the block's front top edge is reduced",
    );
    cases.push((
        "a fillet of the front top edge given 50, which the block reduces",
        part,
        blend,
        fifty,
    ));

    let mut part = a_block();
    a_boss(&mut part, THE_FIRST_BOSS, None);
    assert_eq!(
        part.apply(a_blend(4, BlendShape::Chamfer, SIZE)),
        None,
        "the chamfer of the block's top: built"
    );
    let blend = part
        .history
        .steps()
        .last()
        .expect("the chamfer")
        .operations()[0];
    a_boss(&mut part, THE_BOSS_PUT_IN, Some(1));
    let before_the_blend = part.shown_before(&Default::default(), blend).body;
    let mut edges = the_four_top_edges(a_block().body());
    edges.push(the_front_top_from(&before_the_blend, 8.0, 60.0));
    cases.push((
        "a chamfer of the block's top, a boss put in before it, changed to take that boss's front",
        part,
        blend,
        Operation::Blend {
            edges,
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        },
    ));

    let (mut part, blend) = a_block_ending_on(a_blend(4, BlendShape::Fillet, SIZE));
    let mut five = the_four_top_edges(a_block().body());
    five.push(the_front_right_upright(a_block().body()));
    assert_eq!(
        part.apply(Operation::EditMatter {
            raised_by: blend,
            to: Box::new(Operation::Blend {
                edges: five,
                shape: BlendShape::Fillet,
                size: SIZE.into(),
            }),
        }),
        None,
        "the fixture's first change of the fillet: built",
    );
    cases.push((
        "a fillet of the four top edges changed to five, then to three",
        part,
        blend,
        a_blend(3, BlendShape::Fillet, SIZE),
    ));

    let (part, chamfer, rim) = a_block_chamfered_beside_an_oval();
    cases.push((
        "a chamfer of the block's top moved to the rim of an oval beside it, declined",
        part,
        chamfer,
        Operation::Blend {
            edges: vec![rim],
            shape: BlendShape::Chamfer,
            size: SIZE.into(),
        },
    ));

    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(what, part, blend, to)| {
            let wrong = how_laying_alone_differs(part, *blend, to);
            (!wrong.is_empty()).then(|| format!("{what}:\n    {}", wrong.join("\n    ")))
        })
        .collect();

    assert!(
        failures.is_empty(),
        "a step reopened, laid alone on the part before it, does not give what the change applied \
         rebuilds:\n  {}",
        failures.join("\n  "),
    );
}
