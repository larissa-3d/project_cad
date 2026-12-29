//! The part a session works on: made, or opened.

use std::path::PathBuf;

use larissa_part::Files;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Makes a new, empty part, saves it and works on it from then on. Every command that changes it afterwards saves it again.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePart {
    /// What the part is called, which names its file too. A name already taken in the folder gets a number after it.
    name: String,
    /// The absolute path of the folder to put it in. Left out, the folder where the application keeps its parts.
    folder: Option<PathBuf>,
}

impl Carried for CreatePart {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.create(self.name, self.folder)
    }
}

/// Opens a part file (.lpart) and works on it from then on. The part open before is already saved.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenPart {
    /// The absolute path of the file.
    path: PathBuf,
}

impl Carried for OpenPart {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.open(self.path)
    }
}
