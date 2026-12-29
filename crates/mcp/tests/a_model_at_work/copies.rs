//! Ways to find, in the description a model reads, the copies a pattern or a
//! mirror laid, and drawings to copy from.

use glam::DVec2;
use larissa_sketch::{Element, PointId, SegmentId};
use serde_json::{Value, json};

use super::{Model, at, ends_of, is_near, line};

/// Whether some line of the description runs between those two places, either
/// way round.
pub fn has_a_line(sketch: &Value, one: (f64, f64), other: (f64, f64)) -> bool {
    named_line(sketch, one, other).is_some()
}

/// The name of the line that runs between those two places, either way round.
pub fn named_line(sketch: &Value, one: (f64, f64), other: (f64, f64)) -> Option<String> {
    let (one, other) = (DVec2::new(one.0, one.1), DVec2::new(other.0, other.1));
    let near = |a: DVec2, b: DVec2| is_near(a.x, b.x) && is_near(a.y, b.y);
    sketch["lines"]
        .as_array()
        .expect("a list of lines")
        .iter()
        .map(|entry| entry["name"].as_str().expect("a name"))
        .find(|name| {
            let [from, to] = ends_of(sketch, name);
            (near(from, one) && near(to, other)) || (near(from, other) && near(to, one))
        })
        .map(str::to_string)
}

/// What clicking "line 1" of `a_short_line` holds in the application: the line
/// and its two ends. A name of a line given to a copy stands for the same.
pub fn a_line_with_its_ends() -> Vec<Element> {
    vec![
        Element::Segment(SegmentId(0)),
        Element::Point(PointId(1)),
        Element::Point(PointId(2)),
    ]
}

pub fn how_many_lines(sketch: &Value) -> usize {
    sketch["lines"].as_array().expect("a list of lines").len()
}

/// "line 1", from (10, 5) to (20, 5), away from both axes and the origin.
pub fn a_short_line() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 5.0), (20.0, 5.0)));
    model
}

/// "line 1" as above, and "line 2", a vertical line from (100, 0) to (100, 40).
pub fn a_line_and_a_wall() -> Model {
    let mut model = a_short_line();
    model.done("draw_line", line((100.0, 0.0), (100.0, 40.0)));
    model
}

/// A circle of 8 centred at (30, 20), "circle 1", and the wall "line 1" from
/// (100, 0) to (100, 40).
pub fn a_circle_and_a_wall() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((100.0, 0.0), (100.0, 40.0)));
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(30.0, 20.0), "radius": 8.0}),
    );
    model
}
