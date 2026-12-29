//! Corners rounded or cut, several at once with the same values.

use larissa_part::{DimensionOutcome, Files, NoFit, Outcome, PartDocument, cut_fits, cut_laid};
use larissa_sketch::{
    Corner, CornerCutId, CutShape, CutSide, Element, LengthOutcome, PointId, Sketch,
};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::attempt::Attempt;
use crate::cut_values::{self, Asked, CutValues};
use crate::gone;
use crate::measures::Size;
use crate::names;
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// A corner: the name of the point its two sides end at, such as "point 2", or the two sides themselves, such as {"between": ["line 1", "line 2"]}.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
enum CornerName {
    Point(String),
    Sides(Sides),
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Sides {
    /// The names of the two sides, lines, arcs or cut ellipses. A chamfer that reads its sides apart measures from the one named first. Needed when more than two sides end at the point, or when a side is construction.
    between: [String; 2],
    /// The point meant, needed when the two sides meet at both their ends.
    at: Option<String>,
}

impl CornerName {
    fn said(&self) -> String {
        match self {
            Self::Point(point) => point.trim().to_string(),
            Self::Sides(sides) => sides.between.join(", "),
        }
    }

    /// The corner, there to be cut. One a chamfer measures from a side of is
    /// recorded by its sides, which its point alone does not order.
    fn read(&self, drawing: &Sketch, from_a_side: bool) -> Result<Corner, Refusal> {
        let no_corner = || Refusal::NotACorner(self.said());
        let corner = match self {
            Self::Point(name) => {
                let corner = Corner::At(names::point(drawing, name)?);
                let (point, first, second) = drawing.sides_of(corner).ok_or_else(no_corner)?;
                match from_a_side {
                    true => drawing
                        .corner_between(first, second, drawing.point(point))
                        .map_err(|_| no_corner())?,
                    false => corner,
                }
            }
            Self::Sides(sides) => sides.read(drawing)?,
        };
        match drawing.is_there_to_cut(corner) {
            true => Ok(corner),
            false => Err(no_corner()),
        }
    }
}

impl Sides {
    fn read(&self, drawing: &Sketch) -> Result<Corner, Refusal> {
        let [first, second] = [
            side(drawing, &self.between[0])?,
            side(drawing, &self.between[1])?,
        ];
        let ends = drawing.corners_between(first, second);
        let do_not_meet = || Refusal::SidesDoNotMeet(self.between.join(", "));
        if first == second {
            return Err(do_not_meet());
        }
        let meant: PointId = match (&self.at, ends.as_slice()) {
            (_, []) => return Err(do_not_meet()),
            (None, [only]) => *only,
            (None, _) => return Err(Refusal::MeetTwice(self.between.join(", "))),
            (Some(name), _) => {
                let point = names::point(drawing, name)?;
                match ends.contains(&point) {
                    true => point,
                    false => return Err(Refusal::NotACorner(name.clone())),
                }
            }
        };
        drawing
            .corner_between(first, second, drawing.point(meant))
            .map_err(|_| do_not_meet())
    }
}

fn side(drawing: &Sketch, name: &str) -> Result<CutSide, Refusal> {
    match names::element(drawing, name)? {
        Element::Segment(segment) => Ok(CutSide::Trait(segment)),
        Element::Arc(arc) => Ok(CutSide::Arc(arc)),
        Element::Ellipse(ellipse) => Ok(CutSide::ArcOfEllipse(ellipse)),
        Element::Point(_) | Element::Circle(_) => Err(Refusal::NotASide(name.to_string())),
    }
}

/// Rounds corners of a sketch with one radius, in one step. The sides stay whole and the point of the corner stays; the round is drawn in its place, and moves with it. The report names each round, "cut 1", "cut 2", in the order of the corners. A corner already cut is cut again, and its former cut goes. A radius too big for one of the corners is refused, with the largest that fits them all.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilletCorners {
    /// The number of the sketch.
    sketch: u32,
    corners: Vec<CornerName>,
    /// In millimetres, above zero.
    radius: Size,
    /// Whether the rounds only help to draw: the areas keep their sharp corners.
    #[serde(default)]
    construction: bool,
}

