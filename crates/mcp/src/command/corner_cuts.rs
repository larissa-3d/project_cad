//! Fillets and chamfers changed once they are laid.

use larissa_part::history::CutChange;
use larissa_part::{Files, Operation};
use larissa_sketch::{Corner, CornerCutId, Selection, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use super::corners::{fits, followed};
use super::erasing::taken_away;
use crate::cut_values::{CutKind, CutValues};
use crate::measures::Size;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Changes a fillet or a chamfer already laid. Either its values, which every cut laid by the same command takes with it: radius for a fillet, and for a chamfer those it was laid with, distance, or first_distance and second_distance, or along and angle. Or construction, for that one cut. The answer names the cuts that changed. To turn a fillet into a chamfer or a chamfer into another kind, cut the corner again.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeCornerCut {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the cut, such as "cut 1", as describe_sketch lists it.
    cut: String,
    /// The new radius of a fillet, in millimetres.
    radius: Option<Size>,
    /// The new distance of an equal chamfer, in millimetres.
    distance: Option<Size>,
    /// The new distance along the first side, in millimetres.
    first_distance: Option<Size>,
    /// The new distance along the other side, in millimetres.
    second_distance: Option<Size>,
    /// The new distance along the first side of a chamfer laid by its angle, in millimetres.
    along: Option<Size>,
    /// The new angle between the first side and the cut, in degrees.
    angle: Option<Size>,
    /// Whether the cut only helps to draw, its corner staying sharp in the areas.
    construction: Option<bool>,
}

impl Carried for ChangeCornerCut {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = document.sketches()[sketch].clone();
            let cut = names::corner_cut(&before, &self.cut)?;
            let laid = before.corner_cuts()[cut.0];
            let values = CutValues {
                radius: self.radius.as_ref(),
                distance: self.distance.as_ref(),
                first_distance: self.first_distance.as_ref(),
                second_distance: self.second_distance.as_ref(),
                along: self.along.as_ref(),
                angle: self.angle.as_ref(),
            };
            let (change, changed) = match (values.are_none(), self.construction) {
                (true, None) | (false, Some(_)) => return Err(Refusal::ValuesOrConstruction),
                (true, Some(construction)) if construction == laid.construction => {
                    return Err(Refusal::ConstructionAlready {
                        cut: self.cut,
                        construction,
                    });
                }
                (true, Some(construction)) => (
                    CutChange::Construction {
                        sketch,
                        cut,
                        construction,
                    },
                    vec![cut],
                ),
                (false, None) => {
                    let asked = values.read(document)?;
                    if !asked.shape.is_of_the_kind_of(laid.shape) {
                        return Err(Refusal::OtherCut {
                            cut: self.cut,
                            kind: laid.shape.into(),
                        });
                    }
                    let group = before.cuts_grouped_with(cut);
                    let corners: Vec<Corner> = group
                        .iter()
                        .filter_map(|cut| before.corner_named(*cut))
                        .collect();
                    fits(document, &before, &corners, asked.shape)?;
                    let value = asked.written;
                    (CutChange::Reshape { sketch, cut, value }, group)
                }
            };
            followed(attempt.apply(Operation::CutChange(change))?)?;
            let after = &attempt.document().sketches()[sketch];
            if changed
                .iter()
                .all(|cut| stands_as(&before, *cut) == stands_as(after, *cut))
            {
                return Err(Refusal::CutAlreadySo(self.cut));
            }
            let changed: Vec<String> = changed.into_iter().map(names::of_cut).collect();
            Ok(Report::answering(json!({ "changed": changed })))
        })
    }
}

fn stands_as(sketch: &Sketch, cut: CornerCutId) -> impl PartialEq + use<> {
    (sketch.corner_cuts()[cut.0], sketch.cut_written(cut))
}

/// Takes fillets and chamfers off, in one step: their corners are sharp again. The cuts laid with them stay.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveCornerCuts {
    /// The number of the sketch.
    sketch: u32,
    /// The names of the cuts to take off, such as "cut 1".
    cuts: Vec<String>,
}

impl Carried for RemoveCornerCuts {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let read =
                |drawing: &Sketch, name: &str| names::corner_cut(drawing, name).map(Selection::Cut);
            let (removed, notes) = taken_away(attempt, self.sketch, &self.cuts, read)?;
            let mut report = Report::answering(json!({ "removed": removed }));
            report.notes = notes;
            Ok(report)
        })
    }
}

/// Makes a chamfer measure from its other side: its two distances trade sides, or its distance and its angle are read from the other one. An equal chamfer and a fillet read both sides alike, and have none to swap.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SwapChamferSides {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the chamfer, such as "cut 1".
    cut: String,
}

impl Carried for SwapChamferSides {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let drawing = &attempt.document().sketches()[sketch];
            let cut = names::corner_cut(drawing, &self.cut)?;
            let shape = drawing.corner_cuts()[cut.0].shape;
            if !shape.measures_from_a_side() {
                return Err(Refusal::NoSideToSwap {
                    cut: self.cut,
                    kind: CutKind::from(shape),
                });
            }
            let swap = Operation::CutChange(CutChange::SwapSides { sketch, cut });
            followed(attempt.apply(swap)?)?;
            Ok(Report::answering(json!({ "swapped": names::of_cut(cut) })))
        })
    }
}
