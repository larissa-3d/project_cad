//! What a step of the part rests on: every step, and every variable, whose
//! change could change it.
//!
//! Slice 1 of #1370, its criterion "The lock covers the step and what it
//! depends on"; what the lock does is in
//! `what_is_held_is_not_changed_by_hand.rs`.
//!
//! The names asserted:
//! - `PartDocument::rests_on(&self, step: u32) -> RestsOn`, `step` being the
//!   number of the operation that opened the step, as `raised_as` takes it;
//! - `larissa_part::RestsOn { steps: BTreeSet<u32>, variables:
//!   BTreeSet<VariableId> }`, `Default`: the steps by that same number, in
//!   effect only, the step asked about left out. All the way down: what a step
//!   rests on brings what that one rests on. A number that opens no step in
//!   effect rests on nothing.
//!
//! The links, as the part stands — a step of matter is read as `raised_as`
//! gives it, a section as it was last edited:
//! - an extrusion or a revolution, adding or cutting, rests on its sketch —
//!   `an_extrusion_rests_on_its_sketch_and_on_no_other_matter`
//! - a change of a step of matter moves its links with it —
//!   `a_step_of_matter_changed_rests_on_what_it_now_stands_on`
//! - a sketch on a section rests on that section —
//!   `a_sketch_on_a_section_rests_on_the_section`
//! - a sketch on a plane rests on nothing —
//!   `a_sketch_on_a_plane_rests_on_nothing_wherever_it_stands`
//! - a sketch or a section on a face, and a blend, rest on every step of matter
//!   before them in the order of the part —
//!   `a_sketch_on_a_face_rests_on_the_matter_before_it`,
//!   `a_section_on_a_face_rests_on_the_matter_before_it`,
//!   `a_blend_rests_on_the_matter_before_it_in_the_order_of_the_part`
//! - a size written from a variable rests on it, and on those it is written
//!   from in turn — `a_step_rests_on_the_variables_under_its_sizes`,
//!   `a_drawing_rests_on_the_variables_of_its_values_and_of_its_tools`
//! - what is undone holds nothing —
//!   `what_is_undone_rests_on_nothing_and_nothing_rests_on_it`

use std::collections::BTreeSet;

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, SectionAsked, SideDrawing};
use larissa_part::{
    ExtrusionMode, Formula, Operation, PartDocument, PointRef, VariableChange, VariableId,
};
use larissa_sketch::{Corner, DimensionTarget, SegmentId, WorkPlane};

fn a_part() -> PartDocument {
    let now = "2026-12-29T09:00:00Z".parse().expect("a date");
    PartDocument::new("Bracket", now)
}

/// Records an operation, and says its number.
fn done(part: &mut PartDocument, operation: Operation) -> u32 {
    let number = part.history.next_number();
    part.apply(operation);
    assert_eq!(
        part.history.next_number(),
        number + 1,
        "the fixture wants its operation recorded",
    );
    number
}

fn put_in(part: &mut PartDocument, key_step: usize, operation: Operation) -> u32 {
    let number = part.history.next_number();
    part.insert_after(key_step, operation);
    assert_eq!(
        part.history.next_number(),
        number + 1,
        "the fixture wants its operation put in",
    );
    number
}

fn on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

/// A square of side 10 whose low corner is at `from` along the sketch's first
/// axis.
fn a_square_in(part: &mut PartDocument, sketch: usize, from: f64) {
    done(
        part,
        Operation::AddRectangle {
            sketch,
            corner: PointRef::New(DVec2::new(from, 0.0)),
            opposite: PointRef::New(DVec2::new(from + 10.0, 10.0)),
            construction: false,
        },
    );
}

fn raised(part: &PartDocument, sketch: usize, from: f64, distance: Formula) -> Operation {
    Operation::Extrude {
        sketch,
        areas: part.areas_at(sketch, &[DVec2::new(from + 5.0, 5.0)]),
        distance,
        mode: ExtrusionMode::Add,
    }
}

/// A sketch on XY with a square at `from`, raised by 10: the numbers of both.
fn a_block(part: &mut PartDocument, from: f64) -> [u32; 2] {
    let sketch = part.sketches().len();
    let drawn = done(part, on(WorkPlane::XY));
    a_square_in(part, sketch, from);
    let extrusion = raised(part, sketch, from, 10.0.into());
    [drawn, done(part, extrusion)]
}

/// The face looking up over that place of XY, as a click there anchors it.
fn the_top_over(part: &PartDocument, place: DVec2) -> (WorkPlane, FaceAnchor) {
    let face = part
        .body()
        .ray_hit(place.extend(100.0), DVec3::NEG_Z)
        .expect("a face under that place")
        .face;
    let offered = part.body().plane_of(face).expect("a flat face");
    let up = DVec3::Y;
    (
        WorkPlane::from_face(&offered.corners, offered.normal, up),
        FaceAnchor { face, up },
    )
}

