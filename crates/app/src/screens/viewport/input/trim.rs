//! What one click of the trim tool does.

use glam::DVec2;
use larissa_part::{Operation, trim_at};
use larissa_sketch::{Element, Going, Sketch};

use crate::screens::SketchContext;
use crate::screens::sketch::{SketchEditor, Tool};
use crate::wording::outcome;

/// One click of the trim tool: takes out the stretch of trait, of curve, of
/// round or of ellipse the click fell in, between the two points sitting on
/// either side of it.
pub(crate) fn trim(
    context: &mut SketchContext<'_>,
    index: usize,
    cursor: DVec2,
    snap: f64,
) -> bool {
    context.editor.message = Some(context.lang.t("sketch.click_a_stretch"));

    let Some(sketch) = context.document.sketches().get(index) else {
        return false;
    };
    let Some(cut) = cut_under(sketch, index, cursor, snap) else {
        return false;
    };

    let applied = context.document.apply(cut);
    if let Some(message) = outcome::message(context.lang, applied) {
        context.editor.message = Some(message);
    }
    true
}

/// Which cut the click is asking for.
///
/// The straight trait first, then the curve, then the round — the order
/// `Sketch::pick` and the constraint tool already read a click in. Where a
/// trait runs into a curve both are within reach of the same click, and a tool
/// that answered with whichever came out of the drawing first would cut a
/// different element depending on the order they were drawn in.
fn cut_under(sketch: &Sketch, index: usize, cursor: DVec2, snap: f64) -> Option<Operation> {
    let taken = |curve: Element| trim_at(sketch, index, curve, cursor);
    let segment = sketch.nearest_segment(cursor, snap).map(Element::Segment);
    let arc = || sketch.nearest_arc(cursor, snap).map(Element::Arc);
    let circle = || sketch.nearest_circle(cursor, snap).map(Element::Circle);
    let ellipse = || sketch.nearest_ellipse(cursor, snap).map(Element::Ellipse);
    segment
        .and_then(taken)
        .or_else(|| arc().and_then(taken))
        .or_else(|| circle().and_then(taken))
        .or_else(|| ellipse().and_then(taken))
}

/// What a click right now would take out of the drawing, read off the very
/// call that click commits.
///
/// Nothing when the trim is not the tool in hand, and nothing where a click
/// would do nothing: a preview of what would be refused is a preview that
/// lies.
pub(crate) fn previewed(
    sketch: &Sketch,
    editor: &SketchEditor,
    index: usize,
    cursor: DVec2,
    snap: f64,
) -> Option<Going> {
    if editor.tool != Tool::Trim {
        return None;
    }
    match cut_under(sketch, index, cursor, snap)? {
        Operation::Trim {
            segment, from, to, ..
        } => sketch.trim_takes(segment, from, to),
        Operation::TrimArc { arc, from, to, .. } => sketch.arc_trim_takes(arc, from, to),
        Operation::TrimCircle {
            circle, between, ..
        } => sketch.circle_trim_takes(circle, between),
        Operation::TrimEllipse {
            ellipse, between, ..
        } => sketch.ellipse_trim_takes(ellipse, between),
        // `cut_under` lays no other kind of step, and a wildcard here is what
        // let the round slip through when trimming one landed.
        other => unreachable!("the trim tool asked for {other:?}"),
    }
}

#[cfg(test)]
mod tests;
