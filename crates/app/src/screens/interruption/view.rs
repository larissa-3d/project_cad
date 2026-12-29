use larissa_part::{Hold, PartDocument};

use crate::lang::Catalogue;
use crate::ui::question::{self, Question};
use crate::wording::hold;

/// `Some(true)` once the user interrupts the model that holds `held`,
/// `Some(false)` once they leave it, `None` while it is asked.
pub fn ask(ui: &egui::Ui, document: &PartDocument, held: Hold, lang: &Catalogue) -> Option<bool> {
    let question = Question {
        title: lang.t("hold.interrupt_title"),
        body: hold::interrupted(lang, document, held),
        yes: lang.t("hold.interrupt"),
        no: lang.t("hold.leave_it"),
    };
    question::ask(ui, "interrupt_the_model", &question)
}
