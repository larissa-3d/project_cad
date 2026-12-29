//! Closes #1422.
//! - the bracket above, its thickness changed from 6 to 8 by its variable, has
//!   no alert, and the same volume —
//!   `a_bracket_whose_thickness_a_variable_changed_raises_no_alert` (the volume
//!   is the arithmetic's at 8: an L, less two holes through its base)
//! - a face really leaning by a ten-thousandth of a degree under a hole is
//!   still told unstable —
//!   `a_face_leaning_a_ten_thousandth_of_a_degree_under_a_hole_is_still_told`
//!
//! The bracket stands on the origin. Its four rules hold the underside and the
//! top of the base, and both faces of the upright; its four dimensions are the
//! length, the height, and the two thicknesses, each measured from the inner
//! corner to the side across. Drawn at 6 it is exact, and the change leaves a
//! corner of the base some hundredths of a nanometre off level, while the
//! other sides stand exact: no one turn lays the holes square to both faces,
//! and the step was told unstable. The same bracket with its six sides ruled
//! met it too, and is held with it.
//!
//! What the kernel reads as no lean is held in `larissa_solid`, in
//! `brep/combine/tests/unstable.rs`.

use std::f64::consts::PI;

use glam::DVec2;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_part::{Formula, PartDocument, VariableChange, VariableId};
use larissa_sketch::{Constraint, DimensionTarget, PointId, SegmentId, SketchAxis, WorkPlane};
use larissa_solid::Lean;

/// How deep every part here is raised.
const DEEP: f64 = 30.0;
const HOLE: f64 = 3.0;

/// The sides of the L, in the order drawn from the origin: the underside, the
/// end of the base, its top, the inside of the upright, its top, its back.
const FOUR_RULES: [usize; 4] = [0, 2, 3, 5];
const SIX_RULES: [usize; 6] = [0, 1, 2, 3, 4, 5];

fn blank() -> PartDocument {
    PartDocument::new("Bracket", "2026-01-02T09:00:00Z".parse().expect("a date"))
}

/// A closed outline drawn on XZ from the origin, corner `n` being point `n`.
fn outlined(document: &mut PartDocument, corners: &[DVec2]) {
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
    assert_eq!(corners[0], DVec2::ZERO, "drawn from the origin");
    for side in 0..corners.len() {
        let end = match corners.get(side + 1) {
            Some(next) => PointRef::New(*next),
            None => PointRef::Existing(PointId(0)),
        };
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(PointId(side)),
            end,
            construction: false,
        });
    }
}

/// The outline raised, then two holes of radius 3 cut along Z through what
/// stands at `places` along X; the number of the step that cut them.
fn raised_and_bored(document: &mut PartDocument, inside: DVec2, places: [f64; 2]) -> u32 {
    let areas = document.areas_at(0, &[inside]);
    document.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: DEEP.into(),
        mode: ExtrusionMode::Add,
    });
    let (low, high) = document.body().bounds().expect("some matter");
    let middle = (low.y + high.y) / 2.0;
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let centers = places.map(|x| DVec2::new(x, middle));
    for center in centers {
        document.apply(Operation::AddCircle {
            sketch: 1,
            center: PointRef::New(center),
            radius: HOLE,
            rim: Vec::new(),
            construction: false,
        });
    }
    let areas = document.areas_at(1, &centers);
    document.apply(Operation::Extrude {
        sketch: 1,
        areas,
        distance: 100.0.into(),
        mode: ExtrusionMode::Cut,
    });
    document
        .history
        .steps()
        .last()
        .expect("a step")
        .operations()[0]
}

/// The bracket, `long` by `high`, 6 thick by its variable, and the number of
/// the step that bored it.
fn bracket(long: f64, high: f64, rules: &[usize]) -> (PartDocument, u32) {
    let mut document = blank();
    document
        .change_variable(VariableChange::Added {
            name: "thickness".to_string(),
            formula: Formula::Number(6.0),
        })
        .expect("a first variable");
    let corners = [
        [0.0, 0.0],
        [long, 0.0],
        [long, 6.0],
        [6.0, 6.0],
        [6.0, high],
        [0.0, high],
    ];
    outlined(&mut document, &corners.map(DVec2::from));
    for &side in rules {
        let axis = match side % 2 {
            0 => SketchAxis::U,
            _ => SketchAxis::V,
        };
        document.apply(Operation::Constrain {
            sketch: 0,
            constraint: Constraint::AxisParallel {
                segment: SegmentId(side),
                axis,
            },
        });
    }
    let thickness = document
        .variables()
        .read("thickness")
        .expect("a formula that reads");
    let from_the_inner_corner = |side: usize| DimensionTarget::PointToSegment {
        point: PointId(3),
        segment: SegmentId(side),
    };
    for (target, value) in [
        (DimensionTarget::Length(SegmentId(0)), long.into()),
        (DimensionTarget::Length(SegmentId(5)), high.into()),
        (from_the_inner_corner(0), thickness.clone()),
        (from_the_inner_corner(5), thickness),
    ] {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target,
            value,
            placement: None,
        });
    }
    let bored = raised_and_bored(&mut document, DVec2::splat(3.0), [20.0, long - 12.0]);
    (document, bored)
}

#[test]
fn a_bracket_whose_thickness_a_variable_changed_raises_no_alert() {
    let mut wrong = Vec::new();
    for (long, high) in [(60.0, 40.0), (80.0, 60.0), (70.0, 50.0)] {
        for rules in [&FOUR_RULES[..], &SIX_RULES[..]] {
            let case = format!("{long} by {high}, {} rules", rules.len());
            let (mut document, bored) = bracket(long, high, rules);
            let drawn = document.unstable_at(bored);
            assert_eq!(drawn, None, "{case}: as drawn, at 6");

            document
                .change_variable(VariableChange::Edited {
                    variable: VariableId(0),
                    name: "thickness".to_string(),
                    formula: Formula::Number(8.0),
                })
                .expect("the bracket holds at 8");

            assert!(!document.is_declined(bored), "{case}: bored at 8");
            let expected = (long + high - 8.0) * 8.0 * DEEP - 2.0 * PI * HOLE * HOLE * 8.0;
            let volume = document.body().volume();
            assert!(
                (volume - expected).abs() <= 1e-9 * expected,
                "{case}: {volume} against {expected}"
            );
            if let Some(unstable) = document.unstable_at(bored) {
                wrong.push(format!("{case}: {unstable:?}"));
            }
        }
    }

    assert!(wrong.is_empty(), "told unstable:\n{}", wrong.join("\n"));
}

#[test]
fn a_face_leaning_a_ten_thousandth_of_a_degree_under_a_hole_is_still_told() {
    let mut document = blank();
    let rise = 60.0 * 1e-4_f64.to_radians().tan();
    let corners = [[0.0, 0.0], [60.0, 0.0], [60.0, 20.0 + rise], [0.0, 20.0]];
    outlined(&mut document, &corners.map(DVec2::from));

    let bored = raised_and_bored(&mut document, DVec2::splat(3.0), [20.0, 40.0]);

    let unstable = document.unstable_at(bored).expect("the lean is told");
    assert_eq!(unstable.lean, Lean::Square);
    assert!(
        (unstable.degrees - 1e-4).abs() <= 1e-9,
        "told at {} of a degree",
        unstable.degrees
    );
    let middle = 20.0 + rise / 2.0;
    let expected = 60.0 * middle * DEEP - 2.0 * PI * HOLE * HOLE * middle;
    let volume = document.body().volume();
    assert!(
        (volume - expected).abs() <= 1e-9 * expected,
        "{volume} against {expected}"
    );
}
