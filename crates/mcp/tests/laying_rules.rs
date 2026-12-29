//! A model lays a rule with `add_rule` and joins two points with
//! `merge_points`, as the application's « Contraintes » does.
//!
//! Arguments of `add_rule`: `sketch`; `rule`, one of `perpendicular`,
//! `parallel`, `equal`, `coincident`, `collinear`, `tangent`, `midpoint`,
//! `fixed`, `concentric` — the nine the application offers; `of`, the names of
//! what the rule speaks of, in the order that says which of two stays where it
//! is while the rule lands (the first named stays, the other comes to it). A
//! line and an axis (`"x axis"`, `"y axis"`) make the rule against the axis.
//! Of `merge_points`: `sketch`, `kept`, `dropped` (point names): the dropped
//! point becomes the kept one.
//!
//! The report of `add_rule` names the rule it made (`"rule 3"`), and a point it
//! made besides, as a tangency does for the place two curves touch.
//! `describe_sketch` lists each rule as `{name, rule, of}`. `merge_points`
//! answers `{kept, dropped}`.
//!
//! - a rule is laid, named, listed, and holds —
//!   `a_rule_is_laid_named_listed_and_holds`
//! - the first name stays where it is, as the first click does —
//!   `the_first_name_stays_where_it_is_and_the_other_comes_to_it`
//! - a rule already held is refused, whichever way round —
//!   `a_rule_already_held_is_refused_either_way_round`
//! - a rule that cannot hold along with the others is refused —
//!   `a_rule_that_cannot_hold_is_refused`
//! - what a rule does not speak of is refused by name —
//!   `a_rule_is_refused_what_it_does_not_speak_of`
//! - two points are made one, by `merge_points`, by `add_rule coincident`
//!   and two circles by `concentric`, the origin never giving way —
//!   `two_points_become_one_with_merge_points`,
//!   `what_cannot_be_merged_is_refused_by_name`,
//!   `coincident_on_two_points_is_a_merge_and_the_origin_never_gives_way`,
//!   `concentric_circles_share_one_centre`
//! - a rule is one step —
//!   `a_rule_is_one_step_undone_whole`
//!
//! Every rule the application can lay is reachable, and held against the
//! application's own reading of the same clicks, in
//! `every_dimension_and_rule_is_reachable.rs`.

mod a_model_at_work;

use a_model_at_work::a_drawing::{described, direction_of, rules_of};
use a_model_at_work::{Model, at, ends_of, entry, is_near, line, place_of, same_place, texts};
use glam::DVec2;
use larissa_part::Operation;
use serde_json::json;

fn two_lines() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (50.0, 50.0)));
    model
}

#[test]
fn a_rule_is_laid_named_listed_and_holds() {
    let mut model = two_lines();

    let report = model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );

    assert_eq!(report.made, ["rule 1"]);
    let sketch = described(&mut model);
    let listed = entry(&sketch, "rules", "rule 1");
    assert_eq!(listed["rule"], "perpendicular");
    let mut of = texts(&listed["of"]);
    of.sort_unstable();
    assert_eq!(of, ["line 1", "line 2"]);
    let (one, other) = (
        direction_of(&sketch, "line 1"),
        direction_of(&sketch, "line 2"),
    );
    assert!(
        one.normalize().dot(other.normalize()).abs() < 1e-6,
        "the two lines are not square: {one} and {other}"
    );
}

