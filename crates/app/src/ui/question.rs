//! A question asked in a modal, answered by one of two buttons, a choice to
//! make before answering when it has one.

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
    let mut decision = None;
    let modal = egui::Modal::new(egui::Id::new(id)).show(ui.ctx(), |ui| {
        ui.heading(&question.title);
        ui.label(&question.body);
        ui.add_space(8.0);
        before_the_answers(ui);
        ui.horizontal(|ui| {
            if ui.button(&question.yes).clicked() {
                decision = Some(true);
            }
            if ui.button(&question.no).clicked() {
                decision = Some(false);
            }
        });
    });
    if decision.is_none() && modal.should_close() {
        decision = Some(false);
    }
    decision
}
