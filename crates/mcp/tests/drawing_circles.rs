//! A model draws circles as the application's circle tool does, whichever way
//! it is pointed at.
//!
//! Arguments. `draw_circle`: `sketch`, `center` (a place), `radius` (mm).
//! `draw_circle_through`: `sketch`, `points` (two places: the ends of a
//! diameter; or three places the circle passes through). `draw_tangent_circle`:
//! `sketch`, `tangent_to` (two or three line names), `near` (a place, which of
//! the circles touching two lines is meant: required with two lines), `radius`
//! (mm, optional, with two lines). Each takes `construction` (optional).
//!
//! A circle drawn by its centre keeps a point of its rim at its right, as the
//! tool does when the cursor gives no direction.
//!
//! - a circle by its centre and its radius, with a rim point —
//!   `a_circle_by_its_centre_holds_a_rim_point_at_its_right`
//! - through two points, then through three —
//!   `a_circle_through_two_points_has_them_for_a_diameter`,
//!   `a_circle_through_three_points_passes_through_them_all`
//! - tangent to two lines, then to three, each tangency a rule —
//!   `a_circle_tangent_to_two_lines_touches_both`,
//!   `a_circle_tangent_to_three_lines_is_the_one_inside_them`
//! - the description reads a circle back, construction included —
//!   `the_description_reads_a_circle_back`
//! - refusals: no radius, three aligned points, a wrong count of points or
//!   lines, lines with no tangent circle, a name nobody drew —
//!   `a_circle_with_no_radius_is_refused`,
//!   `three_aligned_points_have_no_circle`,
//!   `a_circle_through_one_point_or_four_is_refused`,
//!   `lines_with_no_tangent_circle_are_refused`,
//!   `a_tangent_circle_needs_lines_that_are_drawn`

mod a_model_at_work;

use a_model_at_work::{Model, at, entry, is_near, laid_at, line, place_of, same_place};
use glam::DVec2;
use larissa_part::{Operation, PointRef};
use larissa_sketch::{CircleId, Constraint, LaidFrom, SegmentId};
use serde_json::json;

fn circle_of(step: &Operation) -> (&PointRef, f64, &[PointRef], bool) {
    match step {
        Operation::AddCircle {
            center,
            radius,
            rim,
            construction,
            ..
        } => (center, *radius, rim, *construction),
        other => panic!("the step does not begin with a circle: {other:?}"),
    }
}

fn tangent(segment: usize) -> Operation {
    Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Tangent {
            circle: CircleId(0),
            segment: SegmentId(segment),
            at: None,
            from: LaidFrom::Nowhere,
        },
    }
}

fn right_angle_corner() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (70.0, 10.0)));
    model.done("draw_line", line((10.0, 10.0), (10.0, 70.0)));
    model
}

#[test]
fn a_circle_by_its_centre_holds_a_rim_point_at_its_right() {
    let mut model = Model::with_a_sketch();

    let report = model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 10.0), "radius": 15}),
    );

    assert_eq!(report.made, ["point 1", "point 2", "circle 1"]);
    assert_eq!(
        model.last_step(),
        Operation::AddCircle {
            sketch: 0,
            center: PointRef::New(DVec2::new(20.0, 10.0)),
            radius: 15.0,
            rim: vec![PointRef::New(DVec2::new(35.0, 10.0))],
            construction: false,
        },
        "the file does not hold what the circle tool leaves"
    );
}

#[test]
fn a_circle_through_two_points_has_them_for_a_diameter() {
    let mut model = Model::with_a_sketch();

    model.done(
        "draw_circle_through",
        json!({"sketch": 1, "points": [at(10.0, 10.0), at(30.0, 10.0)]}),
    );

    assert_eq!(
        model.last_step(),
        Operation::AddCircle {
            sketch: 0,
            center: PointRef::New(DVec2::new(20.0, 10.0)),
            radius: 10.0,
            rim: vec![
                PointRef::New(DVec2::new(10.0, 10.0)),
                PointRef::New(DVec2::new(30.0, 10.0))
            ],
            construction: false,
        }
    );
}

#[test]
fn a_circle_through_three_points_passes_through_them_all() {
    let mut model = Model::with_a_sketch();
    let through = [at(30.0, 20.0), at(20.0, 30.0), at(10.0, 20.0)];

    model.done(
        "draw_circle_through",
        json!({"sketch": 1, "points": through}),
    );

    let step = model.last_step();
    let (center, radius, rim, _) = circle_of(&step);
    assert!(
        same_place(laid_at(center), DVec2::new(20.0, 20.0)) && is_near(radius, 10.0),
        "the circle is not the one through the three points: {step:?}"
    );
    let rim: Vec<DVec2> = rim.iter().map(laid_at).collect();
    assert_eq!(
        rim,
        [
            DVec2::new(30.0, 20.0),
            DVec2::new(20.0, 30.0),
            DVec2::new(10.0, 20.0)
        ],
        "the three points are not kept on the rim"
    );
}

#[test]
fn a_circle_tangent_to_two_lines_touches_both() {
    let mut model = right_angle_corner();

    let report = model.done(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 2"], "near": at(40.0, 40.0)}),
    );

    assert!(report.made.contains(&"circle 1".to_string()));
    let parts = model.last_step_parts();
    let (center, radius, rim, _) = circle_of(&parts[0]);
    assert!(
        same_place(laid_at(center), DVec2::new(40.0, 40.0)) && is_near(radius, 30.0),
        "the circle is not the one nearest the place given: {parts:?}"
    );
    assert!(rim.is_empty(), "a tangent circle keeps no rim point");
    assert_eq!(
        parts[1..],
        [tangent(0), tangent(1)],
        "the tangencies are not laid, in the order the lines were named"
    );

    let sketch = model.describe(1);
    let rules = sketch["rules"].as_array().expect("a list of rules");
    let tangencies = rules
        .iter()
        .filter(|rule| rule["rule"] == "tangent")
        .count();
    assert_eq!(
        tangencies, 2,
        "the description does not read the tangencies: {rules:?}"
    );
}

