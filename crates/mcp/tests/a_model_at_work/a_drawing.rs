//! A drawing rich enough to lay any rule and any dimension on, and ways to
//! read what a model reads of it.

use glam::DVec2;
use serde_json::{Value, json};

use super::{Model, at, entry, line, place_of};

/// What the rich drawing holds, by the names a model uses: three lines, the
/// first two meeting at a corner and the third crossing the first; two circles,
/// two arcs, an ellipse, and a free point far from the rest. Nothing is
/// dimensioned, so the part has no scale yet.
pub struct Rich {
    pub model: Model,
    pub free_point: String,
}

pub fn a_rich_sketch() -> Rich {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 40.0)));
    model.done("draw_line", line((50.0, 40.0), (80.0, 10.0)));
    model.done("draw_line", line((20.0, 0.0), (20.0, 30.0)));
    for (x, radius) in [(100.0, 8.0), (140.0, 5.0)] {
        model.done(
            "draw_circle",
            json!({"sketch": 1, "center": at(x, 50.0), "radius": radius}),
        );
    }
    for (x, reach) in [(100.0, 10.0), (140.0, 5.0)] {
        model.done(
            "draw_arc",
            json!({
                "sketch": 1,
                "center": at(x, 100.0),
                "start": at(x + reach, 100.0),
                "end": at(x, 100.0 + reach),
            }),
        );
    }
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(60.0, 100.0),
            "first_end": at(80.0, 100.0),
            "reach": at(60.0, 110.0),
        }),
    );
    let free_point = model
        .done("draw_point", json!({"sketch": 1, "at": at(200.0, 200.0)}))
        .made
        .remove(0);
    Rich { model, free_point }
}

/// The name of the point of the description that stands there.
pub fn point_at(sketch: &Value, x: f64, y: f64) -> String {
    let wanted = DVec2::new(x, y);
    sketch["points"]
        .as_array()
        .expect("a list of points")
        .iter()
        .find(|point| {
            place_of(sketch, point["name"].as_str().expect("a name")).distance(wanted) < 1e-6
        })
        .unwrap_or_else(|| panic!("no point at ({x}, {y}) in {sketch}"))["name"]
        .as_str()
        .expect("a name")
        .to_string()
}

/// Which way a line of the description runs, from its start to its end.
pub fn direction_of(sketch: &Value, line: &str) -> DVec2 {
    let entry = entry(sketch, "lines", line);
    let from = place_of(sketch, entry["from"].as_str().expect("a start"));
    let to = place_of(sketch, entry["to"].as_str().expect("an end"));
    to - from
}

/// The dimensions the description lists, as the model reads them.
pub fn dimensions_of(sketch: &Value) -> Vec<Value> {
    sketch["dimensions"]
        .as_array()
        .expect("a list of dimensions")
        .clone()
}

/// The rules the description lists, as the model reads them.
pub fn rules_of(sketch: &Value) -> Vec<Value> {
    sketch["rules"].as_array().expect("a list of rules").clone()
}

/// The description of a sketch, which the model reads again after a command.
pub fn described(model: &mut Model) -> Value {
    model.describe(1)
}
