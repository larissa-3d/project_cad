//! Millimetres and the drawing's own units, and the sizes a model writes.

use larissa_part::{Formula, PartDocument};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::ceilings::within_reach;
use crate::refusal::Refusal;

/// Before the part has a scale a unit counts as a millimetre, which is how the
/// application shows it too.
pub(crate) fn to_units(document: &PartDocument, millimeters: f64) -> f64 {
    millimeters / document.scale()
}

/// The same for a length or a coordinate a model gives, which has a ceiling.
pub(crate) fn asked_in_units(document: &PartDocument, millimeters: f64) -> Result<f64, Refusal> {
    within_reach(millimeters).map(|within| to_units(document, within))
}

/// A number, or a formula over the part's variables written as text, such as "width / 2".
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Size {
    Number(f64),
    Formula(String),
}

impl Size {
    /// The size as an operation records it, and what it comes to now.
    pub fn read(&self, document: &PartDocument) -> Result<(Formula, f64), Refusal> {
        match self {
            Self::Number(number) => Ok((Formula::from(*number), *number)),
            Self::Formula(text) => {
                document
                    .variables()
                    .size_of(text)
                    .map_err(|unusable| Refusal::Size {
                        text: text.clone(),
                        why: unusable.into(),
                    })
            }
        }
    }

    /// The same for a size that is a length, in millimetres.
    pub fn read_length(&self, document: &PartDocument) -> Result<(Formula, f64), Refusal> {
        let (written, value) = self.read(document)?;
        within_reach(value)?;
        Ok((written, value))
    }
}

/// Whether two numbers are one, a hair of rounding aside.
pub(crate) fn same_number(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-9
}

/// Whether two sizes are written alike.
pub(crate) fn written_alike(one: &Formula, other: &Formula) -> bool {
    match (one.as_number(), other.as_number()) {
        (Some(one), Some(other)) => same_number(one, other),
        _ => one == other,
    }
}

/// The size asked, or the one that stands when the two are written alike.
pub(crate) fn kept_or(asked: Formula, standing: &Formula) -> Formula {
    match written_alike(&asked, standing) {
        true => standing.clone(),
        false => asked,
    }
}
