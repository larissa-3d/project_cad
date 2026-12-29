//! A model lays a point and a symmetric line as the application's tools do.
//!
//! Arguments of `draw_point`: `sketch`, `at` (a place). Of
//! `draw_symmetric_line`: `sketch`, `middle` and `end` (places), `construction`
//! (optional).
//!
//! - a point in the open, one on a line and one on its middle —
//!   `a_point_is_laid_free_or_held_on_the_line_it_falls_on`
//! - a symmetric line grows equally on both sides of its middle, which a rule
//!   holds halfway —
//!   `a_symmetric_line_grows_equally_on_both_sides_of_its_middle`
//! - a symmetric line with no length is refused —
//!   `a_symmetric_line_with_no_length_is_refused`

mod a_model_at_work;

use a_model_at_work::{Model, at, ends_of, entry, line, place_of, same_place, texts};
use glam::DVec2;
use larissa_part::{Operation, PointRef};
use larissa_sketch::{SegmentId, Support};
use serde_json::json;

#[test]
fn a_point_is_laid_free_or_held_on_the_line_it_falls_on() {
    let mut model = Model::with_a_sketch();

    let free = model.done("draw_point", json!({"sketch": 1, "at": at(12.0, 7.0)}));

    assert_eq!(free.made, ["point 1"]);
    assert_eq!(
        model.last_step(),
        Operation::AddPoint {
            sketch: 0,
            position: DVec2::new(12.0, 7.0),
            on: vec![],
        },
        "a point in the open is held by nothing"
    );
    let sketch = model.describe(1);
    assert!(
        same_place(place_of(&sketch, "point 1"), DVec2::new(12.0, 7.0)),
        "the point is not where it was laid: {sketch}"
    );

    model.done("draw_line", line((10.0, 10.0), (50.0, 20.0)));
    model.done("draw_point", json!({"sketch": 1, "at": at(20.0, 12.5)}));
    assert_eq!(
        model.last_step(),
        Operation::AddPoint {
            sketch: 0,
            position: DVec2::new(20.0, 12.5),
            on: vec![Support::Segment(SegmentId(0))],
        },
        "a point falling on a line is not held on it"
    );

    model.done("draw_point", json!({"sketch": 1, "at": at(30.0, 15.0)}));
    assert_eq!(
        model.last_step(),
        Operation::AddPoint {
            sketch: 0,
            position: DVec2::new(30.0, 15.0),
            on: vec![Support::Middle(SegmentId(0))],
        },
        "a point falling on the middle of a line is not held on that middle, as a click holds it"
    );
}

#[test]
fn a_symmetric_line_grows_equally_on_both_sides_of_its_middle() {
    let mut model = Model::with_a_sketch();

    let report = model.done(
        "draw_symmetric_line",
        json!({"sketch": 1, "middle": at(10.0, 10.0), "end": at(30.0, 10.0)}),
    );

    assert!(
        report.made.contains(&"line 1".to_string()),
        "the line is not named: {:?}",
        report.made
    );
    match model.last_step_parts().first() {
        Some(Operation::AddSymmetricSegment {
            sketch,
            middle,
            end,
            construction,
        }) => {
            assert_eq!(*sketch, 0);
            assert_eq!(*middle, PointRef::New(DVec2::new(10.0, 10.0)));
            assert_eq!(*end, PointRef::New(DVec2::new(30.0, 10.0)));
            assert!(!construction);
        }
        other => panic!("the step is not a symmetric line: {other:?}"),
    }

    let sketch = model.describe(1);
    let mut ends = ends_of(&sketch, "line 1");
    ends.sort_by(|one, other| one.x.total_cmp(&other.x));
    assert!(
        same_place(ends[0], DVec2::new(-10.0, 10.0)) && same_place(ends[1], DVec2::new(30.0, 10.0)),
        "the line does not reach as far on the other side: {ends:?}"
    );
    let rules = sketch["rules"].as_array().expect("a list of rules");
    assert_eq!(rules.len(), 1, "the middle is held by one rule: {rules:?}");
    assert_eq!(rules[0]["rule"], "midpoint");
    assert!(
        texts(&rules[0]["of"]).contains(&"line 1"),
        "the rule does not name the line: {rules:?}"
    );
    assert_eq!(entry(&sketch, "lines", "line 1")["construction"], false);
}

#[test]
fn a_symmetric_line_with_no_length_is_refused() {
    let mut model = Model::with_a_sketch();

    let said = model.refused(
        "draw_symmetric_line",
        json!({"sketch": 1, "middle": at(10.0, 10.0), "end": at(10.0, 10.0)}),
    );

    assert!(
        said.contains("length"),
        "the refusal does not say a line needs a length: {said}"
    );
}
