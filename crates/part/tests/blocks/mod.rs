//! A plate two work on, and its history as the list shows it.

#![allow(dead_code)]

use glam::{DVec2, DVec3};
use larissa_part::history::{Block, Line, Listed, SectionAsked, SideDrawing};
use larissa_part::{ExtrusionMode, Hold, Operation, PartDocument, PointRef};
use larissa_sketch::WorkPlane;

use crate::two_at_work::{THE_MODEL, a_line_at, a_sketch, an_empty_part, by_a_model, by_hand};

pub fn a_rectangle(sketch: usize, low: (f64, f64), high: (f64, f64)) -> Operation {
    Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low.into()),
        opposite: PointRef::New(high.into()),
        construction: false,
    }
}

pub fn a_circle(sketch: usize, at: (f64, f64), radius: f64) -> Operation {
    Operation::AddCircle {
        sketch,
        center: PointRef::New(at.into()),
        radius,
        rim: Vec::new(),
        construction: false,
    }
}

pub fn raised(part: &PartDocument, sketch: usize, at: (f64, f64), distance: f64) -> Operation {
    let areas = part.areas_at(sketch, &[DVec2::from(at)]);
    assert_eq!(areas.len(), 1, "no area of sketch {sketch} at {at:?}");
    Operation::Extrude {
        sketch,
        areas,
        distance: distance.into(),
        mode: ExtrusionMode::Add,
    }
}

pub fn a_section(offset: f64) -> Operation {
    Operation::SaveSection(SectionAsked {
        plane: WorkPlane::XZ,
        on: None,
        offset,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    })
}

/// Sketch 1, a rectangle and its extrusion by the user: 1, 2 and 3.
pub fn a_plate() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(0, (0.0, 0.0), (40.0, 30.0)));
    let plate = raised(&part, 0, (1.0, 1.0), 10.0);
    by_hand(&mut part, plate);
    part
}

pub fn holds(part: &mut PartDocument, step: u32) {
    let held = part.hold(THE_MODEL, Hold::Step(step));
    assert_eq!(held, Ok(()), "step {step} is not held");
}

/// The plate, sketch 1 held by the model, which drills it twice, 4 and 6; the
/// user draws beside it meanwhile, 5 a sketch and 7 a line in it.
pub fn a_plate_drilled_beside_the_user() -> PartDocument {
    let mut part = a_plate();
    holds(&mut part, 1);
    by_a_model(&mut part, a_circle(0, (10.0, 15.0), 5.0));
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_circle(0, (30.0, 15.0), 2.0));
    by_hand(&mut part, a_line_at(1, 100.0));
    part.release(THE_MODEL);
    part
}

fn read(part: &PartDocument, line: &Line) -> String {
    let number = part.history.number_at(line.position).expect("in the list");
    let undone = if line.undone { "-" } else { "" };
    let current = if line.current { "*" } else { "" };
    format!("{undone}{number}{current}")
}

/// The list as it is shown, each line by the number of its operation: `-4`
/// undone, `4*` where the part stands, `[4 6]` a block, `[4 6]+` one that can be
/// put back.
pub fn listed(part: &PartDocument) -> String {
    let shown = part.history.listed();
    let shown = shown.iter().map(|one| match one {
        Listed::Line(line) => read(part, line),
        Listed::Block(Block {
            lines,
            can_be_put_back,
            ..
        }) => {
            let lines: Vec<String> = lines.iter().map(|line| read(part, line)).collect();
            let more = if *can_be_put_back { "+" } else { "" };
            format!("[{}]{more}", lines.join(" "))
        }
    });
    shown.collect::<Vec<_>>().join(" ")
}

/// What `stand_after` is given for a click on the line of that number.
pub fn back_to(part: &PartDocument, number: u32) -> usize {
    let listed = part.history.listed().into_iter();
    let mut lines = listed.flat_map(|one| match one {
        Listed::Line(line) => vec![line],
        Listed::Block(block) => block.lines,
    });
    let at = |line: &Line| part.history.number_at(line.position);
    let found = lines.find(|line| at(line) == Some(number));
    found.unwrap_or_else(|| panic!("no line {number}")).back_to
}
