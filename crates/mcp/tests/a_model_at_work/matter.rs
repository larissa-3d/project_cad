//! Parts that hold matter, and ways to read of it what a model reads and what
//! the file holds.

use glam::DVec3;
use larissa_part::PartDocument;
use serde_json::{Value, json};

use super::{Model, at};

pub fn rectangle(model: &mut Model, sketch: u32, corner: (f64, f64), opposite: (f64, f64)) {
    model.done(
        "draw_rectangle",
        json!({
            "sketch": sketch,
            "corner": at(corner.0, corner.1),
            "opposite": at(opposite.0, opposite.1),
        }),
    );
}

pub fn circle(model: &mut Model, sketch: u32, center: (f64, f64), radius: f64) {
    model.done(
        "draw_circle",
        json!({"sketch": sketch, "center": at(center.0, center.1), "radius": radius}),
    );
}

/// Sketch 1 on the xy plane holding a rectangle of 40 along x by 30 along y,
/// from the origin. "line 1" is 40 long.
pub fn a_rectangle() -> Model {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (0.0, 0.0), (40.0, 30.0));
    model
}

/// That rectangle raised by 10, up from the xy plane: a block of 12000 mm3,
/// made by step 3.
pub fn a_block() -> Model {
    let mut model = a_rectangle();
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    model
}

/// The block, and sketch 2 empty on its top face.
pub fn a_block_with_a_sketch_on_top() -> Model {
    let mut model = a_block();
    let top = the_top(&mut model);
    model.done("start_sketch", json!({"face": top}));
    model
}

/// The block with a round pocket of radius 5, 4 deep, cut in its top by step 6.
pub fn a_block_with_a_pocket() -> Model {
    let mut model = a_block_with_a_sketch_on_top();
    circle(&mut model, 2, (20.0, 15.0), 5.0);
    model.done(
        "extrude",
        json!({"sketch": 2, "distance": -4.0, "mode": "cut"}),
    );
    model
}

/// What `describe_body` answers.
pub fn body(model: &mut Model) -> Value {
    model
        .done("describe_body", json!({}))
        .answer
        .expect("describe_body answers with the body")
}

/// What `describe_part` answers.
pub fn part(model: &mut Model) -> Value {
    model
        .done("describe_part", json!({}))
        .answer
        .expect("describe_part answers with the part")
}

pub fn faces(body: &Value) -> Vec<Value> {
    body["faces"].as_array().expect("a list of faces").clone()
}

pub fn edges(body: &Value) -> Vec<Value> {
    body["edges"].as_array().expect("a list of edges").clone()
}

pub fn vector(value: &Value) -> DVec3 {
    let along = |axis: &str| {
        value[axis]
            .as_f64()
            .unwrap_or_else(|| panic!("no {axis} in {value}"))
    };
    DVec3::new(along("x"), along("y"), along("z"))
}

pub fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("not a number: {value}"))
}

pub fn name_of(entry: &Value) -> String {
    entry["name"].as_str().expect("a name").to_string()
}

/// The flat face looking that way which stands furthest that way: what a model
/// picks as the top one, given up.
pub fn face_looking(body: &Value, way: DVec3) -> Value {
    faces(body)
        .into_iter()
        .filter(|face| face["kind"] == "flat" && vector(&face["normal"]).distance(way) < 1e-6)
        .max_by(|one, other| {
            let reach = |face: &Value| vector(&face["point"]).dot(way);
            reach(one).total_cmp(&reach(other))
        })
        .unwrap_or_else(|| panic!("no flat face looks along {way} in {body}"))
}

pub fn the_top(model: &mut Model) -> String {
    name_of(&face_looking(&body(model), DVec3::Z))
}

/// The edge running between those two places, either way round.
pub fn edge_between(body: &Value, one: [f64; 3], other: [f64; 3]) -> Value {
    let (one, other) = (DVec3::from(one), DVec3::from(other));
    let near = |a: DVec3, b: DVec3| a.distance(b) < 1e-6;
    edges(body)
        .into_iter()
        .find(|edge| {
            let (from, to) = (vector(&edge["from"]), vector(&edge["to"]));
            (near(from, one) && near(to, other)) || (near(from, other) && near(to, one))
        })
        .unwrap_or_else(|| panic!("no edge from {one} to {other} in {body}"))
}

/// The names of the two long edges of the block's top, 40 each, which do not
/// meet.
pub fn the_long_top_edges(model: &mut Model) -> [String; 2] {
    let body = body(model);
    [0.0, 30.0].map(|y| name_of(&edge_between(&body, [0.0, y, 10.0], [40.0, y, 10.0])))
}

fn volume_of(part: &PartDocument) -> f64 {
    part.body().volume() * part.scale().powi(3)
}

/// Holds the matter of the file, read again, and what the model is told of it,
/// to a volume worked out by hand, in mm3.
pub fn holds_a_volume_of(model: &mut Model, expected: f64) {
    let within = 1e-6 * expected.max(1.0);
    let in_the_file = volume_of(&model.in_the_file());
    assert!(
        (in_the_file - expected).abs() < within,
        "the file holds {in_the_file} mm3, not {expected}"
    );
    let told = number(&body(model)["volume"]);
    assert!(
        (told - expected).abs() < within,
        "the model is told {told} mm3, not {expected}"
    );
}

/// The step a command answers it did.
pub fn step_answered(report: &larissa_mcp::Report) -> usize {
    report
        .answer
        .as_ref()
        .and_then(|answer| answer["step"].as_u64())
        .unwrap_or_else(|| panic!("the step is not answered: {report:?}")) as usize
}

/// Holds a refusal to words a reader has, none of them the name of a case of
/// the code.
pub fn is_in_plain_words(said: &str) {
    for case in [
        "Unsupported",
        "Profile",
        "Unverified",
        "Lost(",
        "Gone",
        "Declined",
        "Some(",
    ] {
        assert!(!said.contains(case), "{case} is said to the model: {said}");
    }
}
