use larissa_sketch::{Element, LaidPattern, Preview, Repeats, Sketch};

use crate::screens::sketch::{CopyTarget, SketchEditor, Tool};

use super::{filled, turned};

/// What a tool that lays copies would leave, shown before it is laid.
///
/// Nothing until the panel holds what to copy and where, and the values are
/// typed: a pattern with no step has no copies to show.
pub(crate) fn previewed(sketch: &Sketch, editor: &SketchEditor, scale: f64) -> Option<Preview> {
    let panel = editor.copy_panel()?;
    let held = panel.elements();
    if held.is_empty() {
        return None;
    }

    match (editor.tool, panel.target()?) {
        (Tool::Mirror, CopyTarget::Axis(axis)) => sketch.preview(|trial| trial.mirror(held, axis)),
        (Tool::CircularPattern, CopyTarget::Centre(centre)) => {
            let (degrees, count) = turned(editor.live.locked())?;
            let degrees = panel.rotation().step(degrees);
            sketch.preview(|trial| trial.pattern_around(held, centre, degrees, count))
        }
        (Tool::RectangularPattern, CopyTarget::Axis(direction)) => {
            let live = &editor.live;
            let (along, across) =
                filled([live.typed(0), live.typed(1), live.typed(2), live.typed(3)])?;
            let in_units = |run: Repeats| Repeats {
                step: run.step / scale,
                count: run.count,
            };
            sketch.preview(|trial| {
                trial.pattern_along(held, direction, in_units(along), in_units(across))
            })
        }
        _ => None,
    }
}

/// What a circular pattern already laid would leave once its panel's values
/// are laid over it: every copy dashed, those it keeps and those it adds. The
/// pattern as it stands when the values lay nothing.
pub(crate) fn previewed_again(
    sketch: &Sketch,
    editor: &SketchEditor,
    laid: &LaidPattern,
) -> Option<Preview> {
    let panel = editor.copy_panel()?;
    let as_it_stands = || Preview {
        sketch: sketch.clone(),
        laid: drawn_copies(sketch, laid),
        cuts: Vec::new(),
    };
    let (Some(CopyTarget::Centre(centre)), Some((degrees, count))) =
        (panel.target(), turned(editor.live.locked()))
    else {
        return Some(as_it_stands());
    };
    if panel.elements().is_empty() {
        return Some(as_it_stands());
    }
    let degrees = panel.rotation().step(degrees);
    let mut trial = sketch.clone();
    let Some(changed) = trial.change_pattern(laid, panel.elements(), centre, degrees, count) else {
        return Some(as_it_stands());
    };
    Some(Preview {
        laid: drawn_copies(&trial, &changed.laid),
        sketch: trial,
        cuts: Vec::new(),
    })
}

fn drawn_copies(sketch: &Sketch, laid: &LaidPattern) -> Vec<Element> {
    laid.copies()
        .filter(|copy| sketch.is_drawn(*copy))
        .collect()
}

#[cfg(test)]
mod tests;
