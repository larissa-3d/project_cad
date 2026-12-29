//! A model draws arcs as the application's arc tool does: always from the
//! start round to the end, counter-clockwise, as it records them.
//!
//! Arguments. `draw_arc` (centre, start, end): `sketch`, `center`, `start`,
//! `end` (places); the end is brought back onto the circle the start fixes, so
//! only its direction from the centre counts. `draw_arc_through` (the
//! application's "arc by its ends"): `sketch`, `from`, `to`, `through` (places
//! the curve passes through); the arc is recorded from whichever end makes the
//! turn counter-clockwise through the third place. Each takes `construction`
//! (optional).
//!
//! - an arc by its centre, its start and the direction of its end —
//!   `an_arc_runs_counter_clockwise_from_its_start_to_where_its_end_points`
//! - an arc through a point, whichever end is named first —
//!   `an_arc_through_a_point_is_the_same_whichever_end_comes_first`
//! - the description reads an arc back —
//!   `the_description_reads_an_arc_back`
//! - refusals: no radius, no sweep, three aligned points —
//!   `an_arc_with_no_radius_or_no_sweep_is_refused`,
//!   `an_arc_through_three_aligned_points_is_refused`
//! - an end that names a point, or what it is held on with `on`, where the arc
//!   does not end: refused, the sentence saying where the end falls, `x 20, y
//!   20` — `an_end_named_where_the_arc_does_not_end_is_refused`; named where it
//!   does end, it is joined — `an_end_named_where_the_arc_ends_is_joined`

mod a_model_at_work;

use a_model_at_work::{Model, at, entry, is_near, laid_at, line, place_of, same_place};
use glam::DVec2;
use larissa_part::Operation;
use serde_json::{Value, json};

fn arc_of(step: &Operation) -> [DVec2; 3] {
    match step {
        Operation::AddArc {
            center, start, end, ..
        } => [center, start, end].map(laid_at),
        other => panic!("the step is not an arc: {other:?}"),
    }
}

#[test]
fn an_arc_runs_counter_clockwise_from_its_start_to_where_its_end_points() {
    let mut model = Model::with_a_sketch();

    let report = model.done(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": at(20.0, 10.0),
            "start": at(30.0, 10.0),
            "end": at(20.0, 40.0),
        }),
    );

    assert_eq!(report.made, ["point 1", "point 2", "point 3", "arc 1"]);
    let [center, start, end] = arc_of(&model.last_step());
    assert!(
        same_place(center, DVec2::new(20.0, 10.0)),
        "centre: {center}"
    );
    assert!(same_place(start, DVec2::new(30.0, 10.0)), "start: {start}");
    assert!(
        same_place(end, DVec2::new(20.0, 20.0)),
        "the end is not brought back onto the circle: {end}"
    );
}

#[test]
fn an_arc_through_a_point_is_the_same_whichever_end_comes_first() {
    for (from, to) in [((30.0, 10.0), (10.0, 10.0)), ((10.0, 10.0), (30.0, 10.0))] {
        let mut model = Model::with_a_sketch();

        let report = model.done(
            "draw_arc_through",
            json!({
                "sketch": 1,
                "from": at(from.0, from.1),
                "to": at(to.0, to.1),
                "through": at(20.0, 20.0),
            }),
        );

        assert_eq!(report.made, ["point 1", "point 2", "point 3", "arc 1"]);
        let [center, start, end] = arc_of(&model.last_step());
        assert!(
            same_place(center, DVec2::new(20.0, 10.0)),
            "the centre of the arc through three points: {center}"
        );
        assert!(
            same_place(start, DVec2::new(30.0, 10.0)) && same_place(end, DVec2::new(10.0, 10.0)),
            "the arc does not turn counter-clockwise through the place given: {start} {end}"
        );
    }
}

