//! Values put on what is drawn, and where they are written.

use glam::DVec2;
use larissa_part::{DimensionOutcome, Files, Operation, Outcome, PartDocument, TypedValue};
use larissa_sketch::{
    DimensionPick, DimensionTarget, Element, LengthOutcome, RulePick, Sketch, point_and_trait,
    two_traits,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::attempt::Attempt;
use crate::describing::rules;
use crate::measures::{Size, to_units};
use crate::names;
use crate::place::{Spot, hung_on_a_cut};
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// How near the place given for an angle has to be to where one is written to
/// mean that one, in millimetres.
const WRITTEN_THERE: f64 = 1e-2;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum DimensionKind {
    /// How long a line is.
    Length,
    /// From a point to another, or square from a point to a line.
    Distance,
    /// Between two points, or the ends of a line, with an axis named too: the gap measured along that axis, whatever they are apart across it.
    ProjectedDistance,
    /// Between two lines, or a line and an axis, in degrees.
    Angle,
    /// Of a circle or an arc.
    Radius,
    /// Of a circle.
    Diameter,
    /// How far round an arc runs, in degrees.
    Sweep,
}

impl DimensionKind {
    fn called(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Distance => "distance",
            Self::ProjectedDistance => "projected_distance",
            Self::Angle => "angle",
            Self::Radius => "radius",
            Self::Diameter => "diameter",
            Self::Sweep => "sweep",
        }
    }
}

/// Puts a value on something drawn, or replaces the one it has, and moves the drawing to it. The first length of a part moves nothing: it says what the drawing is worth, a note `scale_defined` gives the factor, and every coordinate is in the new millimetres from then on. A value on what the rest already settles moves nothing and is kept as a readout, which a note `readout_only` says. An angle stays a dimension whatever its value: for lines to be parallel or perpendicular, use add_rule.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetDimension {
    /// The number of the sketch.
    sketch: u32,
    /// The names of what is measured: ["line 2"], ["circle 1"], ["arc 1"], ["point 1", "point 4"], ["point 1", "line 3"], ["line 1", "line 3"], ["line 1", "x axis"], or ["point 1", "point 2", "x axis"] for the gap measured along that axis. A point can be one a corner cut offers: "cut 1 centre" for a fillet, "cut 1 first" and "cut 1 second" where the cut meets its sides. A point is laid there and held.
    of: Vec<String>,
    /// In millimetres, or in degrees for an angle or a sweep.
    value: Size,
    /// Which measure is meant. Left out: a line is its length, two points or a point and a line a distance, two points and an axis a projected_distance, a circle its diameter, an arc its radius, two lines or a line and an axis an angle.
    kind: Option<DimensionKind>,
    /// Where the value is written. Two lines that cross make four angles, and the one set is the one this place is in. Left out, the application finds it a place, and an angle is the one the lines are drawn along.
    at: Option<Spot>,
}

impl Carried for SetDimension {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let (picks, hung) = self.picks(attempt, sketch)?;
            let document = attempt.document();
            let drawing = &document.sketches()[sketch];
            let at = self.at.map(|at| at.in_units(document)).transpose()?;
            let target = match at {
                Some(at) => facing(document, drawing, self.target(drawing, &picks)?, at),
                None => self.target(drawing, &picks)?,
            };
            let (written, value) = match target.is_angle() {
                true => self.value.read(document)?,
                false => self.value.read_length(document)?,
            };
            let held = rank_of(drawing, target);
            if let Some(rank) = held
                && drawing.dimensions()[rank].driven
            {
                return Err(Refusal::OnlyRead(names::of_dimension(rank)));
            }
            check(target, value)?;
            // A number is a number here, never a rule: the model has the rules
            // by name, and does not see the option a user chooses by.
            match (
                document.typed_value(sketch, target, &written, value, false),
                held,
            ) {
                (TypedValue::WouldLayParallel, _) => return Err(Refusal::NotAnAngle(value)),
                (TypedValue::Unchanged, Some(rank)) => {
                    return Err(Refusal::AlreadyWorth {
                        dimension: names::of_dimension(rank),
                        value,
                    });
                }
                _ => {}
            }
            let setting = |placement| Operation::SetDimension {
                sketch,
                target,
                value: written.clone(),
                placement,
            };
            // Where it is written is kept against the geometry, which the value
            // moves: the place asked is read off the drawing once moved.
            let placement = at.and_then(|at| {
                let mut moved = document.clone();
                moved.apply(setting(None));
                moved.sketches()[sketch].offset_to_write_at(target, at)
            });
            let outcome = match attempt.apply(setting(placement))? {
                Some(Outcome::Dimension(outcome)) => outcome,
                _ => return Err(Refusal::NothingDrawn),
            };
            if outcome == DimensionOutcome::Geometry(LengthOutcome::BestEffort) {
                return Err(Refusal::ValueRefused);
            }
            let after = &attempt.document().sketches()[sketch];
            let rank = rank_of(after, target).ok_or(Refusal::NothingDrawn)?;
            let (dimension, value) = (names::of_dimension(rank), after.dimensions()[rank].value);
            let mut report =
                Report::answering(json!({ "dimension": dimension.clone(), "value": value }));
            if outcome == DimensionOutcome::Reference {
                report.notes.push(Note::ReadoutOnly {
                    dimension: dimension.clone(),
                    measured: value,
                });
            }
            report.made = hung;
            if held.is_none() {
                report.made.push(dimension);
            }
            Ok(report)
        })
    }
}

