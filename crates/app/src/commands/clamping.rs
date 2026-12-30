use larissa_part::PartDocument;

use crate::screens::sketch::SketchEditor;

/// After the history moves, the sketch being edited may no longer exist. The
/// editor has to let go of it rather than point at nothing.
pub(crate) fn clamp_editor_to_document(editor: &mut SketchEditor, doc: &PartDocument) {
    editor.reset_pending();

    let Some(index) = editor.active_sketch() else {
        return;
    };
    match doc.sketches().get(index).filter(|_| doc.has_sketch(index)) {
        Some(sketch) => editor.plane = Some(sketch.plane),
        None => editor.close(),
    }
}
