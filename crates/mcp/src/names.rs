//! What a model calls things by, both ways: the names the application shows
//! them under, in English. A line, a circle, an arc or an ellipse counts from
//! one there; a point counts from the origin, which is the point before the
//! first.

use larissa_part::PartDocument;
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, CornerCutId, CutPoint, DimensionTarget, Element, EllipseId,
    PointId, RulePick, SegmentId, Selection, Sketch, SketchAxis, Support,
};

use serde_json::Value;

use crate::not_held::Unheld;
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
    let mut numbered = (0..).map_while(|rank| Some((rank, document.sketch_number(rank)?)));
    let found = numbered.find(|(_, found)| *found == number);
    let step = found.and_then(|(rank, _)| document.step_of_sketch(rank));
    if step.is_some_and(|step| document.comes_later(step)) {
        return Err(Unheld::ComesLater(format!("sketch {number}")).into());
    }
    standing_sketches(document)
        .find(|rank| document.sketch_number(*rank) == Some(number))
        .ok_or_else(|| Refusal::NoSuchSketch {
            number,
            standing: numbers_of_sketches(document),
        })
}

/// The ranks of the sketches there are, one out of effect keeping its own.
pub(crate) fn standing_sketches(document: &PartDocument) -> impl Iterator<Item = usize> {
    (0..document.sketches().len()).filter(|rank| document.has_sketch(*rank))
}

