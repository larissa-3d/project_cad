//! One part a model works on, on the screen or in its file with no application:
//! what is held to be the same in both is tried in both.
//!
//! The part most of it is tried on is a plate, a square drawn over it, then a
//! slab the user raised across the plate since: what the model does with the
//! square is seen to go in before the slab or after it.

use chrono::Utc;
use larissa_mcp::Report;
use larissa_part::{Files, PartDocument};
use serde_json::{Value, json};

use super::by_hand::what_was_done_in;
use super::pictured::{Noting, Order, Orders};
use super::{AnApplication, Drawer, on_the_screen, sentence};
use crate::a_model_at_work::Model;
use crate::a_model_at_work::matter::{a_block, rectangle};

/// The plate alone, in mm3; what the slab adds to it; and what the square cuts
/// through the plate, a hole the slab then fills up to its own height.
pub const PLATE: f64 = 12_000.0;
pub const SLAB: f64 = 2_400.0;
pub const HOLE: f64 = 1_000.0;
pub const FILLED: f64 = 400.0;

/// Steps 1 to 5: the plate, 40 by 30 by 10, sketch 1 raised by step 3; and
/// sketch 2 on the xy plane, step 4, a square of 10 from (10, 10), step 5.
pub fn a_plate_and_a_square() -> Model {
    let mut model = a_block();
    model.done("start_sketch", json!({"plane": "xy"}));
    rectangle(&mut model, 2, (10.0, 10.0), (20.0, 20.0));
    model
}

/// Three steps more, by hand: a rectangle of 60 by 30 from the origin, in a
/// sketch of its own on the xy plane that is to have that number, raised by 4.
/// The model reads its file again since.
pub fn a_slab_across(model: &mut Model, sketch: u32) {
    let mut hand = model.copy();
    hand.done("start_sketch", json!({"plane": "xy"}));
    rectangle(&mut hand, sketch, (0.0, 0.0), (60.0, 30.0));
    hand.done(
        "extrude",
        json!({"sketch": sketch, "distance": 4.0, "mode": "add"}),
    );
    let mut part = model.in_the_file();
    what_was_done_in(&hand.in_the_file())(&mut part);
    let saved = part.save(&model.disk, model.path(), Utc::now());
    saved.expect("the part is saved");
    model.done("open_part", json!({"path": model.path()}));
}

/// The eight steps, the slab in sketch 3 raised by step 8.
pub fn a_plate_a_square_and_a_slab() -> Model {
    let mut model = a_plate_and_a_square();
    a_slab_across(&mut model, 3);
    model
}

/// The cut of the plate through the square of sketch 2.
pub fn cut_the_square() -> Value {
    json!({"sketch": 2, "distance": 10.0, "mode": "cut"})
}

pub struct Placed {
    pub model: Model,
    /// None in a file with no application.
    pub application: Option<AnApplication>,
    orders: Orders,
}

/// That part on the screen, then in its file.
pub fn everywhere(made: impl Fn() -> Model) -> [Placed; 2] {
    let (model, application) = on_the_screen(&made());
    let orders = application.window().orders.clone();
    let on_the_screen = Placed {
        model,
        application: Some(application),
        orders,
    };
    [on_the_screen, in_its_file(&made())]
}

fn in_its_file(made: &Model) -> Placed {
    let orders = Orders::default();
    let session = Model::session_on(&made.disk).with_pictures(Noting {
        drawer: Drawer("the server"),
        orders: orders.clone(),
    });
    let mut model = Model::served_by(session, made.disk.clone());
    model.done("open_part", json!({"path": made.path()}));
    Placed {
        model,
        application: None,
        orders,
    }
}

/// What a refusal has to leave as it was.
#[derive(Debug, PartialEq)]
pub struct Left {
    operations: usize,
    in_effect: usize,
    bytes: Vec<u8>,
}

impl Placed {
    pub fn place(&self) -> &'static str {
        match self.application {
            Some(_) => "on the screen",
            None => "in the file",
        }
    }

    /// The part where it is worked on, whole.
    pub fn part(&self) -> PartDocument {
        match &self.application {
            Some(application) => application.part(),
            None => self.model.in_the_file(),
        }
    }

    pub fn volume(&self) -> f64 {
        let part = self.part();
        part.body().volume() * part.scale().powi(3)
    }

    /// The user changes the part: on the screen, or in the file, which the
    /// model finds changed.
    pub fn by_hand(&self, change: impl FnOnce(&mut PartDocument)) {
        match &self.application {
            Some(application) => application.by_hand(change),
            None => {
                let mut part = self.model.in_the_file();
                change(&mut part);
                let saved = part.save(&self.model.disk, self.model.path(), Utc::now());
                saved.expect("the part is saved");
            }
        }
    }

    pub fn done(&mut self, name: &str, arguments: Value) -> Report {
        let place = self.place();
        let answered = self.model.ask(name, arguments.clone());
        answered.unwrap_or_else(|refusal| panic!("{place}, {name} {arguments}: {refusal}"))
    }

    pub fn holds(&mut self, step: &str) -> Report {
        self.done("hold", json!({ "step": step }))
    }

    /// The sentence of a command refused, which left everything as it was.
    pub fn refused(&mut self, name: &str, arguments: Value) -> String {
        let before = self.left();
        let said = sentence(&mut self.model, name, arguments);
        assert_eq!(before, self.left(), "{}, {name}: {said}", self.place());
        assert!(!said.contains("no command named"), "{said}");
        said
    }

    pub fn left(&self) -> Left {
        let part = self.part();
        Left {
            operations: part.history.operations().len(),
            in_effect: part.history.in_effect().count(),
            bytes: self.model.disk.read(self.model.path()).expect("the file"),
        }
    }

    /// The last picture asked for.
    pub fn last_order(&self) -> Order {
        let orders = self.orders.lock().expect("the orders");
        orders.last().expect("a picture was asked for").clone()
    }

    /// The steps in effect, in the order of the part, each by the place in the
    /// list of what opened it.
    pub fn order(&self) -> Vec<usize> {
        order_of(&self.part())
    }
}

pub fn order_of(part: &PartDocument) -> Vec<usize> {
    let history = &part.history;
    let in_effect: Vec<usize> = history.in_effect().map(|(place, _)| place).collect();
    let opened = history.steps().iter().filter_map(|step| {
        let opening = step.operations().first()?;
        history.position_of(*opening)
    });
    opened.filter(|place| in_effect.contains(place)).collect()
}

/// Where the names and the measures of a report are of, as the model reads it.
pub fn working_at(report: &Report) -> Value {
    serde_json::to_value(report).expect("a report is written")["working_at"].clone()
}

pub fn answer_of(report: &Report) -> &Value {
    report.answer.as_ref().expect("an answer")
}

pub fn is_worth(told: f64, expected: f64) -> bool {
    (told - expected).abs() < 1e-6 * expected.max(1.0)
}
