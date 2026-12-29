//! Curves cut where the drawing meets them: a stretch taken out, or a point
//! dropped at a crossing.

use larissa_part::{Files, Operation, Outcome, trim_at};
use larissa_sketch::{Crossing, Element, PointId, RulePick, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::gone;
use crate::measures::to_units;
use crate::names;
use crate::place::{NAMED_AND_NEAR, Spot};
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// Takes out of a line, an arc, a circle or an ellipse the stretch a place falls in, between the points sitting on either side of it: ends, and points held on it or drawn on it. A curve with no point on it goes whole. Curves that merely cross it do not stop the stretch: split the crossing or draw a point there first. What is left of a line or an arc has new names, and what is left of a circle is an arc: describe the sketch again before naming them. A note `also_lost` counts the rules and dimensions that nothing left could carry.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Trim {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the curve, such as "line 1", "arc 1", "circle 1" or "ellipse 1".
    of: String,
    /// A place on the curve, within a hundredth of a millimetre of it, inside the stretch to take out.
    at: Spot,
}

impl Carried for Trim {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = document.sketches()[sketch].clone();
            let curve = trimmable(&before, &self.of)?;
            let at = self.at.in_units(document)?;
            if before.distance_to(curve, at) > to_units(document, NAMED_AND_NEAR) {
                return Err(Refusal::NotOn(self.of));
            }
            let nothing = || Refusal::NothingToTrim(self.of.clone());
            let trim = trim_at(&before, sketch, curve, at).ok_or_else(nothing)?;
            let outcome = attempt.apply(trim)?;
            let lost = lost_with(outcome).ok_or_else(nothing)?;
            let trimmed = names::of_element(curve);
            let mut report = Report::answering(json!({ "trimmed": trimmed.clone() }));
            let after = &attempt.document().sketches()[sketch];
            report.notes = besides(&[trimmed], &before, after, lost);
            Ok(report)
        })
    }
}

fn trimmable(drawing: &Sketch, name: &str) -> Result<Element, Refusal> {
    match names::pick(drawing, name) {
        Ok(RulePick::Element(Element::Point(_))) => Err(Refusal::NotTrimmable(name.to_string())),
        Ok(RulePick::Element(curve)) => Ok(curve),
        Err(Refusal::NotDrawn(name)) => Err(Refusal::NotDrawn(name)),
        _ => Err(Refusal::NotTrimmable(name.to_string())),
    }
}

/// Drops a point where curves cross and cuts every line and arc through it in two there. The report names the point, and the answer the curves split and the pieces they became. Lines and arcs drawn as construction are not cut. A circle or an ellipse cannot be split.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Split {
    /// The number of the sketch.
    sketch: u32,
    /// The crossing, within a hundredth of a millimetre.
    at: Spot,
}

impl Carried for Split {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = document.sketches()[sketch].clone();
            let near = to_units(document, NAMED_AND_NEAR);
            let (at, segments, arcs) = match before.crossing_at(self.at.in_units(document)?, near) {
                Some(Crossing::Curves { at, segments, arcs }) => (at, segments, arcs),
                Some(Crossing::Round) => return Err(Refusal::RoundCrossing),
                None => return Err(Refusal::NothingCrosses),
            };
            let split: Vec<String> = segments
                .iter()
                .map(|segment| Element::Segment(*segment))
                .chain(arcs.iter().map(|arc| Element::Arc(*arc)))
                .map(names::of_element)
                .collect();
            let outcome = attempt.apply(Operation::Split {
                sketch,
                segments,
                arcs,
                at,
            })?;
            let lost = lost_with(outcome).ok_or_else(|| match before.nearest_point(at, near) {
                Some(point) => Refusal::PointThere(names::of_element(Element::Point(point))),
                None => Refusal::NothingDrawn,
            })?;
            let after = &attempt.document().sketches()[sketch];
            let point = names::of_element(Element::Point(PointId(before.points().len())));
            let mut pieces = names::made_between(Some(&before), after);
            pieces.retain(|name| *name != point);
            let notes = besides(&split, &before, after, lost);
            Ok(Report {
                made: vec![point],
                notes,
                answer: Some(json!({ "split": split, "pieces": pieces })),
                ..Report::default()
            })
        })
    }
}

/// How many rules and dimensions a cut took with it; nothing when no cut was
/// made, which the part records without a word.
fn lost_with(outcome: Option<Outcome>) -> Option<(usize, usize)> {
    match outcome {
        Some(Outcome::Cut { rules, values, .. }) => Some((rules, values)),
        _ => None,
    }
}

fn besides(
    asked: &[String],
    before: &Sketch,
    after: &Sketch,
    (rules, dimensions): (usize, usize),
) -> Vec<Note> {
    let names = gone::drawn_besides(asked, before, after);
    let erased = (!names.is_empty()).then_some(Note::AlsoErased { names });
    let lost = (rules + dimensions > 0).then_some(Note::AlsoLost { rules, dimensions });
    erased.into_iter().chain(lost).collect()
}
