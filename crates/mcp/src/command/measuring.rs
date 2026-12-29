//! What the measure tool reads, of a drawing or of the matter: by names rather
//! than by clicks, and changing nothing.

use larissa_part::PartDocument;
use larissa_sketch::{
    DimensionPick, DimensionTarget, Element, Reading, RulePick, Sketch, point_and_trait, two_traits,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Carried;
use crate::names;
use crate::place::Spot;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::workplace::Workplace;

mod of_the_body;

/// Measures and changes nothing, in millimetres and degrees. Of the matter, with no `sketch`: an edge answers its `length`; a face its `area` and its `perimeter`, holes included, null where no edge runs round it; two corners, two edges or one of each the shortest `distance` between them, `from` and `to`, its two ends, and `along`, how far it reaches along x, y and z. Of a drawing, with `sketch`: a line or a corner chamfer answers its `length`; two points, a point and a line, or two parallel lines the `distance`, square to the line; each with `along`, how far it reaches along x and y; a circle, an arc or a corner fillet `radius` and `diameter`; two other lines, a line and an axis, or an arc and one of its ends for how far round it runs, `angle`; a closed area, by a place `inside` it, its `area` and the `perimeter` of its outside.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    /// The number of the sketch the names or the place are of. Left out, the names are of the matter.
    sketch: Option<u32>,
    /// One or two names. Of the matter: "face 3", "edge 7" or "corner 2", as describe_body gives them now. Of a sketch: "point 3", "line 2", "circle 1", "arc 4", "cut 1", "x axis" or "y axis".
    of: Option<Vec<String>>,
    /// A place inside a closed area of the sketch, in place of `of`, as describe_sketch gives them in `areas`.
    inside: Option<Spot>,
}

impl Carried for Measure {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|part| {
            let document = match self.sketch {
                Some(_) => part.whole,
                None => &*part.here,
            };
            let read = match (self.sketch, &self.of, self.inside) {
                (None, Some(of), None) => of_the_body::read(document, of)?,
                (Some(number), Some(of), None) => {
                    let drawing = &document.sketches()[names::sketch(document, number)?];
                    let (span, read) = read(drawing, of)?;
                    said(span, read, document)
                }
                (Some(number), None, Some(place)) => {
                    let drawing = &document.sketches()[names::sketch(document, number)?];
                    let read = drawing
                        .read_inside(place.in_units(document)?)
                        .ok_or(Refusal::NoAreaThere(place))?;
                    said(Span::Distance, read, document)
                }
                _ => return Err(Refusal::OfOrInside),
            };
            Ok(Report::answering(read))
        })
    }
}

/// What a straight run is called: a line has a length, and everything else is
/// a distance between two things.
#[derive(Clone, Copy)]
enum Span {
    Length,
    Distance,
}

fn said(span: Span, read: Reading, document: &PartDocument) -> Value {
    match read.scaled(document.scale()) {
        Reading::Gap { span: run, offsets } => {
            let along = json!({"x": offsets.x, "y": offsets.y});
            match span {
                Span::Length => json!({"length": run, "along": along}),
                Span::Distance => json!({"distance": run, "along": along}),
            }
        }
        Reading::Round { radius } => json!({"radius": radius, "diameter": radius * 2.0}),
        Reading::Opening { degrees } => json!({"angle": degrees}),
        Reading::Surface { area, perimeter } => json!({"area": area, "perimeter": perimeter}),
    }
}

/// What the names read together, as clicks on them would.
fn read(drawing: &Sketch, of: &[String]) -> Result<(Span, Reading), Refusal> {
    use Element::{Arc, Circle, Point, Segment};
    use RulePick::{Axis, CutCurve, CutPoint, Element as Drawn};

    let picks = of
        .iter()
        .map(|name| names::pick(drawing, name))
        .collect::<Result<Vec<_>, _>>()?;
    let unread = || Refusal::NothingRead(of.join(", "));
    let target = match picks.as_slice() {
        [one, other] if one == other => return Err(Refusal::MeasuredTwice(of[0].clone())),
        [CutCurve(cut)] => {
            let read = drawing.read_cut(*cut).ok_or_else(unread)?;
            return Ok((Span::Length, read));
        }
        [Drawn(Segment(line))] => DimensionTarget::Length(*line),
        [Drawn(Circle(circle))] => DimensionTarget::Diameter(*circle),
        [Drawn(Arc(arc))] => DimensionTarget::ArcRadius(*arc),
        [Drawn(Point(_)) | CutPoint(..)] => return Err(Refusal::MeasuredAlone(of[0].clone())),
        [Drawn(Point(from)), Drawn(Point(to))] => DimensionTarget::Distance {
            from: *from,
            to: *to,
        },
        [Drawn(Point(point)), Drawn(Segment(line))]
        | [Drawn(Segment(line)), Drawn(Point(point))] => {
            match point_and_trait(drawing, *point, *line) {
                DimensionPick::Target(target) => target,
                _ => return Err(Refusal::NoDistance(of.join(", "))),
            }
        }
        [Drawn(Segment(first)), Drawn(Segment(second))] => {
            match two_traits(drawing, *first, *second) {
                DimensionPick::Target(angle) => angle,
                _ => drawing
                    .gap_between_parallels(*first, *second)
                    .ok_or_else(unread)?,
            }
        }
        [Drawn(Segment(line)), Axis(axis)] | [Axis(axis), Drawn(Segment(line))] => {
            drawing.angle_to_axis(*line, *axis)
        }
        [Drawn(Arc(arc)), Drawn(Point(end))] | [Drawn(Point(end)), Drawn(Arc(arc))]
            if [drawing.arcs()[arc.0].start, drawing.arcs()[arc.0].end].contains(end) =>
        {
            DimensionTarget::ArcSweep(*arc)
        }
        [_] | [_, _] => return Err(unread()),
        _ => return Err(Refusal::OneOrTwo),
    };
    let span = match target {
        DimensionTarget::Length(_) => Span::Length,
        _ => Span::Distance,
    };
    Ok((span, drawing.read(target).ok_or_else(unread)?))
}