/// Values no drawing can have, told apart from those this one cannot hold. A
/// line may lie along an axis, at no angle to it.
fn check(target: DimensionTarget, value: f64) -> Result<(), Refusal> {
    let lines = target.is_angle() && !matches!(target, DimensionTarget::ArcSweep(_));
    let least = match target {
        DimensionTarget::AxisAngle { .. } => value >= 0.0,
        _ => value > 0.0,
    };
    match lines {
        true if !least || value > 180.0 => Err(Refusal::NotAnAngle(value)),
        false if !least => Err(Refusal::NotAboveZero(value)),
        _ => Ok(()),
    }
}

fn rank_of(drawing: &Sketch, target: DimensionTarget) -> Option<usize> {
    drawing
        .dimensions()
        .iter()
        .position(|dimension| dimension.target.normalised() == target.normalised())
}

/// Which of the angles two lines make is written at a place: the one a
/// dimension already writes there, or else the one the place opens in. Anything
/// but an angle measures the same wherever it is written.
fn facing(
    document: &PartDocument,
    drawing: &Sketch,
    target: DimensionTarget,
    at: DVec2,
) -> DimensionTarget {
    if !target.is_angle() {
        return target;
    }
    let measured = |target| {
        let (_, mut of) = rules::target(target);
        of.sort_unstable();
        of
    };
    let near = to_units(document, WRITTEN_THERE);
    drawing
        .dimensions()
        .iter()
        .map(|dimension| dimension.target)
        .filter(|laid| laid.is_angle() && measured(*laid) == measured(target))
        .find(|laid| {
            drawing
                .written_at(*laid)
                .is_some_and(|written| written.distance(at) <= near)
        })
        .unwrap_or_else(|| drawing.oriented(target, at))
}

impl SetDimension {
    /// What the names are of. A dimension is measured from points of the
    /// drawing: one named on a corner cut is laid there first, and held, as a
    /// click does. The names of the points laid come with it.
    fn picks(
        &self,
        attempt: &mut Attempt<'_>,
        sketch: usize,
    ) -> Result<(Vec<RulePick>, Vec<String>), Refusal> {
        let mut picks = Vec::new();
        let mut hung = Vec::new();
        for name in &self.of {
            let drawing = &attempt.document().sketches()[sketch];
            picks.push(match names::pick(drawing, name)? {
                RulePick::CutPoint(cut, at) => {
                    let (point, laid) = hung_on_a_cut(attempt, sketch, cut, at)?;
                    hung.extend(laid);
                    RulePick::Element(Element::Point(point))
                }
                pick => pick,
            });
        }
        Ok((picks, hung))
    }

