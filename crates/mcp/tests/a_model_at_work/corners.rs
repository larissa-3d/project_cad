//! Drawings with corners to cut, and ways to read the cuts a part's file holds.

use larissa_part::Operation;
use larissa_sketch::CornerCut;
use serde_json::json;

use super::{Model, line};

/// Two lines meeting at "point 2": "line 1" is 40 long, "line 2" is 30 long,
/// and "point 1" and "point 3" are free ends, not corners.
pub fn two_lines_at_a_corner() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((50.0, 10.0), (50.0, 40.0)));
    model
}

/// A path of three lines, "point 2" and "point 3" being its two corners: the
/// middle line is 30 long, the last one only 5.
pub fn a_path_with_a_short_end() -> Model {
    let mut model = two_lines_at_a_corner();
    model.done("draw_line", line((50.0, 40.0), (55.0, 40.0)));
    model
}

/// A line and a quarter of a circle meeting at "point 2", at a right angle.
pub fn a_line_and_an_arc() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": {"x": 60.0, "y": 10.0},
            "start": {"x": 50.0, "y": 10.0},
            "end": {"x": 60.0, "y": 0.0},
        }),
    );
    model
}

/// The cuts that stand in the sketch of the part's file, in the order of
/// their names: the first is "cut 1".
pub fn cuts_in_the_file(model: &Model) -> Vec<CornerCut> {
    model.in_the_file().sketches()[0]
        .live_corner_cuts()
        .map(|(_, cut)| cut)
        .collect()
}

/// How many steps the part is at, in memory and in its file alike.
pub fn steps_in_effect(model: &Model) -> usize {
    model.standing().expect("a part is open").in_effect
}

/// The last step in effect, as one operation or the several it was folded
/// from.
pub fn last_operations(model: &Model) -> Vec<Operation> {
    model.last_step_parts()
}
