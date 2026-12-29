//! What a model calls things by, both ways: the names the application shows
//! them under, in English. A line, a circle, an arc or an ellipse counts from
//! one there; a point counts from the origin, which is the point before the
//! first.

use larissa_part::PartDocument;
use larissa_sketch::{
    ArcId, CircleId, CornerCutId, Element, EllipseId, PointId, SegmentId, Sketch, SketchAxis,
    Support,
};

use crate::refusal::Refusal;

const ORIGIN: PointId = PointId(0);

/// What a point can be held on, however it is held there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Curve {
    Drawn(Element),
    Cut(CornerCutId),
    Axis(SketchAxis),
}

/// The rank operations name a sketch by, from the number it is shown under.
pub(crate) fn sketch(document: &PartDocument, number: u32) -> Result<usize, Refusal> {
    let mut standing = 0..document.sketches().len();
    standing
        .find(|rank| document.sketch_number(*rank) == Some(number))
        .ok_or_else(|| Refusal::NoSuchSketch {
            number,
            standing: numbers_of_sketches(document),
        })
}

fn numbers_of_sketches(document: &PartDocument) -> String {
    let numbers: Vec<String> = (0..document.sketches().len())
        .map(|rank| sketch_number(document, rank).to_string())
        .collect();
    match numbers.is_empty() {
        true => "none".to_string(),
        false => numbers.join(", "),
    }
}

pub(crate) fn sketch_number(document: &PartDocument, sketch: usize) -> u32 {
    document.sketch_number(sketch).unwrap_or_default()
}

pub(crate) fn of_sketch(document: &PartDocument, sketch: usize) -> Vec<String> {
    vec![format!("sketch {}", sketch_number(document, sketch))]
}

/// Where a step stands in the history as the application counts it, from the
/// number of its operation. One folded into the step just done is that step.
pub(crate) fn step(document: &PartDocument, number: u32) -> usize {
    let history = &document.history;
    history
        .position_of(number)
        .map_or(history.applied(), |position| position + 1)
}

pub(crate) fn of_element(element: Element) -> String {
    match element {
        Element::Point(ORIGIN) => "origin".to_string(),
        Element::Point(PointId(rank)) => format!("point {rank}"),
        Element::Segment(SegmentId(rank)) => format!("line {}", rank + 1),
        Element::Circle(CircleId(rank)) => format!("circle {}", rank + 1),
        Element::Arc(ArcId(rank)) => format!("arc {}", rank + 1),
        Element::Ellipse(EllipseId(rank)) => format!("ellipse {}", rank + 1),
    }
}

/// The element of a sketch that goes by that name, still drawn: its rank is
/// safe to hand to an operation.
pub(crate) fn element(sketch: &Sketch, name: &str) -> Result<Element, Refusal> {
    let element = read_element(name).ok_or_else(|| Refusal::NotAName(name.to_string()))?;
    match is_drawn(sketch, element) {
        true => Ok(element),
        false => Err(Refusal::NotDrawn(name.to_string())),
    }
}

pub(crate) fn segment(sketch: &Sketch, name: &str) -> Result<SegmentId, Refusal> {
    match element(sketch, name)? {
        Element::Segment(segment) => Ok(segment),
        _ => Err(Refusal::NotALine(name.to_string())),
    }
}

pub(crate) fn of_cut(CornerCutId(rank): CornerCutId) -> String {
    format!("cut {}", rank + 1)
}

pub(crate) fn of_axis(axis: SketchAxis) -> String {
    match axis {
        SketchAxis::U => "x axis".to_string(),
        SketchAxis::V => "y axis".to_string(),
    }
}

pub(crate) fn point(sketch: &Sketch, name: &str) -> Result<PointId, Refusal> {
    match element(sketch, name)? {
        Element::Point(point) => Ok(point),
        _ => Err(Refusal::NotAPoint(name.to_string())),
    }
}

