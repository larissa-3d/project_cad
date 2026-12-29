//! What a command did beyond what it drew: the scale it gave the part, the
//! later steps and the sections it left standing on nothing, the blends it left
//! smaller than they were asked, the patterns it brought to a full turn, and
//! the corner cuts it left no room for.

use larissa_part::{Broken, PartDocument};
use larissa_sketch::{CornerCutId, Sketch};

use crate::names;
use crate::report::Note;
use crate::section_names;
use crate::steps;

pub(crate) fn between(before: &PartDocument, after: &PartDocument) -> Vec<Note> {
    let scale = (after.has_scale() && !before.has_scale()).then(|| Note::ScaleDefined {
        millimeters_per_unit: after.scale(),
    });
    let declined_now = |number: u32| after.is_declined(number) && !before.is_declined(number);
    let broken = after
        .broken_since(before)
        .into_iter()
        // One whose matter cannot be computed is said as that.
        .filter(|broken| !matches!(broken, Broken::Operation(number) if declined_now(*number)))
        .map(|broken| said(after, broken));
    let matter = (0..after.history.applied())
        .filter_map(|at| after.history.number_at(at))
        .flat_map(|number| {
            let step = steps::of(after, number);
            let declined = declined_now(number).then_some(Note::StepNotBuilt { step });
            let reduced = after
                .reduced_at(number)
                .filter(|now| before.reduced_at(number) != Some(*now))
                .map(|now| Note::BlendReduced {
                    step,
                    asked: now.asked,
                    taken: now.taken,
                });
            let unstable = after
                .unstable_at(number)
                .filter(|now| before.unstable_at(number) != Some(*now))
                .map(|now| Note::built_on_a_hair(step, now.degrees));
            let capped = after
                .capped_at(number)
                .filter(|now| before.capped_at(number) != Some(*now))
                .map(|now| Note::capped(step, now));
            [declined, reduced, unstable, capped].into_iter().flatten()
        });
    let was = before.sections();
    let lost = after
        .sections()
        .into_iter()
        .filter(|now| now.broken && was.iter().any(|kept| kept.id == now.id && !kept.broken))
        .map(|now| Note::SectionLost {
            section: section_names::number(now.id),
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
        .chain(lost)
        .chain(matter)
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
            step: steps::of(document, number),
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
            step: steps::of(document, changed),
            followed_by: steps::of(document, followed_by),
        },
        Broken::Adrift(sketch) => Note::FaceLost {
            sketch: names::sketch_number(document, sketch),
        },
    }
}
