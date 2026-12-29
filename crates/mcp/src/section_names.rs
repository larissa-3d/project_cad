//! What the sections a part keeps are called, both ways: the number the part
//! tree shows each under, which no later one is given.

use larissa_part::{PartDocument, SavedSection};

use crate::refusal::Refusal;

pub(crate) fn number(section: usize) -> usize {
    section + 1
}

pub(crate) fn of_section(section: usize) -> String {
    format!("section {}", number(section))
}

/// The section kept under that number, as the part stands.
pub(crate) fn section(document: &PartDocument, asked: usize) -> Result<SavedSection, Refusal> {
    let standing = document.sections();
    standing
        .iter()
        .find(|kept| number(kept.id) == asked)
        .copied()
        .ok_or_else(|| {
            let numbers: Vec<String> = standing
                .iter()
                .map(|kept| number(kept.id).to_string())
                .collect();
            Refusal::NoSuchSection {
                number: asked,
                standing: match numbers.is_empty() {
                    true => "none".to_string(),
                    false => numbers.join(", "),
                },
            }
        })
}