#[test]
fn the_first_name_stays_where_it_is_and_the_other_comes_to_it() {
    let drawn = || {
        let mut model = Model::with_a_sketch();
        model.done("draw_line", line((0.0, 10.0), (40.0, 10.0)));
        model.done(
            "draw_circle",
            json!({"sketch": 1, "center": at(20.0, 25.0), "radius": 5.0}),
        );
        model
    };

    let mut line_first = drawn();
    line_first.done(
        "add_rule",
        json!({"sketch": 1, "rule": "tangent", "of": ["line 1", "circle 1"]}),
    );
    let sketch = described(&mut line_first);
    let ends = ends_of(&sketch, "line 1");
    assert!(
        same_place(ends[0], DVec2::new(0.0, 10.0)) && same_place(ends[1], DVec2::new(40.0, 10.0)),
        "the line named first moved: {ends:?}"
    );
    let circle = entry(&sketch, "circles", "circle 1");
    let centre = place_of(&sketch, circle["center"].as_str().expect("a centre"));
    assert!(
        same_place(centre, DVec2::new(20.0, 15.0)),
        "the circle did not come down to the line: {centre}"
    );

    let mut circle_first = drawn();
    circle_first.done(
        "add_rule",
        json!({"sketch": 1, "rule": "tangent", "of": ["circle 1", "line 1"]}),
    );
    let sketch = described(&mut circle_first);
    let ends = ends_of(&sketch, "line 1");
    assert!(
        is_near(ends[0].y, 20.0) && is_near(ends[1].y, 20.0),
        "the line did not come to the circle named first: {ends:?}"
    );
    let circle = entry(&sketch, "circles", "circle 1");
    let centre = place_of(&sketch, circle["center"].as_str().expect("a centre"));
    assert!(
        same_place(centre, DVec2::new(20.0, 25.0)),
        "the circle named first moved: {centre}"
    );
}

#[test]
fn a_rule_already_held_is_refused_either_way_round() {
    let mut model = two_lines();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "parallel", "of": ["line 1", "line 2"]}),
    );

    for of in [["line 1", "line 2"], ["line 2", "line 1"]] {
        let said = model.refused(
            "add_rule",
            json!({"sketch": 1, "rule": "parallel", "of": of}),
        );
        assert!(
            said.contains("already"),
            "a rule laid twice is not said to be there already: {said}"
        );
    }
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "fixed", "of": ["line 1"]}),
    );
    let said = model.refused(
        "add_rule",
        json!({"sketch": 1, "rule": "fixed", "of": ["line 1"]}),
    );
    assert!(said.contains("already"), "{said}");
    assert_eq!(rules_of(&described(&mut model)).len(), 2);
}

#[test]
fn a_rule_that_cannot_hold_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (40.0, 30.0)));
    for (side, value) in [("line 1", 40.0), ("line 2", 30.0)] {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": [side], "value": value}),
        );
    }

    let said = model.refused(
        "add_rule",
        json!({"sketch": 1, "rule": "equal", "of": ["line 1", "line 2"]}),
    );

    assert!(
        said.contains("cannot hold"),
        "the refusal does not say the rule cannot hold: {said}"
    );
}

#[test]
fn a_rule_is_refused_what_it_does_not_speak_of() {
    let mut model = two_lines();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(100.0, 50.0), "radius": 8.0}),
    );

    let cases = [
        (
            "perpendicular",
            json!(["line 1", "circle 1"]),
            vec!["perpendicular", "circle 1"],
        ),
        ("perpendicular", json!(["line 1"]), vec!["perpendicular"]),
        ("fixed", json!(["line 1", "line 2"]), vec!["fixed"]),
        ("tangent", json!(["line 1", "line 2"]), vec!["tangent"]),
        ("midpoint", json!(["line 1", "line 2"]), vec!["midpoint"]),
        ("equal", json!(["line 1", "circle 1"]), vec!["equal"]),
        ("collinear", json!(["x axis", "y axis"]), vec!["collinear"]),
        (
            "concentric",
            json!(["line 1", "line 2"]),
            vec!["concentric"],
        ),
        ("parallel", json!(["line 1", "line 9"]), vec!["line 9"]),
        ("parallel", json!(["line 1", "banana"]), vec!["banana"]),
        (
            "perpendicualr",
            json!(["line 1", "line 2"]),
            vec!["perpendicualr"],
        ),
    ];
    for (rule, of, words) in cases {
        let asked = json!({"sketch": 1, "rule": rule, "of": of});
        let said = model.refused("add_rule", asked.clone());
        for word in words {
            assert!(
                said.contains(word),
                "the refusal of {asked} does not say {word}: {said}"
            );
        }
    }
}

