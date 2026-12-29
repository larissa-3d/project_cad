//! What a client is told of the server when it connects, and hands to its
//! model: how to read a report. Every word is the `///` of [`Report`] and of
//! [`Note`], so that a note cannot be there and go unexplained.

use schemars::{JsonSchema, SchemaGenerator};
use serde_json::Value;

use crate::report::{Note, Report};

pub(crate) fn instructions() -> String {
    let report = read_off::<Report>();
    let mut lines = vec![description(&report)];
    let fields = report["properties"].as_object();
    lines.extend(
        fields
            .into_iter()
            .flatten()
            .map(|(name, field)| line(name, field)),
    );
    let notes = read_off::<Note>();
    lines.push(description(&notes));
    let kinds = notes["oneOf"].as_array();
    lines.extend(kinds.into_iter().flatten().filter_map(|kind| {
        let name = kind["properties"]["note"]["const"].as_str()?;
        Some(line(name, kind))
    }));
    lines.join("\n")
}

fn read_off<T: JsonSchema>() -> Value {
    SchemaGenerator::default()
        .into_root_schema_for::<T>()
        .to_value()
}

fn line(name: &str, said: &Value) -> String {
    format!("- `{name}`: {}", description(said))
}

/// On one line, however the `///` is folded.
fn description(of: &Value) -> String {
    let said = of["description"].as_str().unwrap_or_default();
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}
