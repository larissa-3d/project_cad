//! What a command answers once done: names and named cases, never sentences.

use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Report {
    /// The names of what was made, to give to the commands that follow.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<String>,
    /// What the part took otherwise than asked, or what changed besides.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// What the command was asked to tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Value>,
}

impl Report {
    pub(crate) fn making(made: Vec<String>) -> Self {
        Self {
            made,
            ..Self::default()
        }
    }

    pub(crate) fn answering(answer: Value) -> Self {
        Self {
            answer: Some(answer),
            ..Self::default()
        }
    }
}

/// Steps are numbered as the history shows them, sketches as they are named.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "note", rename_all = "snake_case")]
pub enum Note {
    /// The part had no scale, and has one from now on.
    ScaleDefined { millimeters_per_unit: f64 },
    /// The sketch was settled already: the dimension reads what is measured,
    /// and the value asked was not used.
    ReadoutOnly { dimension: String, measured: f64 },
    /// What went besides what was asked, by the names it had before.
    AlsoErased { names: Vec<String> },
    /// What spoke of a curve now cut and of none of its pieces, counted.
    AlsoLost { rules: usize, dimensions: usize },
    /// The corner no longer has room for that cut, and is drawn sharp until it
    /// has.
    CutDoesNotFit { sketch: u32, cut: String },
    /// More copies were asked than a full turn holds, so far apart: the full
    /// turn is laid.
    Capped {
        asked: usize,
        laid: usize,
        degrees: f64,
    },
    /// What holds that point kept it from the place asked: it stands there.
    LandedElsewhere { point: String, x: f64, y: f64 },
    /// `let_go` did not pull the point off that rule.
    StillHeld { point: String, rule: String },
    /// Another part goes by that name in the folder: this one has a number.
    NameTaken { asked: String },
    /// A size of that step no longer comes to anything it can use.
    StepBroken { step: usize },
    /// The matter of that step can no longer be computed.
    StepNotBuilt { step: usize },
    /// The faces of the edges of that step gave less than the size asked, in
    /// millimetres: the blend is laid at what they gave.
    BlendReduced { step: usize, asked: f64, taken: f64 },
    /// That step was built, with a surface leaning so little off square or
    /// parallel to another that a change too small to see may change it.
    BuiltOnAHair { step: usize, degrees: f64 },
    /// That step lays another number of elements, which `followed_by` names.
    StepRenumbered { step: usize, followed_by: usize },
    /// A dimension of that sketch no longer holds.
    DimensionBroken { sketch: u32 },
    /// That variable no longer comes to a number.
    VariableBroken { name: String },
    /// That sketch lost the face it was laid on, and stays where it was.
    FaceLost { sketch: u32 },
    /// That section lost the face it was laid on, and cuts nothing.
    SectionLost { section: usize },
}
