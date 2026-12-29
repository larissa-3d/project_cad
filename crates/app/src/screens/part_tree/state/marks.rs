//! The quiet words a line of the history or a row of the tree is marked with.

use larissa_part::{KeptOff, PartDocument};

use crate::lang::Catalogue;

/// « modèle · réservé · expérimental »: those that hold, in one.
pub fn mark<const N: usize>(words: [Option<String>; N]) -> Option<String> {
    let words: Vec<String> = words.into_iter().flatten().collect();
    (!words.is_empty()).then(|| words.join(" · "))
}

/// The word of what a model keeps the hand off: the operation at that place of
/// the list, or the step it opened.
pub fn held(
    lang: &Catalogue,
    document: &PartDocument,
    kept: &KeptOff,
    position: usize,
) -> Option<String> {
    kept.holds_operation(document, position)
        .then(|| lang.t("hold.mark"))
}

/// The word on every step of a part made from an import, which all stand on
/// it: a mark, and not a badge, as nothing is wrong with them.
pub(super) fn experimental(document: &PartDocument, lang: &Catalogue) -> Option<String> {
    let stands_on_one = document.stands_on_an_import().is_some();
    stands_on_one.then(|| lang.t("part_tree.experimental"))
}
