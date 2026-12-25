//! A circular pattern laid already, taken up again in its panel.

use larissa_part::history::PatternChange;
use larissa_sketch::{Element, PointId, Sketch};

use crate::screens::SketchContext;
use crate::screens::sketch::Rotation;

use super::say_what_is_asked;

/// Opens the panel of the circular pattern laid by that operation, on the
/// values it has now: the originals still drawn, its centre, and the count
/// and the step as they were written — the angle read positive, the direction
/// carrying the sign. Nothing happens when the sketch being edited is not the
/// pattern's, or the pattern is no longer in effect.
pub(crate) fn reopen_pattern(context: &mut SketchContext<'_>, number: u32) {
    let Some(standing) = context.document.pattern_as_it_stands(number) else {
        return;
    };
    if context.editor.active_sketch() != Some(standing.sketch) {
        return;
    }
    let Some(sketch) = context.document.sketches().get(standing.sketch) else {
        return;
    };
    let PatternChange {
        elements,
        centre,
        degrees,
        count,
        ..
    } = standing;
    let elements = still_originals(sketch, elements);
    let (rotation, degrees) = Rotation::read_back(degrees);
    let variables = context.document.variables();
    let compact = |formula| variables.written(formula).replace(' ', "");
    let (count, degrees) = (compact(&count), compact(&degrees));
    let editor = &mut *context.editor;
    editor.open_pattern_panel(number, elements, centre, rotation, sketch);
    editor.live.open_on(&[None, None]);
    for (rank, text) in [count, degrees].into_iter().enumerate() {
        let field = editor.live.field(rank);
        field.text = text;
        field.take(variables);
    }
    editor.live.reopened = true;
    say_what_is_asked(context);
}

/// The elements of the pattern still drawn, without the ends a trait brought
/// in that is gone, unless a trait still drawn stands on them.
fn still_originals(sketch: &Sketch, elements: Vec<Element>) -> Vec<Element> {
    let ends_of = |element: &Element| match element {
        Element::Segment(side) => sketch
            .segments()
            .get(side.0)
            .map_or_else(Vec::new, |side| vec![side.start, side.end]),
        _ => Vec::new(),
    };
    let (drawn, gone): (Vec<Element>, Vec<Element>) = elements
        .into_iter()
        .partition(|element| sketch.is_drawn(*element));
    let held: Vec<PointId> = drawn.iter().flat_map(ends_of).collect();
    let left: Vec<PointId> = gone
        .iter()
        .flat_map(ends_of)
        .filter(|end| !held.contains(end))
        .collect();
    drawn
        .into_iter()
        .filter(|element| !matches!(element, Element::Point(end) if left.contains(end)))
        .collect()
}
