//! What the server and the running application say to one another, one line of
//! JSON a message: a question of the server's, an answer of the application's.
//! What carries them is an adapter of the shell.

use std::path::PathBuf;

use larissa_part::{Holder, PartDocument};
use serde::{Deserialize, Serialize};

use crate::base64;
use crate::command::Command;
use crate::held::Held;
use crate::on_the_screen::Done;
use crate::part_told::PartTold;
use crate::pictures::Shown;
use crate::refusal::Refusal;
use crate::report::Report;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Question {
    /// What the screen shows, asked before each command and before anything is
    /// written. This form is read by every build and never changes: it is what
    /// tells two builds apart.
    Open {
        version: String,
        /// Whether the user stopped this session, which an application started
        /// since does not know. One that knows the session goes by what the
        /// user did there last.
        #[serde(default)]
        stopped: bool,
    },
    /// Do that on the part of that path, as the application said it.
    Do {
        path: PathBuf,
        command: Command,
        /// What the session holds, which an application it comes back to does
        /// not know.
        #[serde(default)]
        held: Option<Held>,
        /// Whether an application was given that hold already: one that finds
        /// nothing of it then lays it no more, the part it was on having gone.
        #[serde(default)]
        laid: bool,
        /// The part as the model was last told of it; nothing before the first
        /// answer.
        #[serde(default)]
        told: Option<PartTold>,
    },
    /// The command under way is no longer wanted. It has no answer of its own:
    /// that of `Do` tells whether it came in time.
    CallOff,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// Read by every build too: a field another build does not have is left out.
    Open {
        version: String,
        #[serde(default)]
        part: Option<PartOnScreen>,
        /// Whether the user stopped the model.
        #[serde(default)]
        stopped: bool,
    },
    Done {
        #[serde(with = "with_its_pictures")]
        report: Report,
        /// What an export makes, for the server to write.
        #[serde(with = "base64::if_any")]
        file: Option<Vec<u8>>,
        /// What the session holds from now on.
        #[serde(default)]
        held: Option<Held>,
        /// The part as the model is told of it by this answer.
        told: PartTold,
    },
    /// The sentence the model reads, which tells nothing of the part.
    Refused(String),
    /// Refused by a sentence that says what changed, or why the session holds
    /// nothing any more: given again, the command is done.
    RefusedOnce {
        said: String,
        #[serde(default)]
        held: Option<Held>,
        told: PartTold,
    },
    /// That part is not on the screen: nothing was done. `laid` when it left
    /// while the command computed, the window having what the session holds.
    NotOpen { laid: bool },
}

impl Answer {
    /// The answer to that model, refused on `part` as the command was tried on.
    pub fn refused(refusal: Refusal, part: &PartDocument, by: Holder) -> Self {
        let held = match refusal {
            Refusal::ChangedSince { .. } => Held::of(part, by),
            Refusal::TakenBack(_) | Refusal::UnheldAndChanged { .. } | Refusal::HoldLost(_) => None,
            _ => return refusal.into(),
        };
        Self::RefusedOnce {
            said: refusal.to_string(),
            told: PartTold::of(part, held.as_ref()),
            held,
        }
    }
}

impl From<Done> for Answer {
    fn from(done: Done) -> Self {
        let Done {
            report,
            file,
            held,
            told,
            ..
        } = done;
        Self::Done {
            report,
            file,
            held,
            told,
        }
    }
}

impl From<Refusal> for Answer {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal.to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartOnScreen {
    pub path: PathBuf,
    pub name: String,
    pub reference: bool,
    /// The unit an STL file was opened with.
    pub mm_per_unit: Option<f64>,
}

/// A report whole: its own JSON, the one a model reads, leaves its pictures out.
mod with_its_pictures {
    use serde::{Deserializer, Serializer};

    use super::*;

    #[derive(Serialize)]
    struct Written<'a> {
        told: &'a Report,
        pictures: &'a [Shown],
    }

    #[derive(Deserialize)]
    struct Heard {
        told: Report,
        pictures: Vec<Shown>,
    }

    pub fn serialize<S: Serializer>(report: &Report, to: S) -> Result<S::Ok, S::Error> {
        let pictures = &report.pictures;
        Written {
            told: report,
            pictures,
        }
        .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Report, D::Error> {
        let Heard { told, pictures } = Heard::deserialize(from)?;
        Ok(Report { pictures, ..told })
    }
}