fn a_section(plane: WorkPlane, on: Option<FaceAnchor>) -> SectionAsked {
    SectionAsked {
        plane,
        on,
        offset: 5.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }
}

fn variable(part: &mut PartDocument, name: &str, formula: &str) -> VariableId {
    let formula = part.variables().read(formula).expect("it reads");
    part.change_variable(VariableChange::Added {
        name: name.to_string(),
        formula,
    })
    .expect("nothing to refuse");
    part.variables().named(name).expect("the variable is there")
}

fn read(part: &PartDocument, text: &str) -> Formula {
    part.variables().read(text).expect("it reads")
}

fn assert_rests_on(part: &PartDocument, step: u32, steps: &[u32], variables: &[VariableId]) {
    let rests = part.rests_on(step);
    assert_eq!(
        (rests.steps, rests.variables),
        (
            steps.iter().copied().collect::<BTreeSet<_>>(),
            variables.iter().copied().collect::<BTreeSet<_>>(),
        ),
        "what step {step} rests on, {:?}, as (steps, variables)",
        part.raised_as(step),
    );
}

#[test]
fn an_extrusion_rests_on_its_sketch_and_on_no_other_matter() {
    let mut part = a_part();
    let [first, first_raised] = a_block(&mut part, 0.0);
    let [second, second_raised] = a_block(&mut part, 40.0);
    let hole = done(&mut part, on(WorkPlane::XY));
    a_square_in(&mut part, 2, 5.0);
    let cut = Operation::Extrude {
        sketch: 2,
        areas: part.areas_at(2, &[DVec2::new(10.0, 5.0)]),
        distance: 20.0.into(),
        mode: ExtrusionMode::Cut,
    };
    let cut = done(&mut part, cut);

    assert_rests_on(&part, first_raised, &[first], &[]);
    assert_rests_on(&part, second_raised, &[second], &[]);
    assert_rests_on(&part, cut, &[hole], &[]);
}

#[test]
fn a_step_of_matter_changed_rests_on_what_it_now_stands_on() {
    let mut part = a_part();
    let [first, extrusion] = a_block(&mut part, 0.0);
    let second = done(&mut part, on(WorkPlane::XY));
    a_square_in(&mut part, 1, 40.0);
    let depth = variable(&mut part, "depth", "7");
    assert_rests_on(&part, extrusion, &[first], &[]);

    let to = Box::new(raised(&part, 1, 40.0, read(&part, "depth")));
    done(
        &mut part,
        Operation::EditMatter {
            raised_by: extrusion,
            to,
        },
    );
    assert_rests_on(&part, extrusion, &[second], &[depth]);

    part.undo();
    assert_rests_on(&part, extrusion, &[first], &[]);
}

#[test]
fn a_sketch_on_a_section_rests_on_the_section() {
    let mut part = a_part();
    let [first, extrusion] = a_block(&mut part, 0.0);
    let section = done(
        &mut part,
        Operation::SaveSection(a_section(WorkPlane::XZ, None)),
    );
    let plane = part.sections()[0].cutting_plane().expect("it cuts");
    let drawn = done(
        &mut part,
        Operation::CreateSketchOnSection { section: 0, plane },
    );
    assert_rests_on(&part, section, &[], &[]);
    assert_rests_on(&part, drawn, &[section], &[]);

    let (plane, face) = the_top_over(&part, DVec2::new(5.0, 5.0));
    done(
        &mut part,
        Operation::EditSection {
            section: 0,
            to: a_section(plane, Some(face)),
        },
    );
    assert_rests_on(&part, drawn, &[first, extrusion, section], &[]);
}

#[test]
fn a_sketch_on_a_plane_rests_on_nothing_wherever_it_stands() {
    let mut part = a_part();
    let [first, _] = a_block(&mut part, 0.0);
    let last = done(&mut part, on(WorkPlane::XZ));
    a_square_in(&mut part, 1, 0.0);

    assert_rests_on(&part, first, &[], &[]);
    assert_rests_on(&part, last, &[], &[]);
}

#[test]
fn a_sketch_on_a_face_rests_on_the_matter_before_it() {
    let mut part = a_part();
    let [first, first_raised] = a_block(&mut part, 0.0);
    let [second, second_raised] = a_block(&mut part, 40.0);
    let aside = done(&mut part, on(WorkPlane::YZ));
    let (plane, face) = the_top_over(&part, DVec2::new(5.0, 5.0));
    let on_the_face = done(
        &mut part,
        Operation::CreateSketch {
            plane,
            on: Some(face),
        },
    );
    a_block(&mut part, 80.0);

    let before = [first, first_raised, second, second_raised];
    assert_rests_on(&part, on_the_face, &before, &[]);
    assert_rests_on(&part, aside, &[], &[]);
}

