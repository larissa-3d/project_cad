//! Copies laid round a point, or in rows.

use larissa_part::history::RepeatsAsked;
use larissa_part::{Files, Formula, Operation, PartDocument};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::attempt::Attempt;
use crate::ceilings::few_enough;
use crate::copies::{Angle, Count, Turned, laid, originals, within_a_turn};
use crate::measures::Size;
use crate::names;
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;
use crate::steps;

/// Repeats things of a sketch round a point, in one step. Give angle_between or total_angle, one of the two. The copies are drawn once and hold no rule to the originals. More copies than a full turn holds are brought down to it, and a note `capped` says so. Answers with the `step` it is, which change_circular_pattern takes.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CircularPattern {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what is repeated, all kinds together: "line 1", "circle 1", "arc 1", "ellipse 1", "point 3". Each comes with the points it stands on.
    elements: Vec<String>,
    /// The name of the point they turn about: "origin" or "point 3".
    centre: String,
    /// How many stand there in the end, the original among them: a whole number, 2 or more.
    count: Size,
    /// The degrees from one copy to the next, counter-clockwise when positive.
    angle_between: Option<Size>,
    /// The degrees from the original to the last copy, or 360 for copies shared out all the way round.
    total_angle: Option<Size>,
}

impl Carried for CircularPattern {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let drawing = &document.sketches()[sketch];
            let elements = originals(drawing, &self.elements)?;
            let centre = names::point(drawing, &self.centre)?;
            let angle = Angle::given(self.angle_between.as_ref(), self.total_angle.as_ref())?
                .ok_or(Refusal::OneAngle)?;
            let count = Count::read(&self.count, document, 2)?;
            let (degrees, step) = angle.step(document, &count)?;
            let Turned { count, capped, .. } = within_a_turn(count, step)?;
            let cuts = drawing.corner_cuts().len();
            attempt.apply(Operation::CircularPattern {
                sketch,
                elements,
                centre,
                degrees,
                count,
            })?;
            let mut report = laid_in_a_step(attempt, sketch, cuts)?;
            let step = steps::in_effect(attempt.document());
            report
                .notes
                .extend(capped.map(|capped| Note::capped(step, capped)));
            Ok(report)
        })
    }
}

/// How many stand along one way of the rows, and how far apart.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Run {
    /// How many stand there in the end, the original among them: a whole number, 1 or more.
    count: Size,
    /// The millimetres from one to the next; negative runs the other way.
    step: Size,
}

impl Run {
    fn read(&self, document: &PartDocument) -> Result<(RepeatsAsked, usize), Refusal> {
        let count = Count::read(&self.count, document, 1)?;
        let (step, apart) = self.step.read_length(document)?;
        if count.number > 1 && (apart / document.scale()).abs() <= 1e-9 {
            return Err(Refusal::NoStepBetween);
        }
        let run = RepeatsAsked {
            step,
            count: count.written,
        };
        Ok((run, count.number))
    }

    fn single() -> (RepeatsAsked, usize) {
        let run = RepeatsAsked {
            step: Formula::Number(0.0),
            count: Formula::Number(1.0),
        };
        (run, 1)
    }
}

/// Repeats things of a sketch in rows, in one step. The copies are drawn once and hold no rule to the originals. Answers with the `step` it is in the history. In a part with no scale yet, it settles that one unit drawn is one millimetre, and a note `scale_defined` says so.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RectangularPattern {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what is repeated, all kinds together: "line 1", "circle 1", "arc 1", "ellipse 1", "point 3". Each comes with the points it stands on.
    elements: Vec<String>,
    /// What the rows run along: a line of the sketch, "line 2", from its start to its end, or "x axis" or "y axis".
    direction: String,
    /// The copies along the direction.
    along: Run,
    /// The rows square to the direction, to its left. Left out, there is a single row.
    across: Option<Run>,
}

impl Carried for RectangularPattern {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let drawing = &document.sketches()[sketch];
            let elements = originals(drawing, &self.elements)?;
            let direction = names::line_or_axis(drawing, &self.direction)?;
            let (along, columns) = self.along.read(document)?;
            let (across, rows) = match &self.across {
                Some(across) => across.read(document)?,
                None => Run::single(),
            };
            if columns == 1 && rows == 1 {
                return Err(Refusal::NothingRepeated);
            }
            few_enough(columns.saturating_mul(rows))?;
            let cuts = drawing.corner_cuts().len();
            attempt.apply(Operation::RectangularPattern {
                sketch,
                elements,
                direction,
                along,
                across,
            })?;
            laid_in_a_step(attempt, sketch, cuts)
        })
    }
}

fn laid_in_a_step(attempt: &Attempt<'_>, sketch: usize, cuts: usize) -> Result<Report, Refusal> {
    let mut report = Report::making(laid(attempt, sketch, cuts)?);
    report.answer = Some(json!({ "step": steps::in_effect(attempt.document()) }));
    Ok(report)
}
