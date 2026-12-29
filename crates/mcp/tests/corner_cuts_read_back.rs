//! What the commands of corner cuts and cutting say and take, and no test of
//! theirs held yet: the formulas a cut was given, the ends of an ellipse cut
//! open, a point offered by a cut as a place, a corner met twice, a split of
//! round curves, and the two notes `also_lost` and `cut_does_not_fit`.
//!
//! - `describe_sketch` lists, for a cut given a formula text, `formulas`, the
//!   value by the name `change_corner_cut` takes it under, as typed —
//!   `a_cut_given_a_formula_lists_it_as_typed`
//! - an ellipse cut open lists `start` and `end`, the two points its drawn
//!   stretch runs between —
//!   `an_ellipse_cut_open_lists_its_ends`
//! - `{"point": "cut 1 centre"}` is a place: the point laid there is the one the
//!   cut offers, and is held to it —
//!   `a_point_a_cut_offers_is_a_place`
//! - a corner two sides meet at twice is refused without `at`, and cut with it
//!   at either end —
//!   `a_corner_met_twice_needs_at_and_takes_either_end`
//! - `split` refuses a place where a circle or an ellipse passes, saying it
//!   cannot be split —
//!   `a_circle_or_an_ellipse_cannot_be_split`
//! - a trim that leaves a dimension with nothing to measure says `also_lost`,
//!   with the dimensions it counts —
//!   `a_trim_says_what_it_took_with_it`
//! - a command that leaves a cut no room says `cut_does_not_fit` with the
//!   sketch and the cut —
//!   `a_command_that_leaves_a_cut_no_room_says_so`

mod a_model_at_work;

use a_model_at_work::a_drawing::rules_of;
use a_model_at_work::corners::{cuts_in_the_file, two_lines_at_a_corner};
use a_model_at_work::{Model, at, entry, line, notes_of, place_of, same_place};
use glam::DVec2;
use larissa_sketch::PointId;
use serde_json::json;

#[test]
fn a_cut_given_a_formula_lists_it_as_typed() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": "10 / 2"}),
    );
    let sketch = model.describe(1);
    assert_eq!(
        sketch["cuts"][0]["formulas"],
        json!({"radius": "10 / 2"}),
        "{sketch}"
    );

    let mut plain = two_lines_at_a_corner();
    plain.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
    );
    let sketch = plain.describe(1);
    assert!(
        sketch["cuts"][0].get("formulas").is_none(),
        "a plain number is no formula: {sketch}"
    );
}
#[test]
fn an_ellipse_cut_open_lists_its_ends() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1, "center": at(60.0, 100.0),
            "first_end": at(80.0, 100.0), "reach": at(60.0, 110.0),
        }),
    );
    let whole = model.describe(1);
    assert!(
        entry(&whole, "ellipses", "ellipse 1")
            .get("start")
            .is_none()
    );

    model.done(
        "trim",
        json!({"sketch": 1, "of": "ellipse 1", "at": at(74.142_135_6, 107.071_067_8)}),
    );

    let sketch = model.describe(1);
    let ellipse = entry(&sketch, "ellipses", "ellipse 1");
    let start = place_of(&sketch, ellipse["start"].as_str().expect("a start"));
    let end = place_of(&sketch, ellipse["end"].as_str().expect("an end"));
    let ends = [DVec2::new(80.0, 100.0), DVec2::new(60.0, 110.0)];
    assert!(
        (same_place(start, ends[0]) && same_place(end, ends[1]))
            || (same_place(start, ends[1]) && same_place(end, ends[0])),
        "the drawn stretch runs between {start} and {end}: {sketch}"
    );
}

#[test]
fn a_point_a_cut_offers_is_a_place() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 5.0}),
    );
    let sketch = model.describe(1);
    let centre = entry(&sketch, "cuts", "cut 1")["points"]
        .as_array()
        .expect("points")
        .iter()
        .find(|point| point["name"] == "cut 1 centre")
        .map(|point| {
            DVec2::new(
                point["x"].as_f64().unwrap_or(0.0),
                point["y"].as_f64().unwrap_or(0.0),
            )
        })
        .expect("a fillet offers its centre");

    let report = model.done(
        "draw_point",
        json!({"sketch": 1, "at": {"point": "cut 1 centre"}}),
    );

    assert_eq!(report.made.len(), 1, "{report:?}");
    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, &report.made[0]), centre),
        "the point is not at the centre of the cut: {sketch}"
    );
    assert!(
        rules_of(&sketch).iter().any(|rule| rule["rule"] == "at_cut"
            && rule["of"] == json!([report.made[0], "cut 1 centre"])),
        "the point is not held to the cut: {sketch}"
    );
}

#[test]
fn a_corner_met_twice_needs_at_and_takes_either_end() {
    let drawn = || {
        let mut model = Model::with_a_sketch();
        model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
        model.done(
            "draw_arc",
            json!({
                "sketch": 1, "center": at(30.0, 10.0),
                "start": {"point": "point 2"}, "end": {"point": "point 1"},
            }),
        );
        model
    };
    let mut model = drawn();
    let said = model.refused(
        "fillet_corners",
        json!({"sketch": 1, "corners": [{"between": ["line 1", "arc 1"]}], "radius": 3.0}),
    );
    assert!(said.contains("at"), "{said}");

    for (end, corner) in [("point 2", PointId(2)), ("point 1", PointId(1))] {
        let mut model = drawn();
        let report = model.done(
            "fillet_corners",
            json!({
                "sketch": 1, "radius": 3.0,
                "corners": [{"between": ["line 1", "arc 1"], "at": end}],
            }),
        );
        assert_eq!(report.made, ["cut 1"], "{end}");
        assert_eq!(cuts_in_the_file(&model)[0].corner, corner, "{end}");
    }
}

#[test]
fn a_circle_or_an_ellipse_cannot_be_split() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (80.0, 0.0)));
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(40.0, 0.0), "radius": 10.0}),
    );
    let said = model.refused("split", json!({"sketch": 1, "at": at(30.0, 0.0)}));
    assert!(said.contains("cannot be split"), "{said}");

    let mut model = Model::with_a_sketch();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1, "center": at(60.0, 100.0),
            "first_end": at(80.0, 100.0), "reach": at(60.0, 110.0),
        }),
    );
    model.done("draw_line", line((70.0, 80.0), (70.0, 120.0)));
    let said = model.refused("split", json!({"sketch": 1, "at": at(70.0, 108.660_254)}));
    assert!(said.contains("cannot be split"), "{said}");
}

#[test]
fn a_trim_says_what_it_took_with_it() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), (90.0, 0.0)));
    model.done("draw_point", json!({"sketch": 1, "at": at(30.0, 0.0)}));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 90.0}),
    );

    let report = model.done(
        "trim",
        json!({"sketch": 1, "of": "line 1", "at": at(60.0, 0.0)}),
    );

    let lost: Vec<_> = notes_of(&report)
        .into_iter()
        .filter(|note| note["note"] == "also_lost")
        .collect();
    assert_eq!(lost.len(), 1, "{:?}", report.notes);
    assert_eq!(lost[0]["dimensions"], 1, "{lost:?}");
}

#[test]
fn a_command_that_leaves_a_cut_no_room_says_so() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "fillet_corners",
        json!({"sketch": 1, "corners": ["point 2"], "radius": 20.0}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 2"], "value": 10.0}),
    );

    assert!(
        notes_of(&report)
            .contains(&json!({"note": "cut_does_not_fit", "sketch": 1, "cut": "cut 1"})),
        "{:?}",
        report.notes
    );
}