#[test]
fn a_tangent_circle_of_a_given_radius_slides_along_the_bisector() {
    let mut model = right_angle_corner();

    model.done(
        "draw_tangent_circle",
        json!({
            "sketch": 1,
            "tangent_to": ["line 1", "line 2"],
            "near": at(40.0, 40.0),
            "radius": 15,
        }),
    );

    let parts = model.last_step_parts();
    let (center, radius, _, _) = circle_of(&parts[0]);
    assert!(
        same_place(laid_at(center), DVec2::new(25.0, 25.0)) && is_near(radius, 15.0),
        "the circle is not 15 mm in the corner: {parts:?}"
    );
}

#[test]
fn a_circle_tangent_to_three_lines_is_the_one_inside_them() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (40.0, 10.0)));
    model.done("draw_line", line((40.0, 10.0), (10.0, 50.0)));
    model.done("draw_line", line((10.0, 50.0), (10.0, 10.0)));

    model.done(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 2", "line 3"]}),
    );

    let parts = model.last_step_parts();
    let (center, radius, rim, _) = circle_of(&parts[0]);
    assert!(
        same_place(laid_at(center), DVec2::new(20.0, 20.0)) && is_near(radius, 10.0),
        "the circle is not the one inscribed: {parts:?}"
    );
    assert!(rim.is_empty());
    assert_eq!(parts[1..], [tangent(0), tangent(1), tangent(2)]);
}

#[test]
fn the_description_reads_a_circle_back() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(20.0, 10.0), "radius": 15, "construction": true}),
    );
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(60.0, 10.0), "radius": 5}),
    );

    let sketch = model.describe(1);

    let first = entry(&sketch, "circles", "circle 1");
    assert!(
        is_near(first["radius"].as_f64().expect("a radius"), 15.0),
        "the radius is not in millimetres: {first}"
    );
    assert_eq!(first["construction"], true);
    assert!(same_place(
        place_of(&sketch, first["center"].as_str().expect("a centre")),
        DVec2::new(20.0, 10.0)
    ));
    assert_eq!(entry(&sketch, "circles", "circle 2")["construction"], false);
    let areas = sketch["areas"].as_array().expect("a list of areas");
    assert_eq!(
        areas.len(),
        1,
        "only the real circle bounds an area: {areas:?}"
    );
    let area = areas[0]["area"].as_f64().expect("an area");
    assert!(
        (area - 78.54).abs() < 0.5,
        "the area is not that of a circle of 5 mm: {area}"
    );
    let inside = DVec2::new(
        areas[0]["inside"]["x"].as_f64().expect("an x"),
        areas[0]["inside"]["y"].as_f64().expect("a y"),
    );
    assert!(
        inside.distance(DVec2::new(60.0, 10.0)) < 5.0,
        "the place given for the area is not inside it: {inside}"
    );
}

#[test]
fn a_circle_with_no_radius_is_refused() {
    let mut model = Model::with_a_sketch();

    for radius in [json!(0), json!(-4)] {
        let said = model.refused(
            "draw_circle",
            json!({"sketch": 1, "center": at(20.0, 10.0), "radius": radius}),
        );
        assert!(
            said.contains("radius"),
            "the refusal of a radius of {radius} does not name the radius: {said}"
        );
    }
}

#[test]
fn three_aligned_points_have_no_circle() {
    let mut model = Model::with_a_sketch();

    let said = model.refused(
        "draw_circle_through",
        json!({"sketch": 1, "points": [at(10.0, 10.0), at(20.0, 10.0), at(30.0, 10.0)]}),
    );

    assert!(
        said.contains("aligned"),
        "the refusal does not say the points are aligned: {said}"
    );
}

#[test]
fn a_circle_through_one_point_or_four_is_refused() {
    let mut model = Model::with_a_sketch();
    let one = [at(10.0, 10.0)];
    let four = [at(10.0, 10.0), at(20.0, 10.0), at(30.0, 20.0), at(0.0, 5.0)];

    for points in [json!(one), json!(four)] {
        let said = model.refused(
            "draw_circle_through",
            json!({"sketch": 1, "points": points}),
        );
        assert!(
            said.contains("two or three"),
            "the refusal does not say how many points it takes: {said}"
        );
    }
}

#[test]
fn lines_with_no_tangent_circle_are_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (70.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (70.0, 30.0)));
    model.done("draw_line", line((10.0, 50.0), (70.0, 50.0)));

    let said = model.refused(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 2", "line 3"]}),
    );

    assert!(
        said.contains("no tangent circle"),
        "the refusal does not say no circle touches these lines: {said}"
    );
}

#[test]
fn a_tangent_circle_needs_lines_that_are_drawn() {
    let mut model = right_angle_corner();

    let unknown = model.refused(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 9"], "near": at(40.0, 40.0)}),
    );
    let alone = model.refused(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1"], "near": at(40.0, 40.0)}),
    );
    let no_place = model.refused(
        "draw_tangent_circle",
        json!({"sketch": 1, "tangent_to": ["line 1", "line 2"]}),
    );

    assert!(
        unknown.contains("line 9"),
        "the refusal does not name the line that is not there: {unknown}"
    );
    assert!(
        alone.contains("two or three"),
        "the refusal does not say how many lines it takes: {alone}"
    );
    assert!(
        no_place.contains("near"),
        "the refusal does not ask where the circle is meant to be: {no_place}"
    );
}
