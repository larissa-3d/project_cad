//! A circular pattern laid already, taken up again in its panel.

use larissa_part::history::PatternChange;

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
    let elements = elements
        .into_iter()
        .filter(|element| sketch.is_drawn(*element))
        .collect();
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
    say_what_is_asked(context);
}
