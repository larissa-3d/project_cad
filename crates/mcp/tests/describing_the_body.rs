//! A model reads the matter of the part: `describe_body {}` changes nothing and
//! answers, in millimetres and in the part's own axes,
//!
//! - `volume`, and the box round the matter: its lowest and highest corners
//!   `from` and `to`, `{x, y, z}`, and its `size`; those three null when the
//!   part holds no matter;
//! - `faces`: `{name, kind, normal, point, area, step}`. `kind` is `flat`,
//!   `cylinder`, `cone`, `sphere`, `torus` or `elliptic` (a wall raised from an
//!   ellipse); `point` is a place on the face and in its matter, not in a hole
//!   of it; `normal` points out of the matter there; `step` is the step that
//!   made it;
//! - `edges`: `{name, from, to, length, faces}`, a closed edge ending where it
//!   starts, `faces` naming the two it lies between.
//!
//! Names are `face 5` and `edge 7`, short enough to be written on a picture.
//! They are those of the part as it stands: a command takes them, and they are
//! read again after each change.
//!
//! - an empty part; a block —
//!   `a_part_with_no_matter_has_no_face`,
//!   `a_block_is_told_by_its_faces_and_its_edges`
//! - the top face is told by its normal and its place —
//!   `the_top_face_is_told_by_its_normal_and_its_place`
//! - what is curved, what a face with a hole is, and the step that made each —
//!   `a_pocket_is_told_from_the_block_it_is_cut_in`,
//!   `each_curved_face_says_its_kind`
//! - in millimetres whatever the scale —
//!   `the_body_is_read_in_millimetres`
//! - reading changes nothing —
//!   `reading_the_body_changes_nothing`

mod a_model_at_work;

use std::collections::HashSet;
use std::f64::consts::PI;

use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_rectangle, body, circle, edge_between, edges, face_looking,
    faces, name_of, number, rectangle, vector,
};
use a_model_at_work::{Model, at, is_near, texts};
use glam::DVec3;
use serde_json::{Value, json};

fn the_only_face_of_kind(body: &Value, kind: &str) -> Value {
    let mut found: Vec<Value> = faces(body)
        .into_iter()
        .filter(|face| face["kind"] == kind)
        .collect();
    assert_eq!(found.len(), 1, "one {kind} in {body}");
    found.remove(0)
}

/// Whether every name is that word and a number, and none given twice.
fn are_named(entries: &[Value], word: &str) {
    let mut seen = HashSet::new();
    for entry in entries {
        let name = name_of(entry);
        let number = name.strip_prefix(word).and_then(|n| n.strip_prefix(' '));
        assert!(
            number.is_some_and(|n| n.parse::<u32>().is_ok()),
            "{name} is not {word} and a number"
        );
        assert!(seen.insert(name.clone()), "{name} is given twice");
    }
}

#[test]
fn a_part_with_no_matter_has_no_face() {
    let mut model = a_rectangle();

    let body = body(&mut model);

    assert!(is_near(number(&body["volume"]), 0.0), "{body}");
    assert_eq!(body["faces"], json!([]), "{body}");
    assert_eq!(body["edges"], json!([]), "{body}");
    for bound in ["from", "to", "size"] {
        assert_eq!(body.get(bound), Some(&Value::Null), "{bound}: {body}");
    }
}

#[test]
fn a_block_is_told_by_its_faces_and_its_edges() {
    let mut model = a_block();

    let body = body(&mut model);

    assert!(is_near(number(&body["volume"]), 12000.0), "{body}");
    let size = DVec3::new(40.0, 30.0, 10.0);
    assert!(vector(&body["size"]).distance(size) < 1e-6, "{body}");
    let (faces, edges) = (faces(&body), edges(&body));
    assert_eq!((faces.len(), edges.len()), (6, 12), "{body}");
    are_named(&faces, "face");
    are_named(&edges, "edge");
    assert!(faces.iter().all(|face| face["step"] == 3), "{body}");
    let known: HashSet<String> = faces.iter().map(name_of).collect();
    for edge in &edges {
        let length = vector(&edge["from"]).distance(vector(&edge["to"]));
        assert!(is_near(number(&edge["length"]), length), "{edge}");
        let between = texts(&edge["faces"]);
        assert!(
            between.len() == 2 && between.iter().all(|face| known.contains(*face)),
            "{edge} does not name its two faces"
        );
    }
}

#[test]
fn the_top_face_is_told_by_its_normal_and_its_place() {
    let mut model = a_block();
    let body = body(&mut model);

    let top = face_looking(&body, DVec3::Z);

    let point = vector(&top["point"]);
    assert!(
        is_near(point.z, 10.0)
            && (0.0..=40.0).contains(&point.x)
            && (0.0..=30.0).contains(&point.y),
        "{top}"
    );
    assert!(is_near(number(&top["area"]), 1200.0), "{top}");
    let front = face_looking(&body, DVec3::NEG_Y);
    assert!(is_near(number(&front["area"]), 400.0), "{front}");
    let edge = edge_between(&body, [0.0, 0.0, 10.0], [40.0, 0.0, 10.0]);
    let between: HashSet<&str> = texts(&edge["faces"]).into_iter().collect();
    let (top, front) = (name_of(&top), name_of(&front));
    assert_eq!(between, HashSet::from([top.as_str(), front.as_str()]));
}

