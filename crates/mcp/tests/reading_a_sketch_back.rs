//! A model reads a sketch back: `describe_sketch {sketch}` answers with
//!
//! - `points`: `{name, x, y}` in millimetres, the origin first;
//! - `lines`: `{name, from, to, construction}`, ends named as points;
//! - `circles`: `{name, center, radius, construction}`;
//! - `arcs`: `{name, center, start, end, radius, sweep_degrees, construction}`;
//! - `ellipses`: `{name, center, first_axis, second_axis, construction}`,
//!   the axes named as lines;
//! - `areas`: `{inside: {x, y}, area}`, a place inside each closed area and its
//!   size in mm2, which is what a later extrusion is told the area by;
//! - `dimensions` and `rules`: lists, `{rule, of: [names]}` for a rule;
//! - `degrees_of_freedom`: what the sketch still lets move.
//!
//! - an empty sketch, every list there —
//!   `an_empty_sketch_is_described_with_all_its_lists`
//! - an area inside another keeps outside the one inside it —
//!   `an_area_inside_another_is_told_apart_by_its_inside_place`
//! - the degrees of freedom are the sketch's own —
//!   `the_degrees_of_freedom_are_those_of_the_sketch`
//! - `of_which_grips`, how many of those are only a circle's own rim point
//!   sliding round it, which shifts nothing drawn: a circle placed and sized
//!   has one left, of which one, and one whose rim point a line hangs on none —
//!   `a_rim_point_that_only_slides_is_told_from_what_can_still_move`,
//!   `a_rim_point_something_hangs_on_is_no_grip`; the description of
//!   `describe_sketch` says what it is — `the_grips_are_explained`
//! - reading changes nothing, and what was undone is not read —
//!   `reading_a_sketch_changes_nothing`,
//!   `what_was_undone_is_no_longer_described`
//! - an unknown sketch is refused —
//!   `a_sketch_nobody_started_is_refused_when_described`

mod a_model_at_work;

use a_model_at_work::{Model, at, line, place_of};
use glam::DVec2;
use serde_json::{Value, json};

#[test]
fn an_empty_sketch_is_described_with_all_its_lists() {
    let mut model = Model::with_a_sketch();

    let sketch = model.describe(1);

    assert_eq!(sketch["sketch"], 1);
    assert_eq!(
        sketch["points"],
        json!([{"name": "origin", "x": 0.0, "y": 0.0}])
    );
    for list in [
        "lines",
        "circles",
        "arcs",
        "ellipses",
        "areas",
        "dimensions",
        "rules",
    ] {
        assert_eq!(
            sketch[list],
            json!([]),
            "{list} of an empty sketch: {sketch}"
        );
    }
    assert!(
        sketch["degrees_of_freedom"].is_u64(),
        "no count of degrees of freedom: {sketch}"
    );
}

#[test]
fn an_area_inside_another_is_told_apart_by_its_inside_place() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_rectangle",
        json!({"sketch": 1, "corner": at(0.0, 0.0), "opposite": at(40.0, 30.0)}),
    );
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 15.0), "radius": 5}),
    );

    let sketch = model.describe(1);

    let areas = sketch["areas"].as_array().expect("a list of areas");
    assert_eq!(
        areas.len(),
        2,
        "a rectangle and the circle in it: {areas:?}"
    );
    let inside = |area: &serde_json::Value| {
        DVec2::new(
            area["inside"]["x"].as_f64().expect("an x"),
            area["inside"]["y"].as_f64().expect("a y"),
        )
    };
    let centre = DVec2::new(20.0, 15.0);
    let in_the_circle = areas
        .iter()
        .filter(|area| inside(area).distance(centre) < 5.0)
        .count();
    let in_the_frame = areas
        .iter()
        .filter(|area| {
            let place = inside(area);
            place.distance(centre) > 5.0
                && (0.0..40.0).contains(&place.x)
                && (0.0..30.0).contains(&place.y)
        })
        .count();
    assert_eq!(
        (in_the_circle, in_the_frame),
        (1, 1),
        "each area is not told by a place of its own: {areas:?}"
    );
}

#[test]
fn the_degrees_of_freedom_are_those_of_the_sketch() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_rectangle",
        json!({"sketch": 1, "corner": at(10.0, 5.0), "opposite": at(50.0, 35.0)}),
    );
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 15.0), "radius": 5}),
    );

    let sketch = model.describe(1);

    let file = model.in_the_file();
    let held = file.sketches()[0].freedom(file.scale()).degrees_of_freedom;
    assert_eq!(sketch["degrees_of_freedom"], json!(held));
    assert!(held > 0, "a drawing with nothing dimensioned is free");
    assert!(place_of(&sketch, "origin").length() < 1e-9);
}

#[test]
fn reading_a_sketch_changes_nothing() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 15.0), "radius": 5}),
    );
    let before = model.standing();

    model.describe(1);

    assert_eq!(
        before,
        model.standing(),
        "describing wrote a step or a file"
    );
}

#[test]
fn what_was_undone_is_no_longer_described() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 15.0), "radius": 5}),
    );
    model.done("undo", json!({}));

    let sketch = model.describe(1);

    assert_eq!(sketch["circles"], json!([]), "{sketch}");
    assert_eq!(sketch["areas"], json!([]), "{sketch}");
}

#[test]
fn a_sketch_nobody_started_is_refused_when_described() {
    let mut model = Model::with_a_sketch();

    let said = model.refused("describe_sketch", json!({"sketch": 7}));

    assert!(
        said.contains("no sketch 7") && said.contains("its sketches: 1"),
        "the refusal names neither the sketch asked nor the ones there are: {said}"
    );
}

fn a_circle_placed_and_sized() -> Model {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 15.0), "radius": 5}),
    );
    for (of, value) in [
        (json!(["circle 1"]), 10),
        (json!(["origin", "point 1", "x axis"]), 20),
        (json!(["origin", "point 1", "y axis"]), 15),
    ] {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": of, "value": value}),
        );
    }
    model
}

fn freedom(model: &mut Model) -> (Value, Value) {
    let sketch = model.describe(1);
    (
        sketch["degrees_of_freedom"].clone(),
        sketch["of_which_grips"].clone(),
    )
}

#[test]
fn a_rim_point_that_only_slides_is_told_from_what_can_still_move() {
    let mut model = a_circle_placed_and_sized();
    assert_eq!(freedom(&mut model), (json!(1), json!(1)));

    model.done("draw_line", line((100.0, 50.0), (130.0, 70.0)));
    assert_eq!(freedom(&mut model), (json!(5), json!(1)));

    let mut alone = Model::with_a_sketch();
    alone.done("draw_line", line((100.0, 50.0), (130.0, 70.0)));
    assert_eq!(freedom(&mut alone), (json!(4), json!(0)));
}

#[test]
fn a_rim_point_something_hangs_on_is_no_grip() {
    let mut model = a_circle_placed_and_sized();
    model.done(
        "draw_line",
        json!({"sketch": 1, "from": {"point": "point 2"}, "to": at(60.0, 60.0)}),
    );
    assert_eq!(freedom(&mut model), (json!(3), json!(0)));
}

#[test]
fn the_grips_are_explained() {
    let tools = larissa_mcp::Command::tools();
    let tool = tools.iter().find(|tool| tool.name == "describe_sketch");
    let said = &tool.expect("the tool is listed").description;
    assert!(said.contains("`of_which_grips`"), "{said}");
}