/// Cuts corners of a sketch straight, all with the same values, in one step. Give distance alone, or first_distance and second_distance, or along and angle. Only a corner between two lines takes a chamfer. The report names each cut, "cut 1", "cut 2", in the order of the corners. A corner already cut is cut again, and its former cut goes. Values too big for one of the corners are refused, with the largest that fit them all.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChamferCorners {
    /// The number of the sketch.
    sketch: u32,
    corners: Vec<CornerName>,
    /// How much is taken off both sides, in millimetres.
    distance: Option<Size>,
    /// How much is taken off the first side, in millimetres. The first side is the one named first in between; for a corner named by its point, the one drawn first.
    first_distance: Option<Size>,
    /// How much is taken off the other side, in millimetres.
    second_distance: Option<Size>,
    /// How much is taken off the first side, in millimetres, for a cut that leaves it at an angle.
    along: Option<Size>,
    /// The angle between the first side and the cut, in degrees.
    angle: Option<Size>,
    /// Whether the cuts only help to draw: the areas keep their sharp corners.
    #[serde(default)]
    construction: bool,
}

impl Carried for FilletCorners {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let values = CutValues {
                radius: Some(&self.radius),
                ..CutValues::default()
            };
            let asked = values.read(attempt.document())?;
            cut(
                attempt,
                self.sketch,
                &self.corners,
                asked,
                self.construction,
            )
        })
    }
}

impl Carried for ChamferCorners {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let values = CutValues {
                radius: None,
                distance: self.distance.as_ref(),
                first_distance: self.first_distance.as_ref(),
                second_distance: self.second_distance.as_ref(),
                along: self.along.as_ref(),
                angle: self.angle.as_ref(),
            };
            let asked = values.read(attempt.document())?;
            cut(
                attempt,
                self.sketch,
                &self.corners,
                asked,
                self.construction,
            )
        })
    }
}

fn cut(
    attempt: &mut Attempt<'_>,
    sketch: u32,
    named: &[CornerName],
    asked: Asked,
    construction: bool,
) -> Result<Report, Refusal> {
    let document = attempt.document();
    let sketch = names::sketch(document, sketch)?;
    let before = document.sketches()[sketch].clone();
    let corners = corners_to_cut(&before, named, asked.shape)?;
    fits(document, &before, &corners, asked.shape)?;
    let in_units = asked.shape.in_units(document.scale());
    if let Some(cut) = before.whole_group_at(&corners, in_units) {
        return Err(Refusal::AlreadyCut(names::of_cut(cut)));
    }
    let outcome = attempt.apply(cut_laid(sketch, corners, asked.written, construction))?;
    followed(outcome)?;
    let after = &attempt.document().sketches()[sketch];
    let made = (before.corner_cuts().len()..after.corner_cuts().len())
        .map(|rank| names::of_cut(CornerCutId(rank)))
        .collect();
    let mut report = Report::making(made);
    let names = gone::drawn_besides(&[], &before, after);
    if !names.is_empty() {
        report.notes.push(Note::AlsoErased { names });
    }
    Ok(report)
}

fn corners_to_cut(
    drawing: &Sketch,
    named: &[CornerName],
    shape: CutShape,
) -> Result<Vec<Corner>, Refusal> {
    let mut corners: Vec<Corner> = Vec::new();
    for name in named {
        let corner = name.read(drawing, shape.measures_from_a_side())?;
        if matches!(shape, CutShape::Chamfer(_)) && drawing.refuses_a_chamfer(corner).is_some() {
            return Err(Refusal::ChamferOnACurve(name.said()));
        }
        if corners
            .iter()
            .any(|taken| drawing.is_the_same_corner(*taken, corner))
        {
            return Err(Refusal::CornerTwice(name.said()));
        }
        corners.push(corner);
    }
    match corners.is_empty() {
        true => Err(Refusal::NoCornerNamed),
        false => Ok(corners),
    }
}

/// Holds back values that do not fit, as the tool does on `Enter`.
pub(super) fn fits(
    document: &PartDocument,
    drawing: &Sketch,
    corners: &[Corner],
    shape: CutShape,
) -> Result<(), Refusal> {
    cut_fits(drawing, corners, shape, document.scale()).map_err(|held_back| match held_back {
        NoFit::NoRoom => Refusal::NoRoomToCut,
        NoFit::TooBig { largest } => Refusal::CutTooBig {
            largest: serde_json::Value::from(cut_values::named(largest)).to_string(),
        },
    })
}

/// Refuses a change to the cuts the drawing could not follow: a corner turned
/// away, or something measured from a cut that cannot hold with it moved.
pub(super) fn followed(outcome: Option<Outcome>) -> Result<(), Refusal> {
    match outcome {
        Some(Outcome::Dimension(DimensionOutcome::Geometry(LengthOutcome::BestEffort))) => {
            Err(Refusal::ValueRefused)
        }
        Some(Outcome::Cut { refused, .. }) if refused > 0 => Err(Refusal::NothingDrawn),
        _ => Ok(()),
    }
}