fn numbers_of_sketches(document: &PartDocument) -> String {
    let numbers: Vec<String> = standing_sketches(document)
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

/// A point a cut offers, which no point of the drawing need stand on.
pub(crate) fn of_cut_point(cut: CornerCutId, at: CutPoint) -> String {
    let which = match at {
        CutPoint::Centre => "centre",
        CutPoint::First => "first",
        CutPoint::Second => "second",
    };
    format!("{} {which}", of_cut(cut))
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
    if let Some(cut) = cut(sketch, name)? {
        return Ok(Curve::Cut(cut));
    }
    match element(sketch, name)? {
        Element::Point(_) => Err(Refusal::NotACurve(name.to_string())),
        drawn => Ok(Curve::Drawn(drawn)),
    }
}

/// The corner cut of that name, or nothing when the name is of another kind.
fn cut(sketch: &Sketch, name: &str) -> Result<Option<CornerCutId>, Refusal> {
    let Some(("cut", number)) = kind_and_number(name) else {
        return Ok(None);
    };
    number
        .checked_sub(1)
        .map(CornerCutId)
        .filter(|cut| sketch.live_corner_cuts().any(|(id, _)| id == *cut))
        .map(Some)
        .ok_or_else(|| Refusal::NotDrawn(name.to_string()))
}

/// A corner cut that stands, by its name.
pub(crate) fn corner_cut(sketch: &Sketch, name: &str) -> Result<CornerCutId, Refusal> {
    cut(sketch, name)?.ok_or_else(|| Refusal::NotACut(name.to_string()))
}

/// The point of a corner cut that goes by that name, or nothing when the name
/// is of another kind.
pub(crate) fn cut_point(
    sketch: &Sketch,
    name: &str,
) -> Result<Option<(CornerCutId, CutPoint)>, Refusal> {
    let Some((of, which)) = name.trim().rsplit_once(' ') else {
        return Ok(None);
    };
    let at = match which {
        "centre" | "center" => CutPoint::Centre,
        "first" => CutPoint::First,
        "second" => CutPoint::Second,
        _ => return Ok(None),
    };
    let Some(cut) = cut(sketch, of)? else {
        return Ok(None);
    };
    match sketch.cut_point(cut, at) {
        Some(_) => Ok(Some((cut, at))),
        None => Err(Refusal::NoSuchCutPoint(name.to_string())),
    }
}

/// What a rule or a dimension is asked of: anything drawn, a point a cut
/// offers, or an axis.
pub(crate) fn pick(sketch: &Sketch, name: &str) -> Result<RulePick, Refusal> {
    match name.trim() {
        "x axis" => return Ok(RulePick::Axis(SketchAxis::U)),
        "y axis" => return Ok(RulePick::Axis(SketchAxis::V)),
        _ => {}
    }
    if let Some((cut, at)) = cut_point(sketch, name)? {
        return Ok(RulePick::CutPoint(cut, at));
    }
    match cut(sketch, name)? {
        Some(cut) => Ok(RulePick::CutCurve(cut)),
        None => element(sketch, name).map(RulePick::Element),
    }
}

/// Dimensions and rules have no rank of their own: they are numbered as the
/// sketch lists them now, and the numbers close up when one goes.
pub(crate) fn of_dimension(rank: usize) -> String {
    format!("dimension {}", rank + 1)
}

pub(crate) fn of_rule(rank: usize) -> String {
    format!("rule {}", rank + 1)
}

pub(crate) fn dimension(sketch: &Sketch, name: &str) -> Result<DimensionTarget, Refusal> {
    let Some(("dimension", number)) = kind_and_number(name) else {
        return Err(Refusal::NotADimension(name.to_string()));
    };
    number
        .checked_sub(1)
        .and_then(|rank| sketch.dimensions().get(rank))
        .map(|dimension| dimension.target)
        .ok_or_else(|| Refusal::NotDrawn(name.to_string()))
}

/// The name of something selected in a sketch, or nothing when it is gone.
pub(crate) fn of_selection(sketch: &Sketch, selection: &Selection) -> Option<String> {
    match selection {
        Selection::Element(element) => is_drawn(sketch, *element).then(|| of_element(*element)),
        Selection::Cut(cut) => sketch
            .live_corner_cuts()
            .any(|(id, _)| id == *cut)
            .then(|| of_cut(*cut)),
        Selection::Dimension(target) => {
            let mut laid = sketch.dimensions().iter();
            laid.position(|laid| laid.target == *target)
                .map(of_dimension)
        }
        Selection::Rule(rule) => {
            let mut held = sketch.constraints().iter();
            held.position(|held| held == rule).map(of_rule)
        }
    }
}

/// Anything of a sketch that can be erased.
pub(crate) fn erasable(sketch: &Sketch, name: &str) -> Result<Selection, Refusal> {
    match kind_and_number(name) {
        Some(("dimension", _)) => return dimension(sketch, name).map(Selection::Dimension),
        Some(("rule", number)) => {
            return number
                .checked_sub(1)
                .and_then(|rank| sketch.constraints().get(rank))
                .map(|rule| Selection::Rule(*rule))
                .ok_or_else(|| Refusal::NotDrawn(name.to_string()));
        }
        _ => {}
    }
    if let Some(cut) = cut(sketch, name)? {
        return Ok(Selection::Cut(cut));
    }
    match element(sketch, name)? {
        Element::Point(ORIGIN) => Err(Refusal::OriginStays),
        drawn => Ok(Selection::Element(drawn)),
    }
}

/// Anything of a sketch that stands on points, and so can be moved.
pub(crate) fn movable(sketch: &Sketch, name: &str) -> Result<Selection, Refusal> {
    match erasable(sketch, name)? {
        Selection::Dimension(_) | Selection::Rule(_) => Err(Refusal::NotAName(name.to_string())),
        stands => Ok(stands),
    }
}

/// What a mirror lies across or a pattern runs along: a line, or an axis of
/// the sketch.
pub(crate) fn line_or_axis(sketch: &Sketch, name: &str) -> Result<ChosenAxis, Refusal> {
    match name.trim() {
        "x axis" => return Ok(ChosenAxis::Sketch(SketchAxis::U)),
        "y axis" => return Ok(ChosenAxis::Sketch(SketchAxis::V)),
        _ => {}
    }
    match element(sketch, name)? {
        Element::Segment(line) => Ok(ChosenAxis::Trait(line)),
        _ => Err(Refusal::NotAnAxis(name.to_string())),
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

/// The points a sketch had before that what was `made` in it since stands on,
/// as an end, a centre, or by one of the rules laid with it.
pub(crate) fn joined(
    before: &Sketch,
    after: &Sketch,
    made: &[String],
    held: &[Value],
) -> Vec<String> {
    let drawn: Vec<Selection> = made
        .iter()
        .filter_map(|name| read_element(name))
        .map(Selection::Element)
        .collect();
    let mut points = after.points_stood_on(&drawn);
    let ruled = held.iter().filter_map(|rule| rule["of"].as_array());
    points.extend(
        ruled
            .flatten()
            .filter_map(|name| match read_element(name.as_str()?)? {
                Element::Point(point) => Some(point),
                _ => None,
            }),
    );
    let mut said = Vec::new();
    for point in points {
        let name = of_element(Element::Point(point));
        if point.0 < before.points().len() && !said.contains(&name) {
            said.push(name);
        }
    }
    said
}

fn is_drawn(sketch: &Sketch, element: Element) -> bool {
    drawn(sketch).any(|found| found == element)
}

pub(crate) fn drawn(sketch: &Sketch) -> impl Iterator<Item = Element> + '_ {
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

pub(crate) fn kind_and_number(name: &str) -> Option<(&str, usize)> {
    let (kind, number) = name.trim().rsplit_once(' ')?;
    Some((kind.trim_end(), number.parse().ok()?))
}
