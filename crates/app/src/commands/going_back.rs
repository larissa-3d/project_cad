//! Going back over what was done, and forward again: the user's own work, or a
//! model's task, but for what of it is kept, taken back and put back whole.

use larissa_part::{NotMoved, PartDocument};
use larissa_prefs::Command;

use super::{clamp_editor_to_document, follow_the_history};
use crate::screens::SketchContext;
use crate::screens::blend::BlendState;
use crate::screens::interruption::GoingBack;
use crate::screens::part_tree::state::moved_by;
use crate::screens::rested_on::{self, Answer, RestedOn};
use crate::screens::ribbon::Ribbon;
use crate::screens::viewport::ViewportState;
use crate::wording;

/// An undo or a redo: of the block selected while something of it is left to
/// move, and otherwise of the user's own work. Returns true when the part
/// changed.
pub(super) fn go_back(
    command: Command,
    part: &mut SketchContext<'_>,
    ribbon: &mut Ribbon,
    viewport: &mut ViewportState,
    blend: &mut BlendState,
) -> bool {
    if let Some(going) = moved_by(
        command,
        viewport.blocks.selection(part.document),
        part.document,
    ) {
        return move_a_task(going, part, ribbon, viewport, blend);
    }
    let SketchContext {
        document: doc,
        editor,
        extrusion,
        ..
    } = part;
    let moved = ViewportState::about_to_move(doc, command);
    let changed = if command == Command::Undo {
        doc.undo()
    } else {
        doc.redo()
    };
    if ribbon.asks_to_interrupt(doc, GoingBack::By(command)) {
        return false;
    }
    if changed {
        // The next undo or redo goes on with the user's own, and not the block.
        viewport.blocks.let_go();
        clamp_editor_to_document(editor, doc);
        viewport.history_moved(doc, (command, moved), editor.active_sketch());
    }
    follow_the_history(doc, viewport, extrusion, blend);
    changed
}

/// Takes out of the part what of a model's task is not kept, or puts it back, or
/// says why not: a model that holds what it touches is asked about first, then what
/// is to become of what rests on it. Returns true when the part changed.
pub(crate) fn move_a_task(
    going: GoingBack,
    part: &mut SketchContext<'_>,
    ribbon: &mut Ribbon,
    viewport: &mut ViewportState,
    blend: &mut BlendState,
) -> bool {
    let doc = &mut *part.document;
    let (task, moved) = match going {
        GoingBack::TakeBack(task) => {
            let rest = doc.rest_of(task, &viewport.blocks.ticked(task));
            (task, doc.take_back(&rest))
        }
        GoingBack::PutBack(task) => (task, puts_back(doc, task)),
        GoingBack::By(_) | GoingBack::RewindTo(_) => return false,
    };
    if let Err(NotMoved::RestedOn(resting)) = &moved {
        let ticked = viewport.blocks.ticked(task);
        ribbon.rested_on = Some(RestedOn::of(doc, task, ticked, resting.clone()));
    }
    follow_the_task(going, moved, part, ribbon, viewport, blend)
}

/// Asks what is to become of what rests on a task about to go, and does it.
/// Returns true when the part changed.
pub(crate) fn ask_what_rests_on_a_task(
    ui: &egui::Ui,
    part: &mut SketchContext<'_>,
    ribbon: &mut Ribbon,
    viewport: &mut ViewportState,
    blend: &mut BlendState,
) -> bool {
    let asked = ribbon.rested_on.take();
    let Some(asked) = asked.and_then(|asked| asked.followed(part.document)) else {
        return false;
    };
    let Some(answer) = rested_on::ask(ui, part.document, &asked, part.lang) else {
        ribbon.rested_on = Some(asked);
        return false;
    };
    ui.ctx().request_repaint();
    if answer == Answer::DoNothing {
        return false;
    }
    let going = asked.going(part.document, answer);
    let moved = part.document.take_back_all_the_same(&going);
    let going = GoingBack::TakeBack(asked.task);
    follow_the_task(going, moved, part, ribbon, viewport, blend)
}

fn puts_back(doc: &mut PartDocument, task: u32) -> Result<(), NotMoved> {
    let task = doc.history.task(task).ok_or(NotMoved::Nothing)?;
    let operations = task.operations.iter().copied().collect();
    doc.put_back(&operations)
}

fn follow_the_task(
    going: GoingBack,
    moved: Result<(), NotMoved>,
    part: &mut SketchContext<'_>,
    ribbon: &mut Ribbon,
    viewport: &mut ViewportState,
    blend: &mut BlendState,
) -> bool {
    let SketchContext {
        document: doc,
        editor,
        extrusion,
        lang,
    } = part;
    editor.message = None;
    match moved {
        Ok(()) => {
            if let GoingBack::TakeBack(task) = going {
                viewport.blocks.taken_back(doc, task);
            }
            clamp_editor_to_document(editor, doc);
            follow_the_history(doc, viewport, extrusion, blend);
            true
        }
        Err(refused) => {
            if !ribbon.asks_to_interrupt(doc, going) {
                editor.message = wording::block::not_moved(lang, &refused);
            }
            false
        }
    }
}
