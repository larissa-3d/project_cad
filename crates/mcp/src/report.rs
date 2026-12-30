//! What a command answers once done: names and named cases, never sentences.
//! What each means is its `///`, which the model is given when it connects.

use larissa_part::{Capped, PartDocument};
use schemars::JsonSchema;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};

use crate::held::Held;
use crate::pictures::Shown;

/// Builds parts for the Larissa 3D application. Each command is one step of the history of the open part, saved at once, or is refused with a sentence and changes nothing. With nothing opened or created in the session, a command works on the part on the screen of the application, as open_part with no path would open it. A part open in the application is worked on there, before the user's eyes, and any other in its file: nothing has to be said for it. `selected` goes for a name wherever a face, an edge, a corner or a thing drawn is named: what the user selected there, as in "this face". To work on an earlier step while the user carries on after it, hold it: what you draw goes into it, a new step right after it, and nobody else changes it until you release it. Without a hold, new steps go at the end. What the user undid of your work is refused when you do it again: ask the user, who alone can allow it in the application, and do not get to the same thing another way. Refused three times in a row, you are blocked until the user lets you go on: after two, stop and ask. A report holds, each left out when there is nothing to say:
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Report {
    /// The names of what was made, to give to the commands that follow.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<String>,
    /// The rules a shape just drawn is held by from the start, laid by themselves where it fell on an axis, on a curve or square: each with its `name`, `rule` and `of`, as describe_sketch gives them. Erase one by its name to let go of it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<Value>,
    /// The points already there that a shape just drawn stands on from now on, its places having fallen on them: moving one moves both.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub joined: Vec<String>,
    /// What the part took otherwise than asked, or what changed besides. Each is explained below.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// What the command was asked to tell. Of any command that changes a sketch matter is raised from, or a variable under matter, it holds `volume` too: what the whole part holds from now on, or the part there while a step is held, in cubic millimetres.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Value>,
    /// They go beside the report, and never in its text.
    #[serde(skip)]
    pub pictures: Vec<Shown>,
    /// Where the command was done: "on the screen", on the part open in the application, or "in the file".
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub done: Option<Where>,
    /// How many changes the part went through, whoever made them, once the command is done. When someone else changed it since you last saw it, your next change is refused once, with what changed: look at what it moved, then ask again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
    /// What you hold, while you hold a step: the last one, once you have put others in after it. The names and the measures of the report are of the part as it stands just after it, the later steps left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_at: Option<String>,
}

/// Written as it is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Where {
    #[error("on the screen")]
    OnTheScreen,
    #[error("in the file")]
    InTheFile,
}

#[derive(Debug, thiserror::Error)]
#[error("{0} is no place a command is done")]
struct Nowhere(String);

impl Serialize for Where {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Where {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        [Self::OnTheScreen, Self::InTheFile]
            .into_iter()
            .find(|place| place.to_string() == said)
            .ok_or_else(|| D::Error::custom(Nowhere(said)))
    }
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

    /// The same, said of the part as the command leaves it.
    pub(crate) fn of(self, part: &PartDocument, held: Option<&Held>) -> Self {
        Self {
            version: Some(part.version()),
            working_at: held.and_then(|held| held.works_at(part)),
            ..self
        }
    }

    /// Answers that too, beside what the command answers.
    pub(crate) fn answer_also(&mut self, name: &str, value: f64) {
        self.answer.get_or_insert_with(|| json!({}))[name] = json!(value);
    }
}

/// Under this a lean, in degrees, is the rounding of a drawing settled: no one
/// means one so small, and it shifts nothing that could be measured.
const HARMLESS_LEAN: f64 = 1e-6;

