//! A model draws ellipses as the application's ellipse tool does.
//!
//! Arguments. `draw_ellipse` (centre and two axes): `sketch`, `center`,
//! `first_end` (the end of the first axis), `reach` (a place; only how far it
//! stands square to the first axis counts, which is the second half-axis).
//! `draw_half_ellipse` (the application's "two ends and a rise"): `sketch`,
//! `first_from`, `first_to` (the two ends of the first axis), `rise` (a place
//! on the side of the first axis the half is drawn on, whose distance from the
//! axis is the rise). Each takes `construction` (optional).
//!
//! - an ellipse by its centre and its axes, with both axes laid —
//!   `an_ellipse_is_laid_with_its_two_axes`
//! - a half ellipse by its ends, drawn on the side of the rise —
//!   `a_half_ellipse_is_drawn_on_the_side_of_the_rise`
//! - the description reads an ellipse back —
//!   `the_description_reads_an_ellipse_back`
//! - refusals: an axis with no length —
//!   `an_ellipse_with_an_axis_of_no_length_is_refused`,
//!   `a_half_ellipse_with_no_first_axis_or_no_rise_is_refused`

mod a_model_at_work;

use a_model_at_work::{Model, at, ends_of, entry, same_place};
use glam::DVec2;
use larissa_part::{Operation, PointRef};
use serde_json::json;

fn new(x: f64, y: f64) -> PointRef {
    PointRef::New(DVec2::new(x, y))
}

fn whole() -> serde_json::Value {
    json!({
        "sketch": 1,
        "center": at(40.0, 40.0),
        "first_end": at(60.0, 40.0),
        "reach": at(40.0, 55.0),
    })
}

#[test]
fn an_ellipse_is_laid_with_its_two_axes() {
    let mut model = Model::with_a_sketch();

    let report = model.done("draw_ellipse", whole());

    assert!(
        report.made.contains(&"ellipse 1".to_string()),
        "the ellipse is not named: {:?}",
        report.made
    );
    assert_eq!(
        model.last_step(),
        Operation::AddEllipse {
            sketch: 0,
            center: new(40.0, 40.0),
            first: [new(20.0, 40.0), new(60.0, 40.0)],
            second: [new(40.0, 25.0), new(40.0, 55.0)],
            construction: false,
            drawn: None,
        },
        "the file does not hold what the ellipse tool leaves"
    );
}

#[test]
fn a_half_ellipse_is_drawn_on_the_side_of_the_rise() {
    let mut model = Model::with_a_sketch();

    model.done(
        "draw_half_ellipse",
        json!({
            "sketch": 1,
            "first_from": at(20.0, 40.0),
            "first_to": at(60.0, 40.0),
            "rise": at(40.0, 55.0),
        }),
    );

    assert_eq!(
        model.last_step(),
        Operation::AddEllipse {
            sketch: 0,
            center: new(40.0, 40.0),
            first: [new(20.0, 40.0), new(60.0, 40.0)],
            second: [new(40.0, 40.0), new(40.0, 55.0)],
            construction: false,
            drawn: Some([new(60.0, 40.0), new(20.0, 40.0)]),
        },
        "the half drawn is not the one on the side of the rise"
    );
}

#[test]
fn the_description_reads_an_ellipse_back() {
    let mut model = Model::with_a_sketch();
    model.done("draw_ellipse", whole());

    let sketch = model.describe(1);

    let ellipse = entry(&sketch, "ellipses", "ellipse 1");
    assert_eq!(ellipse["construction"], false);
    let first = ends_of(
        &sketch,
        ellipse["first_axis"].as_str().expect("a first axis"),
    );
    let second = ends_of(
        &sketch,
        ellipse["second_axis"].as_str().expect("a second axis"),
    );
    let mut across = [first, second].map(|[from, to]| from.distance(to));
    across.sort_by(f64::total_cmp);
    assert!(
        (across[0] - 30.0).abs() < 1e-6 && (across[1] - 40.0).abs() < 1e-6,
        "the axes are not 40 and 30 mm long: {across:?}"
    );
    assert!(
        [first, second]
            .iter()
            .all(|[from, to]| same_place((*from + *to) / 2.0, DVec2::new(40.0, 40.0))),
        "the axes do not cross at the centre"
    );
}

#[test]
fn an_ellipse_with_an_axis_of_no_length_is_refused() {
    let mut model = Model::with_a_sketch();
    let mut no_first = whole();
    no_first["first_end"] = at(40.0, 40.0);
    let mut no_second = whole();
    no_second["reach"] = at(70.0, 40.0);

    for asked in [no_first, no_second] {
        let said = model.refused("draw_ellipse", asked.clone());
        assert!(
            said.contains("axis"),
            "the refusal of {asked} does not name the axis: {said}"
        );
    }
}

#[test]
fn a_half_ellipse_with_no_first_axis_or_no_rise_is_refused() {
    let mut model = Model::with_a_sketch();
    for (first_to, rise) in [
        (at(20.0, 40.0), at(40.0, 55.0)),
        (at(60.0, 40.0), at(35.0, 40.0)),
    ] {
        let asked = json!({
            "sketch": 1, "first_from": at(20.0, 40.0), "first_to": first_to, "rise": rise,
        });
        let said = model.refused("draw_half_ellipse", asked.clone());
        assert!(
            said.contains("axis"),
            "the refusal of {asked} does not name the axis: {said}"
        );
    }
}
