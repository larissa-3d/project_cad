//! What is said of a model that was refused: what it wanted to do again, by its
//! line in the history, and why it is blocked.

use larissa_mcp::RefusedInARow;
use larissa_part::history::Operation;
use larissa_part::{Hold, PartDocument};

use super::{history, hold};
use crate::lang::Catalogue;

/// « Le modèle veut refaire 4. Cercle ».
pub fn wants_again(lang: &Catalogue, document: &PartDocument, number: u32) -> String {
    let line = line(lang, document, number);
    lang.t_with("model_pill.wants_again", &[("line", &line)])
}

/// « Modèle bloqué, 3 refus : », and why the last was.
pub fn blocked(lang: &Catalogue, why: &str) -> String {
    let times = RefusedInARow::AT_MOST.to_string();
    lang.t_with("model_pill.blocked", &[("times", &times), ("why", why)])
}

/// « vous avez annulé 4. Cercle ».
pub fn undone(lang: &Catalogue, document: &PartDocument, number: u32) -> String {
    let line = line(lang, document, number);
    lang.t_with("model_pill.blocked_undone", &[("line", &line)])
}

/// « un autre modèle travaille sur l'esquisse 1 ».
pub fn held_by_another(lang: &Catalogue, document: &PartDocument, held: Hold) -> String {
    let what = hold::what(lang, document, held);
    lang.t_with("model_pill.blocked_held", &[("what", &what)])
}

/// « la pièce n'accepte pas ce qu'il demande ».
pub fn not_taken(lang: &Catalogue) -> String {
    lang.t("model_pill.blocked_other")
}

/// « 4. Cercle », as the history lists it, undone or not.
fn line(lang: &Catalogue, document: &PartDocument, number: u32) -> String {
    let done = &document.history;
    let Some(position) = done.position_of(number) else {
        return String::new();
    };
    let operation = &done.operations()[position];
    let name = match operation {
        Operation::Extrude { .. } | Operation::Revolve { .. } => {
            hold::in_the_tree(lang, document, number)
        }
        _ => history::label(lang, document.variables(), operation),
    };
    format!("{}. {name}", done.line_after(position + 1))
}
