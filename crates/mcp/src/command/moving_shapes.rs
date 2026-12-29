//! Shapes moved whole, a side pulled across, and shapes turned.

use glam::DVec2;
use larissa_part::dragging::{group_operation, reshaped, side_operation, turn_operation};
use larissa_part::{Files, Operation};
use larissa_sketch::{LengthOutcome, PointId, Selection, SideDrag, Sketch, Turn};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use super::moving::landed_elsewhere;
use crate::measures::{Size, to_units};
use crate::names;
use crate::place::{FALLS_ON, Place, Spot};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// How far off square to a line a move of it may be, as a share of the move: a
/// model writes rounded numbers.
const NEARLY_SQUARE: f64 = 1e-3;

/// Moves things of a sketch together, each keeping its shape, and the rest of the drawing settles around them. What ends on them stretches to follow. Where the drawing keeps a point from its place, a note `landed_elsewhere` says where it stands. To move one point and join it to another, use move_point.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveElements {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what moves, all kinds together: "line 1", "circle 1", "arc 1", "ellipse 1", "point 3", or "cut 1" for the corner it cuts.
    elements: Vec<String>,
    /// How far every point of them travels, x and y in millimetres.
    by: Spot,
}

impl Carried for MoveElements {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = &document.sketches()[sketch];
            let selection = selection(before, &self.elements)?;
            let by = self.by.in_units(document)?;
            if by.length() < to_units(document, FALLS_ON) {
                return Err(Refusal::NothingMoved(said(&self.elements)));
            }
            let asked: Vec<(PointId, DVec2)> = before
                .points_stood_on(&selection)
                .into_iter()
                .map(|point| (point, before.point(point) + by))
                .collect();
            let points = before.points_of(&selection);
            let mut settled = before.clone();
            settled.move_together(&points, by, document.scale());
            let written = group_operation((sketch, before), &settled, points, by)
                .ok_or_else(|| Refusal::CannotGo(said(&self.elements)))?;
            attempt.apply(written)?;
            let mut report = Report::answering(json!({ "moved": trimmed(&self.elements) }));
            report.notes = landed_elsewhere(attempt, sketch, &asked);
            Ok(report)
        })
    }
}

/// Pulls a side of a shape across: the line travels, keeping its direction, and the shape stretches to follow. The side can change length. To move a line freely, or a shape whole, use move_elements.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveLine {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the line, such as "line 2".
    line: String,
    /// How far the line travels, x and y in millimetres, square to the line.
    by: Spot,
}

impl Carried for MoveLine {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = &document.sketches()[sketch];
            let side = names::segment(before, &self.line)?;
            let line = self.line.trim().to_string();
            if before.ellipse_of_axis(side).is_some() {
                return Err(Refusal::AxisOfAnEllipse(line));
            }
            let by = self.by.in_units(document)?;
            if by.length() < to_units(document, FALLS_ON) {
                return Err(Refusal::NothingMoved(line));
            }
            let scale = document.scale();
            let (start, end) = before.endpoints(side);
            let across = (end - start).normalize_or_zero().perp();
            let square = across * by.dot(across);
            if square.distance(by) > NEARLY_SQUARE * by.length() {
                let (x, y) = (square.x * scale, square.y * scale);
                return Err(Refusal::NotSquare { line, x, y });
            }
            if !before.has_an_end_to_move(side, scale) {
                return Err(Refusal::CannotGo(line));
            }
            let mut settled = before.clone();
            let outcome = settled.move_side(side, square, scale);
            let written = side_operation(sketch, side, &SideDrag::Across { by: square })
                .filter(|_| outcome == LengthOutcome::Exact && reshaped(before, &settled))
                .ok_or_else(|| Refusal::CannotGo(line.clone()))?;
            let was = before.segments()[side.0];
            attempt.apply(written)?;
            // Only how far across each end travelled is asked: it slides along
            // the line as the shape has it.
            let after = &attempt.document().sketches()[sketch];
            let asked = [(was.start, start), (was.end, end)].map(|(point, stood)| {
                let stands = after.point(point);
                let short = across * (stood + square - stands).dot(across);
                (point, stands + short)
            });
            let mut report = Report::answering(json!({ "moved": line }));
            report.notes = landed_elsewhere(attempt, sketch, &asked);
            Ok(report)
        })
    }
}

/// Turns things of a sketch about a place, together, and the rest of the drawing settles around them. What ends on them stretches to follow.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TurnElements {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what turns, all kinds together: "line 1", "circle 1", "arc 1", "ellipse 1", "point 3", or "cut 1" for the corner it cuts.
    elements: Vec<String>,
    /// The place they turn about.
    about: Place,
    /// In degrees, counter-clockwise when positive.
    angle: Size,
}

impl Carried for TurnElements {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = &document.sketches()[sketch];
            let selection = selection(before, &self.elements)?;
            let (_, degrees) = self.angle.read(document)?;
            let turn = Turn {
                // The origin among them: a shape that ends there turns about
                // it or not at all.
                points: before.points_stood_on(&selection),
                about: self.about.landing(document, sketch)?.at(),
                angle: degrees.to_radians(),
            };
            if goes_nowhere(before, &turn, to_units(document, FALLS_ON)) {
                return Err(Refusal::NothingMoved(said(&self.elements)));
            }
            let mut settled = before.clone();
            let outcome =
                settled.turn_shape(&turn.points, turn.about, turn.angle, document.scale());
            let written: Operation = turn_operation(sketch, &turn)
                .filter(|_| outcome == LengthOutcome::Exact)
                .ok_or_else(|| Refusal::CannotGo(said(&self.elements)))?;
            attempt.apply(written)?;
            Ok(Report::answering(
                json!({ "turned": trimmed(&self.elements) }),
            ))
        })
    }
}

/// Whether a turn brings every point back where it stood.
fn goes_nowhere(drawing: &Sketch, turn: &Turn, reach: f64) -> bool {
    let round = DVec2::from_angle(turn.angle);
    turn.points.iter().all(|point| {
        let arm = drawing.point(*point) - turn.about;
        round.rotate(arm).distance(arm) <= reach
    })
}

fn selection(drawing: &Sketch, named: &[String]) -> Result<Vec<Selection>, Refusal> {
    if named.is_empty() {
        return Err(Refusal::NothingNamed);
    }
    named
        .iter()
        .map(|name| names::movable(drawing, name))
        .collect()
}

fn trimmed(named: &[String]) -> Vec<&str> {
    named.iter().map(|name| name.trim()).collect()
}

fn said(named: &[String]) -> String {
    trimmed(named).join(", ")
}
