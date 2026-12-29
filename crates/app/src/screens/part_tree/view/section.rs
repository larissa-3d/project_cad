//! The rows of the sections kept, and the question asked before deleting one.

use super::{Asked, worn};
use crate::lang::Catalogue;
use crate::screens::part_tree::state::{Kept, TreeAction};
use crate::ui::question::{Question, ask};
use crate::ui::tree_row::{Eye, TreeRow, tree_row};
use crate::wording::part_tree as said;

/// One kept section: a click on its eye shuts it by hand or opens it, a click
/// on it opens it by hand, a double-click reopens it, and its menu deletes it.
pub(super) fn section(ui: &mut egui::Ui, kept: &Kept, asked: &mut Asked<'_>, lang: &Catalogue) {
    let badge = kept.badge.map(|found| said::badge(lang, found));
    let eye = said::section_eye(lang, kept.shown);
    let mark = asked.mark(lang, kept.step, None);
    let row = TreeRow {
        name: &kept.name,
        selected: asked.viewport.kept_sections.is_on(kept.id),
        badge: badge
            .as_deref()
            .zip(kept.badge.map(|found| worn(asked, found))),
        eye: Some(Eye::Open(kept.shown, &eye)),
        mark: mark.as_deref(),
        ..TreeRow::default()
    };
    let touched = tree_row(ui, row);
    asked.ended(ui);
    if touched.row.double_clicked() {
        asked.action = TreeAction::EditSection(kept.id);
    } else if touched.eye {
        asked.action = TreeAction::ToggleSection(kept.id);
    } else if touched.row.clicked() {
        asked.action = TreeAction::SwitchSectionOn(kept.id);
    }
    touched.row.context_menu(|ui| {
        if ui.button(lang.t("part_tree.delete")).clicked() {
            asked.action = TreeAction::DeleteSection(kept.id);
            ui.close();
        }
    });
}

/// The question asked before deleting a section a drawing stands on.
pub fn section_delete_confirm(ui: &egui::Ui, lang: &Catalogue) -> Option<bool> {
    let question = Question {
        title: lang.t("part_tree.delete_section_title"),
        body: lang.t("part_tree.delete_section_body"),
        yes: lang.t("part_tree.delete"),
        no: lang.t("part_tree.delete_section_cancel"),
    };
    ask(ui, "section_delete_confirm", &question)
}
