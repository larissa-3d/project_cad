//! Slice 2 of #1370: while a step is held, what a model reads and the names it
//! is given are those of the part as it stands just after what is held, and the
//! report says so, `working_at`. `hold` is in `a_step_is_held.rs`.
//!
//! - the body, by `describe_body` and in the text of `read_part`, which opens a
//!   line with "working at sketch 2" and still lists the later steps, each said
//!   `later` — `the_body_read_is_that_of_the_part_there`
//! - a picture is ordered of the part there, with its names, no sketch of a
//!   later step drawn — `a_picture_is_of_the_part_there`
//! - a name given by `describe_body` is the one `measure` and `start_sketch`
//!   take; what a new step takes is in `work_goes_in_where_a_step_is_held.rs` —
//!   `a_name_read_there_is_taken_there`
//!   Both are things the slab changes: an edge it shortens, a face it covers
//! - with the whole part held, everything is read —
//!   `with_the_whole_part_held_everything_is_read`

mod a_model_at_work;
mod an_application_running;

use a_model_at_work::matter::{edge_between, edges, face_looking, faces, name_of, number, vector};
use a_model_at_work::read_text::{after, said_of};
use an_application_running::either_place::{
    PLATE, Placed, SLAB, a_plate_a_square_and_a_slab, answer_of, everywhere, is_worth, working_at,
};
use glam::DVec3;
use serde_json::{Value, json};

fn body_of(placed: &mut Placed) -> Value {
    answer_of(&placed.done("describe_body", json!({}))).clone()
}

fn volume_told(placed: &mut Placed) -> f64 {
    number(&body_of(placed)["volume"])
}

fn text_of(placed: &mut Placed) -> String {
    let report = placed.done("read_part", json!({}));
    answer_of(&report).as_str().expect("a text").to_string()
}

#[test]
fn the_body_read_is_that_of_the_part_there() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");

        let read = placed.done("describe_body", json!({}));
        let text = text_of(&mut placed);

        let place = placed.place();
        assert_eq!(working_at(&read), "sketch 2", "{place}");
        let told = number(&answer_of(&read)["volume"]);
        assert!(is_worth(told, PLATE), "{place}: {told} mm3");
        assert_eq!(faces(answer_of(&read)).len(), 6, "{place}");
        assert_eq!(after(said_of(&text, "body"), "volume"), PLATE, "{place}");
        assert!(text.contains("working at sketch 2"), "{place}:\n{text}");
        for (step, is_later) in [(3, false), (5, false), (6, true), (8, true)] {
            let said = said_of(&text, &format!("step {step}"));
            assert_eq!(said.contains("later"), is_later, "step {step}: {said}");
        }

        placed.done("release", json!({}));
        let told = volume_told(&mut placed);
        assert!(is_worth(told, PLATE + SLAB), "{place}: {told} mm3");
        let text = text_of(&mut placed);
        assert!(!text.contains("working at"), "{place}:\n{text}");
        assert!(!text.contains("later"), "{place}:\n{text}");
    }
}

#[test]
fn a_picture_is_of_the_part_there() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        let body = body_of(&mut placed);
        let there: Vec<String> = faces(&body)
            .iter()
            .chain(&edges(&body))
            .map(name_of)
            .collect();

        let report = placed.done("look_at_part", json!({"views": ["top"]}));

        let place = placed.place();
        let order = placed.last_order();
        assert_eq!(working_at(&report), "sketch 2", "{place}");
        assert!(is_worth(order.volume, PLATE), "{place}: {}", order.volume);
        assert_eq!(order.names, there, "{place}");
        assert_eq!(order.sketches, [1], "{place}: the ranks of those drawn");
        assert_eq!(
            answer_of(&report)["sketches_not_drawn"],
            json!(["sketch 1"])
        );

        placed.done("release", json!({}));
        placed.done("look_at_part", json!({"views": ["top"]}));
        assert!(is_worth(placed.last_order().volume, PLATE + SLAB));
    }
}

#[test]
fn a_name_read_there_is_taken_there() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.holds("sketch 2");
        let body = body_of(&mut placed);
        let edge = edge_between(&body, [40.0, 0.0, 0.0], [40.0, 0.0, 10.0]);
        let side = face_looking(&body, DVec3::X);

        let length = placed.done("measure", json!({"of": [name_of(&edge)]}));
        let area = placed.done("measure", json!({"of": [name_of(&side)]}));
        let sketched = placed.done("start_sketch", json!({"face": name_of(&side)}));

        let place = placed.place();
        assert_eq!(working_at(&length), "sketch 2", "{place}");
        let told = number(&answer_of(&length)["length"]);
        assert!(is_worth(told, 10.0), "{place}: {told}");
        let told = number(&answer_of(&area)["area"]);
        assert!(is_worth(told, 300.0), "{place}: {told}");
        let origin = vector(&answer_of(&sketched)["origin"]);
        assert!((origin.x - 40.0).abs() < 1e-6, "{place}: {origin}");
        assert_eq!(placed.order(), [0, 2, 3, 8, 5, 7], "{place}");
    }
}

#[test]
fn with_the_whole_part_held_everything_is_read() {
    for mut placed in everywhere(a_plate_a_square_and_a_slab) {
        placed.done("hold", json!({"whole_part": true}));
        let told = volume_told(&mut placed);
        assert!(is_worth(told, PLATE + SLAB), "{}: {told}", placed.place());
    }
}
