use larissa_part::PartDocument;

use super::{Answer, RestedOn};
use crate::lang::Catalogue;
use crate::ui::question;
use crate::wording::block;

/// The answer given, and `None` while it is asked.
pub fn ask(
    ui: &egui::Ui,
    document: &PartDocument,
    asked: &RestedOn,
    lang: &Catalogue,
) -> Option<Answer> {
    let answers = asked.answers();
    let labels: Vec<String> = answers.iter().map(|one| lang.t(key_of(*one))).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let title = block::rested_on(lang, document, &asked.resting);
    let body = lang.t("part_tree.block.rested_on_body");
    let given = question::ask_among(ui, "rested_on", &title, &body, &labels)?;
    answers.get(given).copied()
}

fn key_of(answer: Answer) -> &'static str {
    match answer {
        Answer::KeepWhatItNeeds => "part_tree.block.keep_what_it_rests_on",
        Answer::TakeBackAnyway => "part_tree.block.take_back_anyway",
        Answer::DoNothing => "part_tree.block.do_nothing",
    }
}
