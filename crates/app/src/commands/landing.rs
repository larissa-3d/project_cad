use larissa_part::PartDocument;

use super::clamp_editor_to_document;
use crate::screens::OpenPart;

/// Puts on the screen the part a model's command made of the one shown, as
/// going back in the history does, and leaves the view where it is. The user is
/// in the middle of nothing.
pub(crate) fn land(part: &mut OpenPart, made: PartDocument) {
    let OpenPart {
        doc,
        autosave,
        viewport,
        editor,
        extrusion,
        blend,
        ..
    } = part;
    // Numbers only go back when the history was compacted.
    let is_numbered_anew = made.history.next_number() < doc.history.next_number();
    *doc = made;
    clamp_editor_to_document(editor, doc);
    extrusion.history_moved();
    blend.history_moved();
    match is_numbered_anew {
        true => viewport.forget_the_numbers(),
        false => viewport.light_out(),
    }
    viewport.part_measure = Default::default();
    if doc.body().is_empty() {
        viewport.close_section();
    }
    autosave.touched();
}
