//! The part a session works on: made, opened, or made from an import; and those
//! there are to open.

use std::path::PathBuf;

use larissa_part::library::Folder;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Carried;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::workplace::Workplace;

/// Makes a new, empty part, saves it and works on it from then on. Every command that changes it afterwards saves it again.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePart {
    /// What the part is called, which names its file too. A name already taken in the folder gets a number after it.
    name: String,
    /// The absolute path of the folder to put it in. Left out, the folder where the application keeps its parts.
    folder: Option<PathBuf>,
}

/// Opens a part file (.lpart), or a STEP or an STL file another program wrote, and works on it from then on. With no `path`, the part on the screen of the application, the one the user sees. With nothing opened in the session, a command that needs a part takes that one by itself; a part the session opened or created stays its own. The part open before is already saved. Answers its `name`, its `path` and `reference`: true for a STEP or an STL, which is described, measured and exported, and which nothing changes; make_import_editable makes a part of a STEP.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenPart {
    /// The absolute path of the file, ending in .lpart, .step, .stp or .stl. Left out, the part on the screen.
    path: Option<PathBuf>,
    /// For an STL file, which says no unit, and for it alone, unless it is on the screen already: how many millimetres one of its numbers is worth, 1 when it was written in millimetres, 25.4 in inches.
    mm_per_unit: Option<f64>,
}

/// Makes a part of the STEP file that is open, and works on it from then on: a new part file, whose first step is the import and on which one draws and raises matter. The STEP file is left as it is. Answers as open_part does. Only a STEP file of one body can be; an STL cannot.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MakeImportEditable {
    /// The absolute path of the part file to write, ending in .lpart, which also names the part. Left out, the name of the STEP file, in the folder where the application keeps its parts.
    path: Option<PathBuf>,
}

/// Lists the parts there are to open and changes nothing. Answers the `folder` looked in and its `parts`, those of the folders under it included, each with its `name` and the `path` open_part takes, and `on_screen`: true for the part on the screen of the application, listed even when it is in another folder. STEP files are listed too; STL files are not.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListParts {
    /// The absolute path of the folder to look in. Left out, the folder where the application keeps its parts.
    folder: Option<PathBuf>,
}

impl Carried for CreatePart {
    const IS_ABOUT_FILES: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.create(self.name, self.folder)
    }
}

impl Carried for OpenPart {
    const IS_ABOUT_FILES: bool = true;
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.open(self.path, self.mm_per_unit)
    }
}

impl Carried for MakeImportEditable {
    const IS_ABOUT_FILES: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.make_editable(self.path)
    }
}

impl Carried for ListParts {
    const IS_ABOUT_FILES: bool = true;
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        let library = workplace.library(self.folder)?;
        let mut parts = Vec::new();
        listed(&library, workplace, &mut parts);
        let not_listed = !parts.iter().any(|part| part["on_screen"] == json!(true));
        if let Some((name, path)) = workplace.part_on_the_screen().filter(|_| not_listed) {
            parts.push(json!({"name": name, "path": path, "on_screen": true}));
        }
        Ok(Report::answering(
            json!({"folder": library.path, "parts": parts}),
        ))
    }
}

fn listed(folder: &Folder, workplace: &impl Workplace, parts: &mut Vec<Value>) {
    for under in &folder.folders {
        listed(under, workplace, parts);
    }
    for part in &folder.parts {
        let mut told = json!({"name": part.name, "path": part.path});
        if workplace.is_on_the_screen(&part.path) {
            told["on_screen"] = json!(true);
        }
        parts.push(told);
    }
}
