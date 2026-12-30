//! The panels beside a part: what it is made of and what was done to it, and
//! the variables its sizes are written from.

use larissa_part::PartDocument;

use crate::commands;
use crate::screens::blend::BlendState;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::interruption::GoingBack;
use crate::screens::part_tree::TreeAction;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::variables::VariablesPanel;
use crate::screens::viewport::ViewportState;
use crate::screens::viewport::reopen_pattern;
use crate::screens::{self, SketchContext};

/// What the panels keep between frames: which of them are open, and what the
/// panel of variables is part-way through.
pub(crate) struct Beside<'a> {
    pub ribbon: &'a mut Ribbon,
    pub variables: &'a mut VariablesPanel,
    pub blend: &'a mut BlendState,
}

/// Draws the panels the ribbon has open beside the part, and carries out what
/// was asked in them, and what an alert's button asked of the tree. Returns
/// true when the part was changed.
pub(crate) fn beside_the_part(
    ui: &mut egui::Ui,
    context: &mut SketchContext<'_>,
    viewport: &mut ViewportState,
    Beside {
        ribbon,
        variables,
        blend,
    }: Beside<'_>,
    alerted: TreeAction,
) -> bool {
    let mut changed = answer_the_tree(alerted, context, blend, viewport, ribbon);
    let mut least = 0.0;
    changed |= commands::ask_what_rests_on_a_task(ui, context, ribbon, viewport, blend);
    viewport.blocks.keep_up_with(context.document);
    if ribbon.part_tree_open {
        let unfolded = ribbon.history_unfolded;
        let (doc, editor, lang) = (&*context.document, &mut *context.editor, context.lang);
        let (action, hovered, needed) =
            screens::part_tree::panel(ui, doc, editor, viewport, unfolded, lang);
        least = needed;
        screens::part_tree::state::hover(doc, editor, viewport, hovered);
        changed |= answer_the_tree(action, context, blend, viewport, ribbon);
        if let TreeAction::EditPattern { number, .. } = action {
            reopen_pattern(context, number);
        }
    }
    let (doc, editor, lang) = (&mut *context.document, &mut *context.editor, context.lang);
    if !ribbon.part_tree_open {
        screens::part_tree::state::hover(doc, editor, viewport, None);
        viewport.light_out();
    }
    if let Some(section) = ribbon.section_delete_confirm
        && let Some(confirmed) = screens::part_tree::view::section_delete_confirm(ui, lang)
    {
        ribbon.section_delete_confirm = None;
        if confirmed {
            changed |= delete_section(doc, section);
        }
    }

    let mut beside_ends = None;
    if ribbon.variables_open {
        let asked = screens::variables::run(variables, ui, doc, lang);
        beside_ends = Some(asked.ends);
        if asked.changed {
            // The part was built again from the new sizes, so what a tool was
            // half-way through may stand on geometry that has moved.
            commands::clamp_editor_to_document(editor, doc);
            changed = true;
        }
        let named = asked.named;
        if !named.is_empty() {
            let now = ui.input(|input| input.time);
            let faces = named
                .steps
                .iter()
                .flat_map(|step| doc.faces_made_by(*step))
                .collect();
            viewport.blink(named.values, faces, now);
            variables.blink(named.variables, now);
        }
    }
    if !(ribbon.part_tree_open && ribbon.history_unfolded) {
        viewport.blocks.out_of_sight();
    }
    if !ribbon.part_tree_open {
        least = screens::part_tree::view::closed(ui, beside_ends);
    }
    let least = least + ribbon.short_of_the_tallest_tab;
    screens::part_tree::view::hold_the_window(ui.ctx(), least);
    if viewport
        .kept_sections
        .keep_up_with(doc, editor.active_sketch())
    {
        ui.ctx().request_repaint();
    }
    changed
}

/// Carries out what was asked of the tree, from its panel or from an alert's
/// buttons. Returns true when the part was changed.
pub(crate) fn answer_the_tree(
    action: TreeAction,
    part: &mut SketchContext<'_>,
    blend: &mut BlendState,
    viewport: &mut ViewportState,
    ribbon: &mut Ribbon,
) -> bool {
    let going = match action {
        TreeAction::TakeBack(task) => GoingBack::TakeBack(task),
        TreeAction::PutBack(task) => GoingBack::PutBack(task),
        _ => {
            let SketchContext {
                document,
                editor,
                extrusion,
                ..
            } = part;
            return carry_out(action, document, editor, extrusion, blend, viewport, ribbon);
        }
    };
    commands::move_a_task(going, part, ribbon, viewport, blend)
}