#[test]
fn two_points_become_one_with_merge_points() {
    let mut model = two_lines();

    let report = model.done(
        "merge_points",
        json!({"sketch": 1, "kept": "point 2", "dropped": "point 3"}),
    );

    assert!(report.made.is_empty(), "{:?}", report.made);
    assert_eq!(
        report.answer,
        Some(json!({"kept": "point 2", "dropped": "point 3"}))
    );
    assert!(matches!(
        model.last_step(),
        Operation::MergePoints { sketch: 0, .. }
    ));
    let sketch = described(&mut model);
    let names: Vec<&str> = sketch["points"]
        .as_array()
        .expect("points")
        .iter()
        .map(|point| point["name"].as_str().expect("a name"))
        .collect();
    assert!(
        !names.contains(&"point 3"),
        "the dropped point is still there: {names:?}"
    );
    assert!(same_place(
        place_of(&sketch, "point 2"),
        DVec2::new(50.0, 10.0)
    ));
    let joined = entry(&sketch, "lines", "line 2");
    assert_eq!(
        joined["from"], "point 2",
        "the second line does not start at the kept point"
    );
}

#[test]
fn what_cannot_be_merged_is_refused_by_name() {
    let mut model = two_lines();

    let cases = [
        (json!({"kept": "point 2", "dropped": "point 2"}), "point 2"),
        (json!({"kept": "point 2", "dropped": "origin"}), "origin"),
        (json!({"kept": "point 2", "dropped": "point 9"}), "point 9"),
        (json!({"kept": "line 1", "dropped": "point 3"}), "line 1"),
    ];
    for (mut asked, word) in cases {
        asked["sketch"] = json!(1);
        let said = model.refused("merge_points", asked.clone());
        assert!(
            said.contains(word),
            "the refusal of {asked} does not say {word}: {said}"
        );
    }
}

#[test]
fn coincident_on_two_points_is_a_merge_and_the_origin_never_gives_way() {
    let mut model = two_lines();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "coincident", "of": ["point 3", "point 2"]}),
    );
    let sketch = described(&mut model);
    assert!(
        same_place(place_of(&sketch, "point 3"), DVec2::new(10.0, 30.0)),
        "the first point named did not stay: {sketch}"
    );
    assert!(
        sketch["points"]
            .as_array()
            .expect("points")
            .iter()
            .all(|point| point["name"] != "point 2")
    );

    let mut with_the_origin = two_lines();
    with_the_origin.done(
        "add_rule",
        json!({"sketch": 1, "rule": "coincident", "of": ["point 1", "origin"]}),
    );
    let sketch = described(&mut with_the_origin);
    assert!(
        same_place(place_of(&sketch, "origin"), DVec2::ZERO),
        "the origin moved: {sketch}"
    );
    assert_eq!(entry(&sketch, "lines", "line 1")["from"], "origin");
}

#[test]
fn concentric_circles_share_one_centre() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 20.0), "radius": 6.0}),
    );
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(60.0, 40.0), "radius": 9.0}),
    );

    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "concentric", "of": ["circle 1", "circle 2"]}),
    );

    let sketch = described(&mut model);
    let (first, second) = (
        entry(&sketch, "circles", "circle 1"),
        entry(&sketch, "circles", "circle 2"),
    );
    assert_eq!(
        first["center"], second["center"],
        "the centres are two points"
    );
    assert!(same_place(
        place_of(&sketch, first["center"].as_str().expect("a centre")),
        DVec2::new(20.0, 20.0)
    ));
    assert!(is_near(second["radius"].as_f64().unwrap_or(0.0), 9.0));
}

#[test]
fn a_rule_is_one_step_undone_whole() {
    let mut model = two_lines();
    let before = model.standing().expect("a part is open").in_effect;

    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );

    assert_eq!(model.standing().expect("a part").in_effect, before + 1);
    model.done("undo", json!({}));
    let sketch = described(&mut model);
    assert!(rules_of(&sketch).is_empty());
    assert!(same_place(
        ends_of(&sketch, "line 2")[1],
        DVec2::new(50.0, 50.0)
    ));
}
