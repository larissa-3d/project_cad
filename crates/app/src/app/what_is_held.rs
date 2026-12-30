//! What the models hold, against what the user does over one frame: the pills
//! that say it, the question asked before a model is interrupted, and the one
//! place where a gesture refused is said to be.

use larissa_part::Holder;
use larissa_prefs::Command;

use crate::models_at_work::ModelsAtWork;
use crate::panels::answer_the_tree;
use crate::screens::SketchContext;
use crate::screens::blend::BlendState;
use crate::screens::interruption::{self, GoingBack, Interruption};
use crate::screens::model_pill::Asks;
use crate::screens::part_tree::TreeAction;
use crate::screens::part_tree::state::About;
use crate::screens::ribbon::Ribbon;
use crate::screens::viewport::{ViewportState, cube_rect};
use crate::{commands, wording};

/// What of the open part a gesture reaches beside the document.
pub(super) struct Around<'a> {
    pub ribbon: &'a mut Ribbon,
    pub viewport: &'a mut ViewportState,
    pub blend: &'a mut BlendState,
}

/// Returns true when the part was changed. Called once every gesture of the
/// frame is made.
pub(super) fn settle(
    ui: &egui::Ui,
    models: &mut ModelsAtWork,
    view: egui::Rect,
    part: &mut SketchContext<'_>,
    mut around: Around<'_>,
) -> bool {
    let mut changed = false;
    let over = (view, cube_rect(view, &around.viewport.config));
    match models.show_the_pills(ui.ctx(), over, part.document, part.lang) {
        Some(Asks::TakeBack(by)) => take_back(models, by, part),
        Some(Asks::Show(step)) => changed |= show(step, part, &mut around),
        Some(Asks::Allow(number)) => models.allow_again(number, part.document),
        Some(Asks::Stop | Asks::LetGoOn | Asks::LetOneGoOn(_) | Asks::PutAside) | None => {}
    }
    if let Some(asked) = around.ribbon.interruption {
        changed |= answer(ui, models, asked, part, &mut around);
    }
    if let Some(held_off) = part.document.take_held_off() {
        let said = wording::hold::refused(part.lang, part.document, held_off);
        part.editor.message = Some(said);
        ui.ctx().request_repaint();
    }
    changed
}

/// What was said of the hold goes with it.
fn take_back(models: &mut ModelsAtWork, by: Holder, part: &mut SketchContext<'_>) {
    let hold = part.document.held_by(by);
    let said = hold.map(|hold| {
        let held_off = larissa_part::HeldOff { by, hold };
        wording::hold::refused(part.lang, part.document, held_off)
    });
    models.take_back(by, part.document);
    if part.editor.message == said {
        part.editor.message = None;
    }
}

/// Asks, and does what waited for the answer. With nothing left to interrupt,
/// the model having let go meanwhile, nothing is asked any more nor done.
fn answer(
    ui: &egui::Ui,
    models: &mut ModelsAtWork,
    Interruption { by, before }: Interruption,
    part: &mut SketchContext<'_>,
    around: &mut Around<'_>,
) -> bool {
    let answered = match part.document.held_by(by) {
        Some(held) => interruption::ask(ui, part.document, held, part.lang),
        None => Some(false),
    };
    let Some(is_interrupted) = answered else {
        return false;
    };
    around.ribbon.interruption = None;
    ui.ctx().request_repaint();
    if !is_interrupted {
        return false;
    }
    take_back(models, by, part);
    match before {
        GoingBack::By(command) => run(command, part, around),
        GoingBack::RewindTo(step) => ask_the_tree(TreeAction::RewindTo(step), part, around),
        GoingBack::TakeBack(task) => ask_the_tree(TreeAction::TakeBack(task), part, around),
        GoingBack::PutBack(task) => ask_the_tree(TreeAction::PutBack(task), part, around),
    }
}

/// Lights the row of a step, as the « Montrer » of an alert does; a chamfer or a
/// fillet has none, and its line is in the history.
fn show(step: u32, part: &mut SketchContext<'_>, around: &mut Around<'_>) -> bool {
    let action = match About::step(part.document, step) {
        Some(About::Sketch(sketch)) => TreeAction::MarkSketch(sketch),
        Some(About::Volume { step }) => TreeAction::MarkVolume(step),
        Some(About::Section(section)) => TreeAction::SwitchSectionOn(section),
        Some(About::Blend { .. } | About::Body) | None => {
            around.ribbon.part_tree_open = true;
            around.ribbon.history_unfolded = true;
            TreeAction::None
        }
    };
    ask_the_tree(action, part, around)
}

fn run(command: Command, part: &mut SketchContext<'_>, around: &mut Around<'_>) -> bool {
    let Around {
        ribbon,
        viewport,
        blend,
    } = around;
    commands::run(command, part, ribbon, viewport, blend)
}

fn ask_the_tree(action: TreeAction, part: &mut SketchContext<'_>, around: &mut Around<'_>) -> bool {
    let Around {
        ribbon,
        viewport,
        blend,
    } = around;
    answer_the_tree(action, part, blend, viewport, ribbon)
}