/// The notes there are, by what `note` says. A command that comes with one was carried out all the same:
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "note", rename_all = "snake_case")]
pub enum Note {
    /// The part had no scale, and has one from now on: one unit as it was drawn is worth that many millimetres, and every coordinate is read in them.
    ScaleDefined { millimeters_per_unit: f64 },
    /// The sketch was settled already: the dimension reads what is measured, and the value asked was not used.
    ReadoutOnly { dimension: String, measured: f64 },
    /// What went besides what was asked, by the names it had before.
    AlsoErased { names: Vec<String> },
    /// How many rules and dimensions went with a curve now cut, none of its pieces keeping them.
    AlsoLost { rules: usize, dimensions: usize },
    /// The corner no longer has room for that cut, and is drawn sharp until it has.
    CutDoesNotFit { sketch: u32, cut: String },
    /// The circular pattern of that step was asked for more copies than a full turn holds, so many degrees apart: the full turn is laid.
    Capped {
        step: usize,
        asked: usize,
        laid: usize,
        degrees: f64,
    },
    /// What holds that point kept it from the place asked: it stands at x and y instead.
    LandedElsewhere { point: String, x: f64, y: f64 },
    /// The point is on that rule still: `let_go` did not pull it off.
    StillHeld { point: String, rule: String },
    /// Another part goes by that name in the folder: this one has a number after it.
    NameTaken { asked: String },
    /// A size of that step no longer comes to anything it can use, or none of its areas is enclosed any more, and the step does nothing until it does.
    StepBroken { step: usize },
    /// That step took every closed area of its sketch, and leaves out that many of those there are now: it stands on the ones it was given. Give it all of them with change_extrusion or change_revolution when they are meant.
    AreasLeftOut { step: usize, areas: usize },
    /// That many areas of that step are no longer enclosed, and it goes on with the others. Areas drawn there again are new ones: give them to it with change_extrusion or change_revolution.
    AreasLost { step: usize, areas: usize },
    /// That many areas of that step are now others, across a curve that bounds both: the drawing moved past the places given for them. Give it the ones meant with change_extrusion or change_revolution.
    AreasSwapped { step: usize, areas: usize },
    /// The matter of that step can no longer be computed, and the part stands without it.
    StepNotBuilt { step: usize },
    /// The faces of the edges of that step gave less than the size asked, in millimetres: the blend is laid at what they gave.
    BlendReduced { step: usize, asked: f64, taken: f64 },
    /// That step was built, exact enough to use, but on a difference too small to be meant: one of its surfaces leans that many degrees off square or parallel to another, and changing it a little may change what is built. `harmless` true: the lean is the rounding of the drawing and there is nothing to do. `harmless` false: make the two square or parallel, unless the lean is meant.
    BuiltOnAHair {
        step: usize,
        degrees: f64,
        harmless: bool,
    },
    /// That step lays another number of elements than it did, and the step `followed_by` names elements after them: look at what that one holds now.
    StepRenumbered { step: usize, followed_by: usize },
    /// A dimension of that sketch no longer holds: the drawing does not take its value.
    DimensionBroken { sketch: u32 },
    /// That variable no longer comes to a number, as after a division by zero.
    VariableBroken { name: String },
    /// That sketch lost the face it was laid on, and stays where it was.
    FaceLost { sketch: u32 },
    /// That section lost the face it was laid on, and cuts nothing until change_section lays it on another.
    SectionLost { section: usize },
    /// The file had changed outside, saved by the application for instance: the part was read again first, and names given before may be of other things now.
    ReadAgain,
    /// The user changed the part since you last saw it, and names given before may be of other things now: what was done, by the lines read_part gives.
    ChangedSince { changed: Vec<String> },
    /// The user changed the part further on than the step you hold, which your work does not feel: what was done, by the lines read_part gives.
    ChangedFurtherOn { changed: Vec<String> },
    /// The user took back what you held: you hold nothing any more, and new steps go at the end of the part. Your next change goes through.
    TakenBack { held: String },
    /// What you held on the part you opened again had ended before: why, and what changed there since you last saw it. The part is open all the same, nothing is held, and your next change goes through.
    HoldEnded { why: String },
    /// The change is done on the screen, and the file of the part could not be written, for that reason: the application writes it again at its next frames, and until it can, the change is on the screen alone. Tell the user.
    NotSaved { why: String },
}

impl Note {
    pub(crate) fn capped(step: usize, capped: Capped) -> Self {
        let Capped {
            asked,
            laid,
            degrees,
        } = capped;
        Self::Capped {
            step,
            asked,
            laid,
            degrees,
        }
    }

    pub(crate) fn built_on_a_hair(step: usize, degrees: f64) -> Self {
        Self::BuiltOnAHair {
            step,
            degrees,
            harmless: degrees.abs() < HARMLESS_LEAN,
        }
    }
}
