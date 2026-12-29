use larissa_part::PartDocument;

use super::clamp_editor_to_document;
use crate::screens::OpenPart;
use crate::screens::blend::BlendState;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::viewport::ViewportState;

/// Puts on the screen the part a model's command made of the one shown, as
/// going back in the history does, and leaves the view where it is and what the
/// models hold held. The user is in the middle of nothing.
pub(crate) fn land(part: &mut OpenPart, mut made: PartDocument) {
    let OpenPart {
        doc,
        autosave,
        viewport,
        editor,
        extrusion,
        blend,
        ..
    } = part;
    made.take_holds_of(doc);
    *doc = made;
    clamp_editor_to_document(editor, doc);
    follow_the_history(doc, viewport, extrusion, blend);
    viewport.part_measure = Default::default();
    autosave.touched();
}

/// Lets go of what was about the part as it stood, once its history is no longer
/// where it was, whoever moved it.
pub(crate) fn follow_the_history(
    doc: &PartDocument,
    viewport: &mut ViewportState,
    extrusion: &mut ExtrusionState,
    blend: &mut BlendState,
) {
    extrusion.history_moved();
    blend.history_moved();
    viewport.light_out();
    if doc.body().is_empty() {
        viewport.close_section();
    }
}
