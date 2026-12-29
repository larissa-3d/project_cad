//! The part's variables as the file holds them and as the model reads them.

use serde_json::{Value, json};

use super::Model;

/// A part with `width` at 60 and a sketch on the xy plane holding "line 1",
/// 40 long, dimensioned to `width / 2`: "dimension 1" of sketch 1.
pub fn a_line_as_long_as_half_a_width() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("set_variable", json!({"name": "width", "value": 60.0}));
    model.done("draw_line", super::line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": "width / 2"}),
    );
    model
}

/// Each variable of the file, after reload, as its name, its formula as it
/// is written and what it comes to, in the order they were made.
pub fn variables_in_the_file(model: &Model) -> Vec<(String, String, f64)> {
    let part = model.in_the_file();
    let variables = part.variables();
    let values = variables.values();
    variables
        .live()
        .map(|(id, variable)| {
            (
                variable.name().to_string(),
                variables.written(variable.formula()),
                values[id.0],
            )
        })
        .collect()
}

/// What `describe_variables` answers: the list of variables.
pub fn described(model: &mut Model) -> Vec<Value> {
    model
        .done("describe_variables", json!({}))
        .answer
        .expect("describe_variables answers")["variables"]
        .as_array()
        .expect("a list of variables")
        .clone()
}

/// The entry of one variable in what `describe_variables` answers.
pub fn entry_of(model: &mut Model, name: &str) -> Value {
    described(model)
        .into_iter()
        .find(|variable| variable["name"] == name)
        .unwrap_or_else(|| panic!("no variable named {name} is described"))
}

/// The same part, opened by another model from the file: what a later session
/// reads.
pub fn reloaded(model: &Model) -> Model {
    let mut other = model.beside();
    other.done("open_part", json!({"path": model.path()}));
    other
}
