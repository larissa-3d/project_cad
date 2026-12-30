//! A part with a block in its history, the user and a model each doing a step
//! in the part itself, and what is asked of the block on the screen.

use glam::DVec2;
use larissa_part::{
    ExtrusionMode, Hold, Holder, Operation, PartDocument, PointRef, VariableChange,
};
use larissa_sketch::WorkPlane;

use super::held::click_near;
use super::{in_the_file, the_block};
use crate::driver::{self, App};

pub const THE_MODEL: Holder = Holder(1);

pub const TAKE_BACK: &str = "Tout annuler";
pub const PUT_BACK: &str = "Remettre";
pub const QUESTION: &str = "Interrompre le modèle ?";

pub fn by_hand(part: &mut PartDocument, operation: Operation) {
    let number = part.history.next_number();
    part.apply(operation);
    assert_eq!(part.history.next_number(), number + 1, "not recorded");
}

pub fn by_the_model(part: &mut PartDocument, operation: Operation) {
    by_that_model(part, THE_MODEL, operation);
}

pub fn by_that_model(part: &mut PartDocument, model: Holder, operation: Operation) {
    let mut copy = part.copy_to_work_on_as(model);
    let since = copy.history.mark();
    by_hand(&mut copy, operation);
    copy.history.sign_as_a_model(since);
    copy.take_holds_of(part);
    *part = copy;
}

pub fn a_sketch_on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

pub fn a_circle(sketch: usize, x: f64, radius: f64) -> Operation {
    Operation::AddCircle {
        sketch,
        center: PointRef::New(DVec2::new(x, 20.0)),
        radius,
        rim: Vec::new(),
        construction: false,
    }
}

pub fn a_line(sketch: usize) -> Operation {
    Operation::AddSegment {
        sketch,
        start: PointRef::New(DVec2::new(-150.0, -20.0)),
        end: PointRef::New(DVec2::new(150.0, -20.0)),
        construction: false,
    }
}

pub fn a_variable(name: &str) -> Operation {
    Operation::Variable(VariableChange::Added {
        name: name.to_string(),
        formula: 7.0.into(),
    })
}

/// The block; the model holds its sketch and drills it by 4 and 6, the user
/// draws in a sketch of their own by 5 and 7.
pub fn a_block_drilled() -> PartDocument {
    let mut part = the_block();
    let held = part.hold(THE_MODEL, Hold::Step(1));
    held.expect("nothing else is held");
    by_the_model(&mut part, a_circle(0, 20.0, 5.0));
    by_hand(&mut part, a_sketch_on(WorkPlane::XZ));
    by_the_model(&mut part, a_circle(0, 80.0, 8.0));
    by_hand(&mut part, a_line(1));
    part.release(THE_MODEL);
    part
}

/// The steps in effect in the file, by the numbers of their operations.
pub fn stands(test: &str) -> Vec<u32> {
    let part = in_the_file(test, "Bloc");
    let history = &part.history;
    let places = history.in_effect().map(|(place, _)| place);
    places
        .map(|place| history.number_at(place).expect("in the list"))
        .collect()
}

pub fn undo(app: &mut App) {
    driver::press_with_command(app, egui::Key::Z);
}

pub fn answers(app: &mut App, button: &str) {
    answers_to(app, QUESTION, button);
}

/// Clicks that answer of the question that reads so.
pub fn answers_to(app: &mut App, question: &str, button: &str) {
    let near = driver::where_it_reads(app, question);
    let near = near.unwrap_or_else(|| panic!("« {question} »: {:?}", driver::said(app)));
    click_near(app, near, button);
}

/// That model draws in a sketch of its own a rectangle beside the block.
pub fn a_rectangle_of_the_model_s() -> PartDocument {
    let mut part = the_block();
    by_the_model(&mut part, a_sketch_on(WorkPlane::XY));
    let rectangle = Operation::AddRectangle {
        sketch: 1,
        corner: PointRef::New(DVec2::new(140.0, 0.0)),
        opposite: PointRef::New(DVec2::new(180.0, 30.0)),
        construction: false,
    };
    by_the_model(&mut part, rectangle);
    part
}

/// That rectangle raised.
pub fn raised(part: &PartDocument, distance: f64) -> Operation {
    Operation::Extrude {
        sketch: 1,
        areas: part.areas_at(1, &[DVec2::new(150.0, 10.0)]),
        distance: distance.into(),
        mode: ExtrusionMode::Add,
    }
}
