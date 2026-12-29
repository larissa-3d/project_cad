//! Millimetres and the drawing's own units, and the sizes a model writes.

use larissa_part::{Formula, PartDocument};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::refusal::Refusal;

/// Before the part has a scale a unit counts as a millimetre, which is how the
/// application shows it too.
pub(crate) fn to_units(document: &PartDocument, millimeters: f64) -> f64 {
    millimeters / document.scale()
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
}
