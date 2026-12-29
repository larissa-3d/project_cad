//! Which of the angles two lines make a value is put on, when the model says
//! where it is written. Issue #1367, found by a trial: "line 1" drawn from the
//! origin at 22.5 degrees, given the value 22.5 at (15, 3), went to 157.5.
//!
//! By hand the quarters of a line and an axis are cut about the middle of the
//! line, not where it meets the axis: (15, 3) is under that middle, in a
//! quarter of 157.5 degrees. The hand reads 157.5 there before it types; the
//! model reads nothing, so a value the drawing already has names the angle it
//! has, whatever quarter the place is in.
//!
//! - a value equal to what is drawn moves nothing, with or without `at` —
//!   `a_value_the_drawing_already_has_moves_nothing_wherever_it_is_written`,
//!   `a_value_drawn_to_two_decimals_does_not_turn_the_line_over`,
//!   `the_same_holds_where_two_lines_cross`
//! - another value, with `at` in each of the four quarters, is of the angle of
//!   that quarter, as a click there does by hand —
//!   `another_value_is_of_the_quarter_it_is_written_in_as_by_hand`
//! - the description says where the quarters are — in
//!   `what_a_tool_says_of_itself.rs`

mod a_model_at_work;

use a_model_at_work::{Model, at, ends_of, entry, line, same_place};
use glam::DVec2;
use larissa_part::{Operation, PartDocument};
use larissa_sketch::{SegmentId, SketchAxis};
use serde_json::{Value, json};

/// The far end of the line of the trial, 22.5 degrees up from the origin; its
/// middle is at (14.3, 5.9).
const FAR: (f64, f64) = (28.640_264_5, 11.863_185_4);

/// Under the middle of the line and between the line and the axis.
const OF_THE_TRIAL: (f64, f64) = (15.0, 3.0);

/// A place in each quarter about the middle of the line, and whether the angle
/// there is the wide one.
const QUARTERS: [((f64, f64), bool); 4] = [
    ((25.0, 6.5), false),
    ((5.0, 20.0), true),
    ((5.0, 5.0), false),
    (OF_THE_TRIAL, true),
];

fn a_leaning_line(far: (f64, f64)) -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 0.0), far));
    model
}

fn an_angle(of: [&str; 2], value: f64, place: Option<(f64, f64)>) -> Value {
    let mut asked = json!({"sketch": 1, "of": of, "kind": "angle", "value": value});
    if let Some((x, y)) = place {
        asked["at"] = at(x, y);
    }
    asked
}

const TO_THE_AXIS: [&str; 2] = ["line 1", "x axis"];

/// The one dimension there is measures that many degrees on the drawing, and
/// is written at that place when one was asked.
fn is_measured(model: &mut Model, degrees: f64, place: Option<(f64, f64)>) {
    let file = model.in_the_file();
    let [laid] = file.sketches()[0].dimensions() else {
        panic!("there is not one dimension");
    };
    let opening = file.sketches()[0].opening(laid.target).expect("an angle");
    assert!(
        (opening - degrees).abs() < 1e-3 && (laid.value - degrees).abs() < 1e-9,
        "the angle measured is {opening}, worth {}, not {degrees}",
        laid.value
    );
    if let Some((x, y)) = place {
        let sketch = model.describe(1);
        let written = &entry(&sketch, "dimensions", "dimension 1")["at"];
        let written = DVec2::new(
            written["x"].as_f64().expect("an x"),
            written["y"].as_f64().expect("a y"),
        );
        assert!(
            written.distance(DVec2::new(x, y)) < 1e-2,
            "the value is written at {written}, not at ({x}, {y})"
        );
    }
}

#[test]
fn a_value_the_drawing_already_has_moves_nothing_wherever_it_is_written() {
    let in_a_quarter = |value| QUARTERS.map(|(place, _)| (value, Some(place)));
    let asked = in_a_quarter(22.5)
        .into_iter()
        .chain(in_a_quarter(157.5))
        .chain([(22.5, None)]);
    for (value, place) in asked {
        let mut model = a_leaning_line(FAR);

        model.done("set_dimension", an_angle(TO_THE_AXIS, value, place));

        let [from, to] = ends_of(&model.describe(1), "line 1");
        assert!(
            from.length() < 1e-6 && to.distance(DVec2::from(FAR)) < 1e-4,
            "{value} written at {place:?} moved the line to {from}, {to}"
        );
        is_measured(&mut model, value, place);
    }
}

#[test]
fn a_value_drawn_to_two_decimals_does_not_turn_the_line_over() {
    let mut model = a_leaning_line((28.64, 11.86));

    model.done(
        "set_dimension",
        an_angle(TO_THE_AXIS, 22.5, Some(OF_THE_TRIAL)),
    );

    let [_, to] = ends_of(&model.describe(1), "line 1");
    assert!(
        to.distance(DVec2::new(28.64, 11.86)) < 1e-2,
        "the line went to {to}"
    );
    is_measured(&mut model, 22.5, Some(OF_THE_TRIAL));
}

#[test]
fn the_same_holds_where_two_lines_cross() {
    // The lines cross at (20, 10), at 45 degrees; 135 is measured to the left
    // of the crossing, above the first line.
    for (value, place) in [(45.0, (10.0, 12.0)), (135.0, (30.0, 12.0))] {
        let mut model = Model::with_a_sketch();
        model.done("draw_line", line((0.0, 10.0), (40.0, 10.0)));
        model.done("draw_line", line((10.0, 0.0), (30.0, 20.0)));

        model.done(
            "set_dimension",
            an_angle(["line 1", "line 2"], value, Some(place)),
        );

        let [from, to] = ends_of(&model.describe(1), "line 2");
        assert!(
            from.distance(DVec2::new(10.0, 0.0)) < 1e-4
                && to.distance(DVec2::new(30.0, 20.0)) < 1e-4,
            "{value} written at {place:?} moved the second line to {from}, {to}"
        );
        is_measured(&mut model, value, Some(place));
    }
}

/// The line and the axis clicked, the angle put down at that place with what it
/// reads there, then another value typed over it.
fn by_hand(mut part: PartDocument, place: (f64, f64), value: f64) -> (f64, [DVec2; 2]) {
    let drawing = &part.sketches()[0];
    let clicked = drawing.angle_to_axis(SegmentId(0), SketchAxis::U);
    let target = drawing.oriented(clicked, DVec2::from(place));
    let read = part.measured(0, target).expect("an angle reads");
    for value in [read, value] {
        part.apply(Operation::SetDimension {
            sketch: 0,
            target,
            value: value.into(),
            placement: None,
        });
    }
    let (from, to) = part.sketches()[0].endpoints(SegmentId(0));
    (read, [from, to])
}

#[test]
fn another_value_is_of_the_quarter_it_is_written_in_as_by_hand() {
    for (place, wide) in QUARTERS {
        let (drawn, value) = match wide {
            true => (157.5, 140.0),
            false => (22.5, 30.0),
        };
        let mut model = a_leaning_line(FAR);
        let (read, by_hand) = by_hand(model.in_the_file(), place, value);
        assert!(
            (read - drawn).abs() < 1e-3,
            "the hand reads {read} at {place:?}, not {drawn}"
        );

        model.done("set_dimension", an_angle(TO_THE_AXIS, value, Some(place)));

        let ends = ends_of(&model.describe(1), "line 1");
        assert!(
            same_place(ends[0], by_hand[0]) && same_place(ends[1], by_hand[1]),
            "{value} at {place:?} gives {ends:?}, and {by_hand:?} by hand"
        );
        is_measured(&mut model, value, Some(place));
    }
}
