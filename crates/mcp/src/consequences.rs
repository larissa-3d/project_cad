//! What a command did beyond what it drew: the scale it gave the part, the
//! later steps it left standing on nothing, and the corner cuts it left no
//! room for.

use larissa_part::{Broken, PartDocument};
use larissa_sketch::{CornerCutId, Sketch};

use crate::names;
use crate::report::Note;

pub(crate) fn between(before: &PartDocument, after: &PartDocument) -> Vec<Note> {
    let scale = (after.has_scale() && !before.has_scale()).then(|| Note::ScaleDefined {
        millimeters_per_unit: after.scale(),
    });
    let broken = after
        .broken_since(before)
        .into_iter()
        .map(|broken| said(after, broken));
    let declined = (0..after.history.applied())
        .filter_map(|at| after.history.number_at(at))
        .filter(|number| after.is_declined(*number) && !before.is_declined(*number))
        .map(|number| Note::StepNotBuilt {
            step: names::step(after, number),
        });
    let too_tight = (0..after.sketches().len())
        .flat_map(|sketch| {
            let was = before.sketches().get(sketch).map(unfit).unwrap_or_default();
            let mut now = unfit(&after.sketches()[sketch]);
            now.retain(|cut| !was.contains(cut));
            now.into_iter().map(move |cut| (sketch, cut))
        })
        .map(|(sketch, cut)| Note::CutDoesNotFit {
            sketch: names::sketch_number(after, sketch),
            cut: names::of_cut(cut),
        });
    scale
        .into_iter()
        .chain(broken)
        .chain(declined)
        .chain(too_tight)
        .collect()
}

/// The corner cuts a drawing holds and has no room to draw.
fn unfit(sketch: &Sketch) -> Vec<CornerCutId> {
    let drawn = sketch.drawn_cuts();
    sketch
        .live_corner_cuts()
        .map(|(id, _)| id)
        .filter(|id| !drawn.iter().any(|cut| cut.id == *id && cut.fits))
        .collect()
}

fn said(document: &PartDocument, broken: Broken) -> Note {
    match broken {
        Broken::Dimension { sketch, .. } => Note::DimensionBroken {
            sketch: names::sketch_number(document, sketch),
        },
        Broken::Operation(number) => Note::StepBroken {
            step: names::step(document, number),
        },
        Broken::Variable(variable) => Note::VariableBroken {
            name: document
                .variables()
                .get(variable)
                .map(|found| found.name().to_string())
                .unwrap_or_default(),
        },
        Broken::Renumbered {
            changed,
            followed_by,
        } => Note::StepRenumbered {
            step: names::step(document, changed),
            followed_by: names::step(document, followed_by),
        },
        Broken::Adrift(sketch) => Note::FaceLost {
            sketch: names::sketch_number(document, sketch),
        },
    }
}
