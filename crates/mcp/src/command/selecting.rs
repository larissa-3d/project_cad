//! What the user selected on the screen, in the names the commands take.

use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::workplace::Workplace;

/// Reads what the user selected in the application and changes nothing: what "this face" or "these edges" is. Answers `selected`, the names of the things in the order they were picked, faces, edges and corners of the part or things of a sketch, and with these last the number of the `sketch`. Every command takes these names, and takes "selected" itself in the place of one: {"face": "selected"} for the one thing selected, {"edges": ["selected"]} for all of them. Refused when nothing is selected, or when the part is not open in the application.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadSelection {}

impl Carried for ReadSelection {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.selection()
    }
}
