//! A part with one of everything `read_part` tells, some of it undone and some
//! of it broken.

use serde_json::json;

use super::matter::{body, circle, edge_between, name_of, rectangle, the_top};
use super::{Model, at};

/// A plate of 80 by 60 by 20, drawn at two millimetres a unit: its scale, its
/// pocket and its corner all tell a millimetre from a unit.
///
/// `width` is 80 and `half` is `width / 2`. Sketch 1 holds the outline, its
/// "line 1" dimensioned to `width` and "line 2" to 60; step 7 raises it by 20.
/// Sketch 2, on the top, holds a circle dimensioned to `half / 2`, which step 11
/// cuts 8 deep. Step 12 rounds an upright edge by 6. Sketch 3 held a circle that
/// step 15 raised, and step 16 erased it: step 15 is broken. Step 17 chamfered
/// another upright edge, and is undone.
pub fn a_rich_part() -> Model {
    let mut model = Model::with_a_part();
    model.done("set_variable", json!({"name": "width", "value": 80.0}));
    model.done(
        "set_variable",
        json!({"name": "half", "value": "width / 2"}),
    );
    model.done("start_sketch", json!({"plane": "xy"}));
    rectangle(&mut model, 1, (0.0, 0.0), (40.0, 30.0));
    dimension(&mut model, 1, "line 1", json!("width"));
    dimension(&mut model, 1, "line 2", json!(60.0));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 20.0, "mode": "add"}),
    );
    on_the_top(&mut model);
    circle(&mut model, 2, (30.0, 30.0), 9.0);
    dimension(&mut model, 2, "circle 1", json!("half / 2"));
    model.done(
        "extrude",
        json!({"sketch": 2, "distance": -8.0, "mode": "cut"}),
    );
    upright(&mut model, (80.0, 60.0), "fillet", 6.0);
    on_the_top(&mut model);
    circle(&mut model, 3, (60.0, 20.0), 5.0);
    model.done(
        "extrude",
        json!({"sketch": 3, "distance": 5.0, "mode": "add"}),
    );
    model.done("erase", json!({"sketch": 3, "of": ["circle 1"]}));
    upright(&mut model, (80.0, 0.0), "chamfer", 3.0);
    model.done("undo", json!({}));
    model
}

fn on_the_top(model: &mut Model) {
    let top = the_top(model);
    model.done("start_sketch", json!({"face": top}));
}

fn dimension(model: &mut Model, sketch: u32, of: &str, value: serde_json::Value) {
    model.done(
        "set_dimension",
        json!({"sketch": sketch, "of": [of], "value": value, "at": at(10.0, -10.0)}),
    );
}

/// The edge standing over that place of the ground, blended.
fn upright(model: &mut Model, (x, y): (f64, f64), shape: &str, size: f64) {
    let edge = name_of(&edge_between(&body(model), [x, y, 0.0], [x, y, 20.0]));
    model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": shape, "size": size}),
    );
}