/// The same but for a model's task, whose refusal has to be said. What a model
/// holds is not opened.
pub(crate) fn carry_out(
    action: TreeAction,
    doc: &mut PartDocument,
    editor: &mut SketchEditor,
    extrusion: &mut ExtrusionState,
    blend: &mut BlendState,
    viewport: &mut ViewportState,
    ribbon: &mut Ribbon,
) -> bool {
    if step_opened_by(doc, action).is_some_and(|step| !doc.may_be_opened(step)) {
        return false;
    }
    let mut changed = false;
    // What « Montrer » marks is seen on its row of the Part panel, and a panel
    // shut puts the mark out.
    ribbon.part_tree_open |= matches!(
        action,
        TreeAction::MarkSketch(_) | TreeAction::MarkVolume(_) | TreeAction::SwitchSectionOn(_)
    );
    match action {
        TreeAction::EditSketch(sketch) => enter_sketch(doc, editor, viewport, sketch),
        TreeAction::EditPattern { sketch, .. } => {
            if editor.active_sketch() != Some(sketch) {
                enter_sketch(doc, editor, viewport, sketch);
            }
        }
        TreeAction::MarkSketch(sketch) => viewport.mark_sketch(sketch),
        TreeAction::MarkVolume(step) => viewport.mark_volume(step),
        TreeAction::EditExtrusion(step) => {
            if let Some(reopened) = ExtrusionState::reopened(doc, step) {
                editor.close();
                *extrusion = reopened;
                ribbon.tab = 1;
            }
        }
        TreeAction::EditBlend(step) => {
            if let Some(reopened) = BlendState::reopened(doc, step) {
                editor.close();
                extrusion.set_aside();
                *blend = reopened;
                ribbon.tab = 1;
            }
        }
        TreeAction::ToggleEye(sketch) => viewport.toggle_eye(doc, sketch),
        TreeAction::Select { what, adding } => {
            screens::part_tree::state::take(editor, what, adding);
        }
        TreeAction::Light(row) => viewport.light(row),
        TreeAction::NextVolumeMode(step) => {
            viewport.next_volume_mode(doc, step);
        }
        TreeAction::MakeAllOpaque => viewport.make_all_opaque(),
        TreeAction::ToggleSection(section) => {
            viewport.kept_sections.clicked(doc, section);
            changed = !doc.was_held_off();
        }
        TreeAction::SwitchSectionOn(section) => {
            if !viewport.kept_sections.is_on(section) {
                doc.open_section_by_hand(section);
                changed = !doc.was_held_off();
            }
        }
        TreeAction::EditSection(section) => {
            if let Some(kept) = doc.sections().iter().find(|kept| kept.id == section) {
                viewport.reopen_section(kept);
            }
        }
        TreeAction::DeleteSection(section) => match doc.is_stood_on(section) {
            true => ribbon.section_delete_confirm = Some(section),
            false => changed |= delete_section(doc, section),
        },
        TreeAction::ToggleHistory => {
            ribbon.history_unfolded = !ribbon.history_unfolded;
        }
        TreeAction::RewindTo(step) => {
            viewport.blocks.let_go();
            doc.stand_after(step);
            if ribbon.asks_to_interrupt(doc, GoingBack::RewindTo(step)) {
                return false;
            }
            viewport.light_out();
            commands::clamp_editor_to_document(editor, doc);
            extrusion.history_moved();
            blend.history_moved();
            changed = true;
        }
        TreeAction::ClickBlock(task) => viewport.blocks.click(doc, task),
        TreeAction::Keep { task, line } => viewport.blocks.tick(doc, task, line),
        TreeAction::ReadTo(rank, boxes) => viewport.read_to(rank, boxes),
        TreeAction::ReadPrevious(boxes) => viewport.read_previous(boxes),
        TreeAction::ReadNext(boxes) => viewport.read_next(boxes),
        TreeAction::TakeBack(_) | TreeAction::PutBack(_) | TreeAction::None => {}
    }
    changed
}

/// The step an action opens to change it, or changes, by the number of the
/// operation that opened it.
fn step_opened_by(doc: &PartDocument, action: TreeAction) -> Option<u32> {
    match action {
        TreeAction::EditSketch(sketch) | TreeAction::EditPattern { sketch, .. } => {
            doc.step_of_sketch(sketch)
        }
        TreeAction::EditExtrusion(step) | TreeAction::EditBlend(step) => {
            doc.history.number_at(step)
        }
        TreeAction::ToggleSection(section)
        | TreeAction::SwitchSectionOn(section)
        | TreeAction::EditSection(section)
        | TreeAction::DeleteSection(section) => doc.step_of_section(section),
        _ => None,
    }
}

fn enter_sketch(
    doc: &PartDocument,
    editor: &mut SketchEditor,
    viewport: &mut ViewportState,
    sketch: usize,
) {
    if let Some(plane) = doc.sketches().get(sketch).map(|s| s.plane) {
        viewport.light_out();
        editor.begin_editing(sketch, plane);
        let (center, radius) = commands::sketch_framing(doc, Some(sketch), plane);
        viewport.look_at_plane(plane, center, radius);
    }
}

fn delete_section(doc: &mut PartDocument, section: usize) -> bool {
    doc.apply(larissa_part::Operation::DeleteSection { section });
    !doc.was_held_off()
}
