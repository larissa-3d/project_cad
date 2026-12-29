//! Rules laid on what is drawn, and two points made one.

use larissa_part::{Files, NoRule, Operation, rule_asked};
use larissa_sketch::{Element, PointId, Rule, RulePick, Sketch};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::attempt::Attempt;
use crate::gone;
use crate::names;
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum RuleName {
    /// Two lines at a right angle, or a line and an axis.
    Perpendicular,
    /// Two lines that run the same way, or a line and an axis.
    Parallel,
    /// Two lines of one length, or two circles or two arcs of one radius.
    Equal,
    /// A point held on a line, a circle, an arc or an ellipse; or two points, which become one.
    Coincident,
    /// Two lines lying on one line, or a line lying on an axis.
    Collinear,
    /// A line brushing a circle, an arc, an ellipse or a fillet.
    Tangent,
    /// A point held at the middle of a line.
    Midpoint,
    /// One thing, held where it is.
    Fixed,
    /// Two circles, whose centres become one point.
    Concentric,
}

impl RuleName {
    fn read(self) -> (Rule, &'static str) {
        match self {
            Self::Perpendicular => (Rule::Perpendicular, "perpendicular"),
            Self::Parallel => (Rule::Parallel, "parallel"),
            Self::Equal => (Rule::Equal, "equal"),
            Self::Coincident => (Rule::Coincident, "coincident"),
            Self::Collinear => (Rule::Collinear, "collinear"),
            Self::Tangent => (Rule::Tangent, "tangent"),
            Self::Midpoint => (Rule::Midpoint, "midpoint"),
            Self::Fixed => (Rule::Fixed, "fixed"),
            Self::Concentric => (Rule::Concentric, "concentric"),
        }
    }
}

/// Lays a rule on things of a sketch, which holds from then on: the drawing moves to it at once. The thing named first stays where it is and the other comes to it, unless a fixed thing or the origin keeps it from doing so. Refused when the sketch already holds the rule, or cannot hold it along with the others.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddRule {
    /// The number of the sketch.
    sketch: u32,
    rule: RuleName,
    /// The names of what the rule speaks of, one for "fixed" and two for the others, such as "line 1", "point 3", "circle 2", "x axis" or "y axis". For "tangent", a fillet is "cut 1". For "coincident", one of the two can be a point a corner cut offers: "cut 1 centre", "cut 1 first" or "cut 1 second".
    of: Vec<String>,
}

impl Carried for AddRule {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let before = attempt.document().sketches()[sketch].clone();
            let picks = self
                .of
                .iter()
                .map(|name| names::pick(&before, name))
                .collect::<Result<Vec<_>, _>>()?;
            let (rule, called) = self.rule.read();
            let not_ruled = || Refusal::NotRuled {
                rule: called,
                of: self.of.join(", "),
            };
            let twice = picks.len() == 2 && picks[0] == picks[1];
            if picks.len() != rule.arity() || twice {
                return Err(not_ruled());
            }
            if rule == Rule::Concentric && turn_about_one_point(&before, &picks) {
                return Err(Refusal::RuleHeld);
            }
            match rule_asked(&before, sketch, rule, &picks) {
                Err(NoRule::NotOfThese) => Err(not_ruled()),
                Err(NoRule::AlreadyThere) => Err(Refusal::RuleHeld),
                Ok(Operation::MergePoints { kept, dropped, .. }) => {
                    merged(attempt, sketch, kept, dropped)
                }
                Ok(operation) => {
                    attempt.apply(operation)?;
                    laid(attempt, sketch, &before)
                }
            }
        })
    }
}

fn turn_about_one_point(sketch: &Sketch, picks: &[RulePick]) -> bool {
    match picks {
        [
            RulePick::Element(Element::Circle(first)),
            RulePick::Element(Element::Circle(second)),
        ] => sketch.circle(*first).center == sketch.circle(*second).center,
        _ => false,
    }
}

/// The names of the rule just laid and of the point made with it. A tangency
/// laid again is recorded and lays nothing, which only the drawing tells.
fn laid(attempt: &Attempt<'_>, sketch: usize, before: &Sketch) -> Result<Report, Refusal> {
    let after = &attempt.document().sketches()[sketch];
    let rules = after
        .constraints()
        .iter()
        .enumerate()
        .filter(|(_, rule)| !before.constraints().contains(rule))
        .map(|(rank, _)| names::of_rule(rank));
    let mut made: Vec<String> = rules.collect();
    if made.is_empty() {
        return Err(Refusal::RuleHeld);
    }
    made.extend(names::made_between(Some(before), after));
    Ok(Report::making(made))
}

/// Makes two points one. The dropped point becomes the kept one, which stays where it is: the lines and curves that ended on the one end on the other, and its rules and dimensions follow. A line left with no length goes, and a note `also_erased` names it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MergePoints {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the point that stays, such as "point 2" or "origin".
    kept: String,
    /// The name of the point that goes. It cannot be the origin.
    dropped: String,
}

impl Carried for MergePoints {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let drawing = &attempt.document().sketches()[sketch];
            let kept = names::point(drawing, &self.kept)?;
            let dropped = names::point(drawing, &self.dropped)?;
            if kept == dropped {
                return Err(Refusal::SamePoint(self.kept));
            }
            if drawing.is_origin(dropped) {
                return Err(Refusal::OriginStays);
            }
            merged(attempt, sketch, kept, dropped)
        })
    }
}

fn merged(
    attempt: &mut Attempt<'_>,
    sketch: usize,
    kept: PointId,
    dropped: PointId,
) -> Result<Report, Refusal> {
    let before = attempt.document().sketches()[sketch].clone();
    attempt.apply(Operation::MergePoints {
        sketch,
        kept,
        dropped,
    })?;
    let [kept, dropped] = [kept, dropped].map(|point| names::of_element(Element::Point(point)));
    let after = &attempt.document().sketches()[sketch];
    let asked = std::slice::from_ref(&dropped);
    let names = gone::besides(asked, &before, after, |name| match name == dropped {
        true => kept.clone(),
        false => name,
    });
    let mut report = Report::answering(json!({ "kept": kept, "dropped": dropped }));
    if !names.is_empty() {
        report.notes.push(Note::AlsoErased { names });
    }
    Ok(report)
}
