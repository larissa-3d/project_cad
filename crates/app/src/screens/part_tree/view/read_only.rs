//! The rows that only read: the body an import gave, and the variables, which
//! are edited in a panel of their own.

use super::Asked;
use crate::lang::Catalogue;
use crate::screens::part_tree::state::Variable;
use crate::ui::icon;
use crate::ui::theme::tokens;
use crate::ui::tree_row::{TreeRow, tree_note, tree_row};

/// The body the part was made from, by its first step: no eye, as it is always
/// drawn.
pub(super) fn import(
    ui: &mut egui::Ui,
    name: &str,
    mark: Option<&str>,
    asked: &mut Asked<'_>,
    lang: &Catalogue,
) {
    let mark = asked.mark(lang, 0, mark);
    let row = TreeRow {
        name,
        icon: Some((icon::PART, tokens::TEXT_QUIET)),
        mark: mark.as_deref(),
        ..TreeRow::default()
    };
    tree_row(ui, row);
    asked.ended(ui);
}

/// The name in the variable colour, the value on the right.
pub(super) fn variables(
    ui: &mut egui::Ui,
    variables: &[Variable],
    asked: &mut Asked<'_>,
    lang: &Catalogue,
) {
    if variables.is_empty() {
        tree_note(ui, 0, &lang.t("part_tree.no_variables"));
        asked.ended(ui);
    }
    let live = asked.document.variables().live();
    let held = live.map(|(id, _)| asked.kept.holds_variable(id));
    let kept = lang.t("hold.mark");
    for (variable, is_held) in variables.iter().zip(held.collect::<Vec<_>>()) {
        tree_row(
            ui,
            TreeRow {
                name: &variable.name,
                ink: Some(tokens::VARIABLE_TEXT),
                inert: true,
                value: Some(&variable.value),
                mark: is_held.then_some(kept.as_str()),
                ..TreeRow::default()
            },
        );
        asked.ended(ui);
    }
}
