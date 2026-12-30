//! A question asked in a modal, answered by one of its buttons, a choice
//! to make before answering when it has one.

use crate::ui::segmented::{Segment, segmented};

/// What the question says, and the two answers it offers.
pub struct Question {
    pub title: String,
    pub body: String,
    pub yes: String,
    pub no: String,
}

/// `Some(true)` once answered yes, `Some(false)` once answered no or backed out
/// of — the backdrop or Escape — and `None` while nothing is decided.
pub fn ask(ui: &egui::Ui, id: &str, question: &Question) -> Option<bool> {
    asked(ui, id, question, |_| {})
}

/// The same with as many answers as there are, the last being to back out: which
/// one was given, and `None` while nothing is decided.
pub fn ask_among(
    ui: &egui::Ui,
    id: &str,
    title: &str,
    body: &str,
    answers: &[&str],
) -> Option<usize> {
    modal(ui, id, [title, body], |_| {}, answers)
}

/// [`ask`], with `choices` side by side between what it says and its
/// answers, the one at `chosen` standing chosen and a click moving it there.
pub fn ask_choosing(
    ui: &egui::Ui,
    id: &str,
    question: &Question,
    choices: &[&str],
    chosen: &mut usize,
) -> Option<bool> {
    asked(ui, id, question, |ui| {
        let segments: Vec<Segment<'_>> = choices
            .iter()
            .map(|&label| Segment {
                label,
                enabled: true,
                tag: None,
            })
            .collect();
        if let Some(at) = segmented(ui, &segments, *chosen) {
            *chosen = at;
        }
        ui.add_space(8.0);
    })
}

fn asked(
    ui: &egui::Ui,
    id: &str,
    question: &Question,
    before_the_answers: impl FnOnce(&mut egui::Ui),
) -> Option<bool> {
    let said = [question.title.as_str(), &question.body];
    let answers = [question.yes.as_str(), &question.no];
    modal(ui, id, said, before_the_answers, &answers).map(|answer| answer == 0)
}

fn modal(
    ui: &egui::Ui,
    id: &str,
    [title, body]: [&str; 2],
    before_the_answers: impl FnOnce(&mut egui::Ui),
    answers: &[&str],
) -> Option<usize> {
    let mut given = None;
    let modal = egui::Modal::new(egui::Id::new(id)).show(ui.ctx(), |ui| {
        ui.heading(title);
        ui.label(body);
        ui.add_space(8.0);
        before_the_answers(ui);
        ui.horizontal(|ui| {
            for (rank, answer) in answers.iter().enumerate() {
                if ui.button(*answer).clicked() {
                    given = Some(rank);
                }
            }
        });
    });
    if given.is_none() && modal.should_close() {
        given = answers.len().checked_sub(1);
    }
    given
}