#[test]
fn the_description_reads_an_arc_back() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": at(20.0, 10.0),
            "start": at(30.0, 10.0),
            "end": at(20.0, 40.0),
            "construction": true,
        }),
    );

    let sketch = model.describe(1);

    let arc = entry(&sketch, "arcs", "arc 1");
    assert!(
        is_near(arc["radius"].as_f64().expect("a radius"), 10.0),
        "{arc}"
    );
    assert!(
        is_near(arc["sweep_degrees"].as_f64().expect("a sweep"), 90.0),
        "the sweep is not 90 degrees: {arc}"
    );
    assert_eq!(arc["construction"], true);
    let start = place_of(&sketch, arc["start"].as_str().expect("a start"));
    assert!(same_place(start, DVec2::new(30.0, 10.0)), "{start}");
    let end = place_of(&sketch, arc["end"].as_str().expect("an end"));
    assert!(same_place(end, DVec2::new(20.0, 20.0)), "{end}");
}

#[test]
fn an_arc_with_no_radius_or_no_sweep_is_refused() {
    let mut model = Model::with_a_sketch();

    let no_radius = model.refused(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": at(20.0, 10.0),
            "start": at(20.0, 10.0),
            "end": at(30.0, 10.0),
        }),
    );
    let no_sweep = model.refused(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": at(20.0, 10.0),
            "start": at(30.0, 10.0),
            "end": at(50.0, 10.0),
        }),
    );

    assert!(no_radius.contains("radius"), "{no_radius}");
    assert!(no_sweep.contains("sweep"), "{no_sweep}");
}

#[test]
fn an_arc_through_three_aligned_points_is_refused() {
    let mut model = Model::with_a_sketch();

    let said = model.refused(
        "draw_arc_through",
        json!({
            "sketch": 1,
            "from": at(10.0, 10.0),
            "to": at(30.0, 10.0),
            "through": at(20.0, 10.0),
        }),
    );

    assert!(said.contains("aligned"), "{said}");
}

fn an_arc_ending(end: Value) -> Value {
    json!({
        "sketch": 1, "center": at(20.0, 10.0), "start": at(30.0, 10.0), "end": end,
    })
}

#[test]
fn an_end_named_where_the_arc_does_not_end_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_point", json!({"sketch": 1, "at": at(20.0, 40.0)}));
    model.done("draw_line", line((15.0, 40.0), (25.0, 40.0)));
    for end in [
        json!({"point": "point 1"}),
        json!({"x": 20, "y": 40, "on": ["line 1"]}),
    ] {
        let said = model.refused("draw_arc", an_arc_ending(end.clone()));
        assert!(
            said.contains("x 20") && said.contains("y 20"),
            "{end}: where the end falls is not said: {said}"
        );
    }
}

#[test]
fn an_end_named_where_the_arc_ends_is_joined() {
    let mut model = Model::with_a_sketch();
    model.done("draw_point", json!({"sketch": 1, "at": at(20.0, 20.0)}));

    model.done("draw_arc", an_arc_ending(json!({"point": "point 1"})));

    let sketch = model.describe(1);
    assert_eq!(entry(&sketch, "arcs", "arc 1")["end"], "point 1");
}

#[test]
fn an_arc_through_a_named_point_keeps_it_as_the_place_it_goes_through() {
    let mut model = Model::with_a_sketch();
    model.done("draw_point", json!({"sketch": 1, "at": at(20.0, 20.0)}));

    model.done(
        "draw_arc_through",
        json!({
            "sketch": 1,
            "from": at(30.0, 10.0),
            "to": at(10.0, 10.0),
            "through": {"point": "point 1"},
        }),
    );

    let [center, ..] = arc_of(&model.last_step());
    assert!(same_place(center, DVec2::new(20.0, 10.0)), "{center}");
    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 1"), DVec2::new(20.0, 20.0)),
        "{sketch}"
    );
}

#[test]
fn an_arc_through_with_a_named_end_is_joined_to_it_or_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_point", json!({"sketch": 1, "at": at(30.0, 10.0)}));

    let outcome = model.ask(
        "draw_arc_through",
        json!({
            "sketch": 1,
            "from": {"point": "point 1"},
            "to": at(10.0, 10.0),
            "through": at(20.0, 20.0),
        }),
    );

    if outcome.is_ok() {
        let sketch = model.describe(1);
        let arc = entry(&sketch, "arcs", "arc 1");
        assert!(
            arc["start"] == "point 1" || arc["end"] == "point 1",
            "the named end is silently lost: {arc}"
        );
    }
}
