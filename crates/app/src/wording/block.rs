//! What keeps a model's task from being taken back or put back.

use larissa_part::{NotMoved, PartDocument};

use super::hold::in_the_tree;
use crate::lang::Catalogue;

/// Nothing where there was nothing to move, nor for what is asked about: a hold, and
/// what rests on it.
pub fn not_moved(lang: &Catalogue, refused: &NotMoved) -> Option<String> {
    match refused {
        NotMoved::Nothing | NotMoved::Held | NotMoved::RestedOn(_) => None,
        NotMoved::NameTaken(name) => {
            Some(lang.t_with("part_tree.block.name_taken", &[("name", name)]))
        }
    }
}

/// « Extrusion 2 et 1 autre s'appuient dessus »: the first is named, the others
/// counted.
pub fn rested_on(lang: &Catalogue, document: &PartDocument, resting: &[u32]) -> String {
    let Some((first, others)) = resting.split_first() else {
        return String::new();
    };
    let what = in_the_tree(lang, document, *first);
    let key = match others.len() {
        0 => "part_tree.block.rested_on",
        1 => "part_tree.block.rested_on_one_more",
        _ => "part_tree.block.rested_on_more",
    };
    let count = others.len().to_string();
    lang.t_with(key, &[("what", &what), ("count", &count)])
}