/// What a point is asked to be held on: a drawn curve, a corner cut or an axis.
pub(crate) fn curve(sketch: &Sketch, name: &str) -> Result<Curve, Refusal> {
    match name.trim() {
        "x axis" => return Ok(Curve::Axis(SketchAxis::U)),
        "y axis" => return Ok(Curve::Axis(SketchAxis::V)),
        _ => {}
    }
    if let Some(("cut", rank)) = kind_and_number(name) {
        return rank
            .checked_sub(1)
            .map(CornerCutId)
            .filter(|cut| sketch.live_corner_cuts().any(|(id, _)| id == *cut))
            .map(Curve::Cut)
            .ok_or_else(|| Refusal::NotDrawn(name.to_string()));
    }
    match element(sketch, name)? {
        Element::Point(_) => Err(Refusal::NotACurve(name.to_string())),
        drawn => Ok(Curve::Drawn(drawn)),
    }
}

/// The curve a hold is on: the middle of a line is on that line.
pub(crate) fn curve_of(support: Support) -> Curve {
    match support {
        Support::Segment(id) | Support::Middle(id) => Curve::Drawn(Element::Segment(id)),
        Support::Circle(id) => Curve::Drawn(Element::Circle(id)),
        Support::Arc(id) => Curve::Drawn(Element::Arc(id)),
        Support::Ellipse(id) => Curve::Drawn(Element::Ellipse(id)),
        Support::Cut(cut) | Support::CutPoint(cut, _) => Curve::Cut(cut),
        Support::Axis(axis) => Curve::Axis(axis),
    }
}

/// The names of what a sketch holds that it did not before. Ranks are never
/// given twice, so whatever is past the end of the old list is new.
pub(crate) fn made_between(before: Option<&Sketch>, after: &Sketch) -> Vec<String> {
    let known = |count: fn(&Sketch) -> usize| before.map_or(0, count);
    let points = known(|sketch| sketch.points().len()).max(ORIGIN.0 + 1);
    let lines = known(|sketch| sketch.segments().len());
    let circles = known(|sketch| sketch.circles().len());
    let arcs = known(|sketch| sketch.arcs().len());
    let ellipses = known(|sketch| sketch.ellipses().len());
    drawn(after)
        .filter(|element| match element {
            Element::Point(PointId(rank)) => *rank >= points,
            Element::Segment(SegmentId(rank)) => *rank >= lines,
            Element::Circle(CircleId(rank)) => *rank >= circles,
            Element::Arc(ArcId(rank)) => *rank >= arcs,
            Element::Ellipse(EllipseId(rank)) => *rank >= ellipses,
        })
        .map(of_element)
        .collect()
}

fn is_drawn(sketch: &Sketch, element: Element) -> bool {
    drawn(sketch).any(|found| found == element)
}

fn drawn(sketch: &Sketch) -> impl Iterator<Item = Element> + '_ {
    let points = sketch.live_points().map(|(id, _)| Element::Point(id));
    let lines = sketch.live_segments().map(|(id, _)| Element::Segment(id));
    let circles = sketch.live_circles().map(|(id, _)| Element::Circle(id));
    let arcs = sketch.live_arcs().map(|(id, _)| Element::Arc(id));
    let ellipses = sketch.live_ellipses().map(|(id, _)| Element::Ellipse(id));
    points
        .chain(lines)
        .chain(circles)
        .chain(arcs)
        .chain(ellipses)
}

fn read_element(name: &str) -> Option<Element> {
    if name.trim() == "origin" {
        return Some(Element::Point(ORIGIN));
    }
    let (kind, number) = kind_and_number(name)?;
    if kind == "point" {
        return Some(Element::Point(PointId(number)));
    }
    let rank = number.checked_sub(1)?;
    match kind {
        "line" => Some(Element::Segment(SegmentId(rank))),
        "circle" => Some(Element::Circle(CircleId(rank))),
        "arc" => Some(Element::Arc(ArcId(rank))),
        "ellipse" => Some(Element::Ellipse(EllipseId(rank))),
        _ => None,
    }
}

fn kind_and_number(name: &str) -> Option<(&str, usize)> {
    let (kind, number) = name.trim().rsplit_once(' ')?;
    Some((kind.trim_end(), number.parse().ok()?))
}
