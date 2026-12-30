//! What the user does to a part by hand, beside the model.

use glam::DVec2;
use larissa_part::{ExtrusionMode, Operation, PartDocument, PointRef, VariableChange};
use larissa_sketch::PointId;

/// A circle far from everything, in the sketch of that rank.
pub fn a_circle_in(sketch: usize) -> impl FnOnce(&mut PartDocument) {
    a_circle_at(sketch, 200.0)
}

pub fn a_circle_at(sketch: usize, along: f64) -> impl FnOnce(&mut PartDocument) {
    move |part| {
        records(
            part,
            Operation::AddCircle {
                sketch,
                center: PointRef::New(DVec2::new(along, 200.0)),
                radius: 5.0,
                rim: Vec::new(),
                construction: false,
            },
        );
    }
}

/// The extrusion at that place of the list, one that adds, raised to `distance`.
pub fn an_extrusion_raised_to(position: usize, distance: f64) -> impl FnOnce(&mut PartDocument) {
    move |part| {
        let raised_by = part.history.number_at(position).expect("an operation");
        let Some(Operation::Extrude { sketch, areas, .. }) = part.raised_as(raised_by) else {
            panic!("no extrusion stands at {position}");
        };
        let to = Operation::Extrude {
            sketch: *sketch,
            areas: areas.clone(),
            distance: distance.into(),
            mode: ExtrusionMode::Add,
        };
        records(
            part,
            Operation::EditMatter {
                raised_by,
                to: Box::new(to),
            },
        );
    }
}

/// A corner of sketch 3 dragged to that height: read_part has one line for it,
/// wherever the corner goes.
pub fn a_move_of_a_corner(up: f64) -> impl FnOnce(&mut PartDocument) {
    move |part| {
        records(
            part,
            Operation::MovePoint {
                sketch: 2,
                point: PointId(0),
                position: DVec2::new(-10.0, up),
                merged_into: None,
                on: Vec::new(),
                let_go: false,
            },
        );
    }
}

pub fn a_variable(name: &str) -> impl FnOnce(&mut PartDocument) {
    let added = VariableChange::Added {
        name: name.to_string(),
        formula: 7.0.into(),
    };
    move |part| part.change_variable(added).expect("nothing to refuse")
}

pub fn an_undo(part: &mut PartDocument) {
    assert!(part.undo(), "the user could not undo");
}

/// What was done in `later`, a copy of the part worked on since, done to the
/// part by the user instead.
pub fn what_was_done_in(later: &PartDocument) -> impl FnOnce(&mut PartDocument) {
    move |part| {
        let since = part.history.next_number();
        let history = &later.history;
        for (place, operation) in history.operations().iter().enumerate() {
            if history.number_at(place) >= Some(since) {
                records(part, operation.clone());
            }
        }
    }
}

/// What a gesture records; one the part refused would leave the test with
/// nothing done by hand.
fn records(part: &mut PartDocument, operation: Operation) {
    let number = part.history.next_number();
    part.apply(operation);
    assert_eq!(part.history.next_number(), number + 1, "refused by hand");
}
