//! The part's variables, with what is written from each.

use larissa_part::PartDocument;
use serde_json::{Value, json};

use crate::variable_words::used_by;

pub(crate) fn variables(document: &PartDocument) -> Value {
    let all = document.variables();
    let values = all.values();
    let each: Vec<Value> = all
        .live()
        .map(|(id, variable)| {
            let uses: Vec<String> = document
                .uses_of(id)
                .into_iter()
                .map(|used| used_by(document, used))
                .collect();
            json!({
                "name": variable.name(),
                "formula": all.written(variable.formula()),
                "value": values.get(id.0).copied().filter(|value| value.is_finite()),
                "used_by": uses,
            })
        })
        .collect();
    json!({ "variables": each })
}