#[test]
fn a_pocket_is_told_from_the_block_it_is_cut_in() {
    let mut model = a_block_with_a_pocket();
    let body = body(&mut model);

    let wall = the_only_face_of_kind(&body, "cylinder");
    assert_eq!(wall["step"], 6, "{wall}");
    assert!(
        (number(&wall["area"]) - 40.0 * PI).abs() < 1e-6,
        "a wall of radius 5, 4 high: {wall}"
    );
    let axis = DVec3::new(20.0, 15.0, vector(&wall["point"]).z);
    let from_the_axis = vector(&wall["point"]) - axis;
    assert!(is_near(from_the_axis.length(), 5.0), "not on it: {wall}");
    let inwards = -from_the_axis.normalize();
    assert!(
        vector(&wall["normal"]).distance(inwards) < 1e-6,
        "the wall of a pocket looks out of the matter, to its axis: {wall}"
    );

    let top = face_looking(&body, DVec3::Z);
    assert_eq!(top["step"], 3, "the top is the block's: {top}");
    let point = vector(&top["point"]);
    assert!(is_near(point.z, 10.0), "{top}");
    assert!(
        point.distance(DVec3::new(20.0, 15.0, 10.0)) > 5.0,
        "in the hole of the face: {top}"
    );
    let floor = faces(&body)
        .into_iter()
        .find(|face| is_near(number(&face["area"]), 25.0 * PI))
        .unwrap_or_else(|| panic!("no floor of the pocket in {body}"));
    assert_eq!(floor["step"], 6, "{floor}");
    assert!(is_near(vector(&floor["point"]).z, 6.0), "{floor}");
    let rims: Vec<Value> = edges(&body)
        .into_iter()
        .filter(|edge| vector(&edge["from"]).distance(vector(&edge["to"])) < 1e-6)
        .collect();
    assert_eq!(rims.len(), 2, "two closed edges: {body}");
    for rim in rims {
        assert!(is_near(number(&rim["length"]), 10.0 * PI), "{rim}");
        assert!(texts(&rim["faces"]).contains(&name_of(&wall).as_str()));
    }
}

#[test]
fn each_curved_face_says_its_kind() {
    let turned = |draw: fn(&mut Model)| {
        let mut model = Model::with_a_sketch();
        draw(&mut model);
        model.done(
            "revolve",
            json!({"sketch": 1, "axis": "y axis", "angle": 360.0, "mode": "add"}),
        );
        body(&mut model)
    };

    the_only_face_of_kind(&turned(|model| circle(model, 1, (20.0, 0.0), 5.0)), "torus");
    let cone = turned(|model| {
        for (from, to) in [
            ((0.0, 0.0), (10.0, 0.0)),
            ((10.0, 0.0), (0.0, 20.0)),
            ((0.0, 20.0), (0.0, 0.0)),
        ] {
            model.done("draw_line", a_model_at_work::line(from, to));
        }
    });
    the_only_face_of_kind(&cone, "cone");
    let ball = turned(|model| {
        model.done(
            "draw_arc",
            json!({
                "sketch": 1,
                "center": at(0.0, 0.0),
                "start": at(0.0, -10.0),
                "end": at(0.0, 10.0),
            }),
        );
        model.done(
            "draw_line",
            a_model_at_work::line((0.0, 10.0), (0.0, -10.0)),
        );
    });
    the_only_face_of_kind(&ball, "sphere");

    let mut oval = Model::with_a_sketch();
    oval.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(60.0, 10.0),
            "first_end": at(80.0, 10.0),
            "reach": at(60.0, 20.0),
        }),
    );
    oval.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    the_only_face_of_kind(&body(&mut oval), "elliptic");
}

#[test]
fn the_body_is_read_in_millimetres() {
    let mut model = Model::with_a_sketch();
    rectangle(&mut model, 1, (0.0, 0.0), (40.0, 30.0));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );

    let body = body(&mut model);

    let size = DVec3::new(80.0, 60.0, 10.0);
    assert!(vector(&body["size"]).distance(size) < 1e-6, "{body}");
    let top = face_looking(&body, DVec3::Z);
    assert!(is_near(number(&top["area"]), 4800.0), "{top}");
    assert!(is_near(vector(&top["point"]).z, 10.0), "{top}");
    let edge = edge_between(&body, [0.0, 0.0, 10.0], [80.0, 0.0, 10.0]);
    assert!(is_near(number(&edge["length"]), 80.0), "{edge}");
}

#[test]
fn reading_the_body_changes_nothing() {
    let mut model = a_block_with_a_pocket();
    model.done("undo", json!({}));
    let before = model.standing();

    let read = body(&mut model);

    assert_eq!(read["faces"].as_array().map(Vec::len), Some(6), "{read}");
    assert_eq!(before, model.standing(), "describing wrote something");
}
