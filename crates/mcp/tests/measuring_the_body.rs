//! A model measures the matter as « Mesurer » does with no sketch open, and
//! changes nothing: `measure {of}`, `of` one or two names `describe_body`
//! gives. `describe_body` lists `corners` for it, each its `name` (`corner 3`)
//! and where it stands, `at`.
//!
//! Answers, in millimetres: an edge, `length`; a face, `area` and `perimeter`,
//! its holes' included, null where no edge runs round it; two corners, two
//! edges or one of each, the shortest `distance` between them, `from` and `to`,
//! its two ends, the first name's first, and `along`, how far it reaches along
//! `x`, `y` and `z`.
//!
//! What the hand reads nothing of is refused: a corner alone (`two`), a face
//! with anything else (`alone`), one thing twice (`twice`), no name or three
//! (`one or two`), and a name the part has not, given back with
//! `describe_body`.
//!
//! - `describe_body` gives the corners — `the_body_lists_its_corners`
//! - one thing — `an_edge_has_its_length_and_a_face_its_area_and_its_perimeter`
//! - two — `two_corners_or_edges_have_a_distance`
//! - millimetres whatever the scale — `a_measure_is_in_millimetres`
//! - refusals — `what_has_no_measure_is_refused`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_rectangle, body, edge_between, edges, face_looking, name_of,
    number, vector,
};
use a_model_at_work::{Model, is_near};
use glam::DVec3;
use serde_json::{Value, json};

fn corner(body: &Value, at: [f64; 3]) -> String {
    body["corners"]
        .as_array()
        .unwrap_or_else(|| panic!("the description lists no corners: {body}"))
        .iter()
        .find(|corner| vector(&corner["at"]).distance(DVec3::from(at)) < 1e-6)
        .map(name_of)
        .unwrap_or_else(|| panic!("no corner at {at:?} in {body}"))
}

fn edge(body: &Value, one: [f64; 3], other: [f64; 3]) -> String {
    name_of(&edge_between(body, one, other))
}

fn measured(model: &mut Model, of: Value) -> Value {
    let before = model.standing();
    let report = model.done("measure", json!({"of": of}));
    assert_eq!(before, model.standing(), "measuring changed something");
    assert!(report.made.is_empty() && report.notes.is_empty());
    report.answer.expect("a measure")
}

#[test]
fn the_body_lists_its_corners() {
    let mut model = a_block();
    let read = body(&mut model);
    assert_eq!(read["corners"].as_array().map(Vec::len), Some(8), "{read}");
    for x in [0.0, 40.0] {
        for y in [0.0, 30.0] {
            for z in [0.0, 10.0] {
                assert!(corner(&read, [x, y, z]).starts_with("corner "));
            }
        }
    }
}

#[test]
fn an_edge_has_its_length_and_a_face_its_area_and_its_perimeter() {
    let mut model = a_block_with_a_pocket();
    let read = body(&mut model);
    let long = edge(&read, [0.0, 0.0, 10.0], [40.0, 0.0, 10.0]);
    assert!(is_near(
        number(&measured(&mut model, json!([long]))["length"]),
        40.0
    ));
    let rim = edges(&read)
        .iter()
        .find(|edge| edge["from"] == edge["to"])
        .map(name_of)
        .expect("the pocket has a round rim");
    assert!(is_near(
        number(&measured(&mut model, json!([rim]))["length"]),
        10.0 * PI
    ));

    let top = name_of(&face_looking(&read, DVec3::Z));
    let face = measured(&mut model, json!([top]));
    assert!(is_near(number(&face["area"]), 1200.0 - 25.0 * PI), "{face}");
    assert!(
        is_near(number(&face["perimeter"]), 140.0 + 10.0 * PI),
        "{face}"
    );
}

#[test]
fn two_corners_or_edges_have_a_distance() {
    let mut model = a_block();
    let read = body(&mut model);
    let one = corner(&read, [0.0, 0.0, 10.0]);
    let other = corner(&read, [40.0, 30.0, 10.0]);

    let across = measured(&mut model, json!([other, one]));

    assert!(is_near(number(&across["distance"]), 50.0), "{across}");
    assert!(
        vector(&across["from"]).distance(DVec3::new(40.0, 30.0, 10.0)) < 1e-6
            && vector(&across["to"]).distance(DVec3::new(0.0, 0.0, 10.0)) < 1e-6,
        "{across}"
    );
    assert!(
        vector(&across["along"]).distance(DVec3::new(40.0, 30.0, 0.0)) < 1e-6,
        "{across}"
    );

    let far = edge(&read, [0.0, 30.0, 10.0], [40.0, 30.0, 10.0]);
    let foot = corner(&read, [0.0, 0.0, 0.0]);
    let slant = measured(&mut model, json!([foot, far]));
    assert!(
        is_near(number(&slant["distance"]), 1000.0_f64.sqrt()),
        "{slant}"
    );
    let low = edge(&read, [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let between = measured(&mut model, json!([low, far]));
    assert!(
        is_near(number(&between["distance"]), 1000.0_f64.sqrt()),
        "{between}"
    );
}

#[test]
fn a_measure_is_in_millimetres() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    let read = body(&mut model);
    let long = edge(&read, [0.0, 0.0, 10.0], [80.0, 0.0, 10.0]);
    assert!(is_near(
        number(&measured(&mut model, json!([long]))["length"]),
        80.0
    ));
    let top = name_of(&face_looking(&read, DVec3::Z));
    let face = measured(&mut model, json!([top]));
    assert!(is_near(number(&face["area"]), 4800.0), "{face}");
    assert!(is_near(number(&face["perimeter"]), 280.0), "{face}");
    let ends = [[0.0, 0.0, 10.0], [80.0, 60.0, 10.0]].map(|at| corner(&read, at));
    let across = measured(&mut model, json!(ends));
    assert!(is_near(number(&across["distance"]), 100.0), "{across}");
    assert!(is_near(number(&across["along"]["x"]), 80.0), "{across}");
}

#[test]
fn what_has_no_measure_is_refused() {
    let mut model = a_block();
    let read = body(&mut model);
    let top = name_of(&face_looking(&read, DVec3::Z));
    let one = corner(&read, [0.0, 0.0, 10.0]);
    let long = edge(&read, [0.0, 0.0, 10.0], [40.0, 0.0, 10.0]);

    for (of, words) in [
        (json!([one]), "two"),
        (json!([top, one]), "alone"),
        (json!([top, "face 1"]), "alone"),
        (json!([long, long]), "twice"),
        (json!([]), "one or two"),
        (json!([one, long, top]), "one or two"),
        (json!(["corner 99"]), "corner 99"),
        (json!(["corner 99"]), "describe_body"),
        (json!(["edge 0"]), "describe_body"),
        (json!(["face 99"]), "describe_body"),
    ] {
        let said = model.refused("measure", json!({"of": of}));
        assert!(said.contains(words), "{of}: {said}");
    }
}
