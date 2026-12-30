//! What is said of a step a model holds, and of one of the user's it broke: the
//! step goes by the name the tree gives it, with its article, or by its line in
//! the history.

use larissa_part::history::{Operation, StepKind};
use larissa_part::{HeldOff, Hold, PartDocument};

use super::{history, sketch};
use crate::lang::Catalogue;

/// How a step is told from the others: by a number of its own kind.
enum Named {
    Sketch(u32),
    Extrusion(usize),
    Revolution(usize),
    Section(usize),
    /// Any other, by its line in the history.
    Line(usize),
}

/// « Le modèle travaille sur l'esquisse 2 », to a gesture it refuses.
pub fn refused(lang: &Catalogue, document: &PartDocument, held_off: HeldOff) -> String {
    saying(lang, "hold.refused", &what(lang, document, held_off.hold))
}

/// The same under the question asked before the model is interrupted.
pub fn interrupted(lang: &Catalogue, document: &PartDocument, held: Hold) -> String {
    saying(lang, "hold.interrupt_body", &what(lang, document, held))
}

/// « Un modèle travaille sur l'esquisse 2 », on the pill.
pub fn works_on(lang: &Catalogue, document: &PartDocument, held: Hold) -> String {
    saying(lang, "hold.pill", &what(lang, document, held))
}

/// How many of the steps broken are named, the others being counted.
const NAMED_AT_MOST: usize = 2;

/// « Le modèle a cassé Extrusion 3 », two steps after a comma, the others
/// counted.
pub fn broke(lang: &Catalogue, document: &PartDocument, steps: &[u32]) -> String {
    let names = steps.iter().take(NAMED_AT_MOST);
    let names = names.map(|step| in_the_tree(lang, document, *step));
    let what = names.collect::<Vec<_>>().join(", ");
    match steps.len().saturating_sub(NAMED_AT_MOST) {
        0 => saying(lang, "hold.broke", &what),
        1 => saying(lang, "hold.broke_one_more", &what),
        more => {
            let count = more.to_string();
            lang.t_with("hold.broke_more", &[("what", &what), ("count", &count)])
        }
    }
}

/// What is held, by the step the model asked for.
pub fn what(lang: &Catalogue, document: &PartDocument, held: Hold) -> String {
    let step = match held {
        Hold::Step(step) => step,
        Hold::WholePart => return lang.t("hold.whole_part"),
    };
    match named(document, step) {
        Named::Sketch(number) => ranked(lang, "hold.sketch", number),
        Named::Extrusion(rank) => ranked(lang, "hold.extrusion", rank),
        Named::Revolution(rank) => ranked(lang, "hold.revolution", rank),
        Named::Section(rank) => ranked(lang, "hold.section", rank),
        Named::Line(line) => ranked(lang, "hold.step", line),
    }
}

/// The name on the step's row, or on its line when it has no row.
pub(super) fn in_the_tree(lang: &Catalogue, document: &PartDocument, step: u32) -> String {
    match named(document, step) {
        Named::Sketch(number) => sketch::numbered(lang, number),
        Named::Extrusion(rank) => ranked(lang, "part_tree.extrusion", rank),
        Named::Revolution(rank) => ranked(lang, "part_tree.revolution", rank),
        Named::Section(rank) => ranked(lang, "part_tree.section", rank),
        Named::Line(_) => document
            .raised_as(step)
            .map(|operation| history::label(lang, document.variables(), operation))
            .unwrap_or_default(),
    }
}

fn named(document: &PartDocument, step: u32) -> Named {
    let Some(position) = document.history.position_of(step) else {
        return Named::Line(0);
    };
    let through = &document.history.operations()[..=position];
    let rank = |is_one: fn(&Operation) -> bool| {
        let of_its_kind = through.iter().filter(|operation| is_one(operation));
        of_its_kind.count()
    };
    let is_a_volume = |operation: &Operation| {
        matches!(
            operation,
            Operation::Extrude { .. } | Operation::Revolve { .. }
        )
    };
    // One that was undone keeps its name.
    let undone = through.last();
    match document.raised_as(step).or(undone) {
        Some(Operation::CreateSketch { .. } | Operation::CreateSketchOnSection { .. }) => {
            let is_a_sketch =
                |operation: &Operation| StepKind::opened_by(operation) == Some(StepKind::Sketch);
            Named::Sketch(sketch::number(document, rank(is_a_sketch) - 1))
        }
        Some(Operation::Extrude { .. }) => Named::Extrusion(rank(is_a_volume)),
        Some(Operation::Revolve { .. }) => Named::Revolution(rank(is_a_volume)),
        Some(Operation::SaveSection(_)) => Named::Section(rank(|operation| {
            matches!(operation, Operation::SaveSection(_))
        })),
        _ => Named::Line(document.history.line_after(position + 1)),
    }
}

fn saying(lang: &Catalogue, key: &str, what: &str) -> String {
    lang.t_with(key, &[("what", what)])
}

fn ranked(lang: &Catalogue, key: &str, rank: impl ToString) -> String {
    lang.t_with(key, &[("rank", &rank.to_string())])
}