    /// What the names and the kind measure together.
    fn target(&self, drawing: &Sketch, picks: &[RulePick]) -> Result<DimensionTarget, Refusal> {
        use DimensionKind::{Angle, Diameter, Distance, Length, ProjectedDistance, Radius, Sweep};
        use Element::{Arc, Circle, Point, Segment};
        use RulePick::{Axis, Element as Drawn};

        let of = || self.of.join(", ");
        let taken = match (picks, self.kind) {
            ([Drawn(Segment(line))], None | Some(Length)) => DimensionTarget::Length(*line),
            ([Drawn(Circle(circle))], None | Some(Diameter)) => DimensionTarget::Diameter(*circle),
            ([Drawn(Circle(circle))], Some(Radius)) => DimensionTarget::Radius(*circle),
            ([Drawn(Arc(arc))], None | Some(Radius)) => DimensionTarget::ArcRadius(*arc),
            ([Drawn(Arc(arc))], Some(Sweep)) => DimensionTarget::ArcSweep(*arc),
            ([Drawn(Point(from)), Drawn(Point(to))], None | Some(Distance)) if from != to => {
                DimensionTarget::Distance {
                    from: *from,
                    to: *to,
                }
            }
            (
                [Drawn(Point(point)), Drawn(Segment(line))]
                | [Drawn(Segment(line)), Drawn(Point(point))],
                None | Some(Distance),
            ) => match point_and_trait(drawing, *point, *line) {
                DimensionPick::Target(target) => target,
                _ => return Err(Refusal::NoDistance(of())),
            },
            ([Drawn(Segment(first)), Drawn(Segment(second))], None | Some(Angle))
                if first != second =>
            {
                match two_traits(drawing, *first, *second) {
                    DimensionPick::Target(target) => target,
                    _ => return Err(Refusal::NoAngleBetween(of())),
                }
            }
            (
                [Drawn(Segment(line)), Axis(axis)] | [Axis(axis), Drawn(Segment(line))],
                None | Some(Angle),
            ) => drawing.angle_to_axis(*line, *axis),
            (
                [Drawn(Segment(line)), Axis(axis)] | [Axis(axis), Drawn(Segment(line))],
                Some(ProjectedDistance),
            ) => {
                let drawn = drawing.segments()[line.0];
                DimensionTarget::Projected {
                    from: drawn.start,
                    to: drawn.end,
                    axis: *axis,
                }
                .normalised()
            }
            (
                [Drawn(Point(from)), Drawn(Point(to)), Axis(axis)]
                | [Drawn(Point(from)), Axis(axis), Drawn(Point(to))]
                | [Axis(axis), Drawn(Point(from)), Drawn(Point(to))],
                None | Some(ProjectedDistance),
            ) if from != to => DimensionTarget::Projected {
                from: *from,
                to: *to,
                axis: *axis,
            }
            .normalised(),
            (_, kind) => {
                return Err(Refusal::NotMeasured {
                    kind: kind.map_or("dimension", DimensionKind::called),
                    of: of(),
                });
            }
        };
        Ok(taken)
    }
}

/// Moves where the value of a dimension is written, and nothing else. The value of a radius or a diameter stays on its line, which turns to point at the place. Answers with the place it is written at.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveDimension {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the dimension, such as "dimension 2", as describe_sketch lists it.
    dimension: String,
    /// Where to write its value.
    at: Spot,
}

impl Carried for MoveDimension {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let drawing = &document.sketches()[sketch];
            let target = names::dimension(drawing, &self.dimension)?;
            let offset = drawing
                .offset_to_write_at(target, self.at.in_units(document)?)
                .ok_or(Refusal::NothingDrawn)?;
            let was_put_down = drawing
                .dimension_of(target)
                .is_some_and(|dimension| dimension.offset.is_some());
            let was = drawing.written_at(target).filter(|_| was_put_down);
            attempt.apply(Operation::MoveDimension {
                sketch,
                target,
                offset,
            })?;
            let document = attempt.document();
            let at = document.sketches()[sketch]
                .written_at(target)
                .ok_or(Refusal::NothingDrawn)?;
            if was.is_some_and(|was| was.distance(at) <= to_units(document, ALREADY_THERE)) {
                return Err(Refusal::AlreadyWritten(self.dimension));
            }
            let scale = document.scale();
            Ok(Report::answering(json!({
                "dimension": self.dimension.trim(),
                "at": { "x": at.x * scale, "y": at.y * scale },
            })))
        })
    }
}

/// Under this a value has not moved, in millimetres.
const ALREADY_THERE: f64 = 1e-6;