#[test]
fn a_section_on_a_face_rests_on_the_matter_before_it() {
    let mut part = a_part();
    let block = a_block(&mut part, 0.0);
    let (plane, face) = the_top_over(&part, DVec2::new(5.0, 5.0));
    let section = done(
        &mut part,
        Operation::SaveSection(a_section(plane, Some(face))),
    );
    a_block(&mut part, 40.0);

    assert_rests_on(&part, section, &block, &[]);
}

/// A fillet of one edge of the first block, of 1 mm.
fn a_fillet(part: &PartDocument) -> Operation {
    let (_, top) = the_top_over(part, DVec2::new(5.0, 5.0));
    let edge = part
        .body()
        .edge_names()
        .into_iter()
        .find(|name| {
            name.between
                .iter()
                .any(|side| side.contains(&(top.face as u32)))
        })
        .expect("an edge of the top");
    Operation::Blend {
        edges: vec![edge],
        shape: BlendShape::Fillet,
        size: 1.0.into(),
    }
}

#[test]
fn a_blend_rests_on_the_matter_before_it_in_the_order_of_the_part() {
    let mut part = a_part();
    let [first, first_raised] = a_block(&mut part, 0.0);
    let [second, second_raised] = a_block(&mut part, 40.0);
    let fillet = a_fillet(&part);
    let at_the_end = done(&mut part, fillet);
    let everything = [first, first_raised, second, second_raised];
    assert_rests_on(&part, at_the_end, &everything, &[]);

    part.undo();
    let fillet = a_fillet(&part);
    let after_the_first = put_in(&mut part, 1, fillet);
    assert_rests_on(&part, after_the_first, &[first, first_raised], &[]);

    let (plane, face) = the_top_over(&part, DVec2::new(45.0, 5.0));
    let on_the_face = done(
        &mut part,
        Operation::CreateSketch {
            plane,
            on: Some(face),
        },
    );
    assert_rests_on(
        &part,
        on_the_face,
        &[first, first_raised, after_the_first, second, second_raised],
        &[],
    );
}

#[test]
fn a_step_rests_on_the_variables_under_its_sizes() {
    let mut part = a_part();
    let base = variable(&mut part, "base", "4");
    let double = variable(&mut part, "double", "base * 2");
    let depth = variable(&mut part, "depth", "double + 1");
    let aside = variable(&mut part, "aside", "base + 1");
    let drawn = done(&mut part, on(WorkPlane::XY));
    a_square_in(&mut part, 0, 0.0);
    let extrusion = raised(&part, 0, 0.0, read(&part, "depth"));
    let extrusion = done(&mut part, extrusion);

    assert_rests_on(&part, extrusion, &[drawn], &[base, double, depth]);
    assert_rests_on(&part, drawn, &[], &[]);
    assert!(
        !part.rests_on(extrusion).variables.contains(&aside),
        "a variable written from the same one is not under the extrusion",
    );
}

#[test]
fn a_drawing_rests_on_the_variables_of_its_values_and_of_its_tools() {
    let mut part = a_part();
    let base = variable(&mut part, "base", "2");
    let width = variable(&mut part, "width", "base * 6");
    let rounding = variable(&mut part, "rounding", "1");
    let drawn = done(&mut part, on(WorkPlane::XY));
    a_square_in(&mut part, 0, 0.0);
    let width_read = read(&part, "width");
    done(
        &mut part,
        Operation::Gesture(vec![Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Length(SegmentId(0)),
            value: width_read,
            placement: None,
        }]),
    );
    assert_rests_on(&part, drawn, &[], &[base, width]);

    let radius = read(&part, "rounding");
    done(
        &mut part,
        Operation::Fillet {
            sketch: 0,
            corners: vec![Corner::Between(SegmentId(0).into(), SegmentId(1).into())],
            radius,
            construction: false,
        },
    );
    let extrusion = raised(&part, 0, 0.0, 3.0.into());
    let extrusion = done(&mut part, extrusion);
    assert_rests_on(&part, drawn, &[], &[base, width, rounding]);
    assert_rests_on(&part, extrusion, &[drawn], &[base, width, rounding]);
}

#[test]
fn what_is_undone_rests_on_nothing_and_nothing_rests_on_it() {
    let mut part = a_part();
    let [first, first_raised] = a_block(&mut part, 0.0);
    let (plane, face) = the_top_over(&part, DVec2::new(5.0, 5.0));
    let on_the_face = Operation::CreateSketch {
        plane,
        on: Some(face),
    };
    let last = done(&mut part, on_the_face);
    assert_rests_on(&part, last, &[first, first_raised], &[]);

    part.undo();
    assert_rests_on(&part, last, &[], &[]);
    part.redo();
    assert_rests_on(&part, last, &[first, first_raised], &[]);

    let never_given = part.history.next_number() + 7;
    assert_rests_on(&part, never_given, &[], &[]);
}
