//! A circular pattern given other values, in place of those it stands with.

use larissa_part::history::PatternChange;
use larissa_part::{Files, Formula, Operation, Outcome, PartDocument};
use larissa_sketch::{Element, LaidPattern, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::copies::{Angle, Count, originals, within_a_turn};
use crate::gone;
use crate::measures::Size;
use crate::names;
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// Changes a circular pattern already laid, in one more step. What is not given stays as the pattern stands now. The copies that stay keep their names; those past a lower count are erased, and a note `also_erased` names what else went with them. Give angle_between or total_angle, not both.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeCircularPattern {
    /// The step the pattern was laid in, as circular_pattern answered it and describe_sketch lists it.
    step: usize,
    /// How many stand there in the end, the original among them: a whole number, 2 or more.
    count: Option<Size>,
    /// The degrees from one copy to the next, counter-clockwise when positive.
    angle_between: Option<Size>,
    /// The degrees from the original to the last copy, or 360 for copies shared out all the way round.
    total_angle: Option<Size>,
    /// The name of the point they turn about: "origin" or "point 3".
    centre: Option<String>,
    /// The names of what is repeated, in place of what was.
    elements: Option<Vec<String>>,
}

impl Carried for ChangeCircularPattern {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let (standing, laid) = pattern_of_step(document, self.step)?;
            let sketch = standing.sketch;
            let before = document.sketches()[sketch].clone();
            let (change, number, degrees, capped) =
                self.asked(document, &before, &standing, laid)?;
            // The part records values that lay nothing, and notes the pattern
            // as broken, which one broken already would not tell.
            before
                .clone()
                .change_pattern(laid, &change.elements, change.centre, degrees, number)
                .ok_or(Refusal::NothingDrawn)?;
            let copies: Vec<String> = names::drawn(&before)
                .filter(|element| laid.laid(*element))
                .map(names::of_element)
                .collect();

            let outcome = attempt.apply(Operation::PatternChange(change))?;

            let mut report = Report::answering(json!({ "step": self.step }));
            report.notes.extend(capped);
            let after = &attempt.document().sketches()[sketch];
            let names = gone::drawn_besides(&copies, &before, after);
            if !names.is_empty() {
                report.notes.push(Note::AlsoErased { names });
            }
            if let Some(Outcome::PatternChanged { rules, values }) = outcome {
                report.notes.push(Note::AlsoLost {
                    rules,
                    dimensions: values,
                });
            }
            Ok(report)
        })
    }
}

/// The circular pattern laid in that step, as it stands now.
fn pattern_of_step(
    document: &PartDocument,
    step: usize,
) -> Result<(PatternChange, &LaidPattern), Refusal> {
    let number = step
        .checked_sub(1)
        .and_then(|position| document.history.number_at(position))
        .ok_or(Refusal::NoSuchStep(step))?;
    document
        .pattern_as_it_stands(number)
        .zip(document.pattern_laid(number))
        .ok_or(Refusal::NotACircularPattern(step))
}

impl ChangeCircularPattern {
    /// The change to record, what its count and its angle come to, and the note
    /// of a count brought down.
    fn asked(
        &self,
        document: &PartDocument,
        drawing: &Sketch,
        standing: &PatternChange,
        laid: &LaidPattern,
    ) -> Result<(PatternChange, usize, f64, Option<Note>), Refusal> {
        let angle = Angle::given(self.angle_between.as_ref(), self.total_angle.as_ref())?;
        if angle.is_none()
            && self.count.is_none()
            && self.centre.is_none()
            && self.elements.is_none()
        {
            return Err(Refusal::NoPatternValue);
        }
        let values = document.variables().values();
        let now = |formula: &Formula| formula.value(&values).unwrap_or(f64::NAN);
        let count = match &self.count {
            Some(count) => Count::read(count, document, 2)?,
            None => Count::of(standing.count.clone(), now(&standing.count), 2)?,
        };
        let (degrees, step) = match angle {
            Some(angle) => angle.step(document, &count)?,
            None => (standing.degrees.clone(), now(&standing.degrees)),
        };
        let centre = match &self.centre {
            Some(name) => names::point(drawing, name)?,
            None => standing.centre,
        };
        let standing_on = drawing.still_taken(standing.elements.clone());
        let elements = match &self.elements {
            Some(named) => originals(drawing, named)?,
            None => standing_on.clone(),
        };
        let of_its_own = elements
            .iter()
            .copied()
            .chain([Element::Point(centre)])
            .find(|element| laid.laid(*element));
        if let Some(copy) = of_its_own {
            return Err(Refusal::OwnCopy(names::of_element(copy)));
        }
        let stands_as_it_does = |count: &Formula| {
            same(count, &standing.count)
                && same(&degrees, &standing.degrees)
                && centre == standing.centre
                && elements.len() == standing_on.len()
                && elements.iter().all(|element| standing_on.contains(element))
        };
        if stands_as_it_does(&count.written) {
            return Err(Refusal::PatternAlreadySo(self.step));
        }
        let (count, number, capped) = within_a_turn(count, step)?;
        if capped.is_some() && stands_as_it_does(&count) {
            return Err(Refusal::AlreadyAtTheMost {
                step: self.step,
                most: number,
            });
        }
        let change = PatternChange {
            laid_by: standing.laid_by,
            sketch: standing.sketch,
            elements,
            centre,
            degrees,
            count,
        };
        Ok((change, number, step, capped))
    }
}

/// Whether two sizes are written alike, a hair of rounding aside.
fn same(one: &Formula, other: &Formula) -> bool {
    match (one.as_number(), other.as_number()) {
        (Some(one), Some(other)) => (one - other).abs() < 1e-9,
        _ => one == other,
    }
}
