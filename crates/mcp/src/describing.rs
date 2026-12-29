//! A sketch as a model reads it: what is drawn, by the names the commands use,
//! in millimetres, and what holds it.

use larissa_part::PartDocument;
use larissa_sketch::{Constraint, Element, PointId, SegmentId, Sketch};
use serde_json::{Value, json};

use crate::areas::inside;
use crate::names::{of_dimension, of_element, of_rule, sketch_number};

mod body;
mod copies;
mod cuts;
mod kinds;
mod part;
pub(crate) mod rules;
mod sections;
mod space;
mod told;
mod variables;

pub(crate) use body::{body, body_before};
pub(crate) use kinds::of as kind_of;
pub(crate) use part::part;
pub(crate) use sections::cut_of;
pub(crate) use space::{plane, vector};
pub(crate) use told::told;
pub(crate) use variables::variables;

pub(crate) fn sketch(document: &PartDocument, rank: usize) -> Value {
    let drawing = &document.sketches()[rank];
    let scale = document.scale();
    json!({
        "sketch": sketch_number(document, rank),
        "plane": plane(document, rank),
        "points": points(drawing, scale),
        "lines": lines(drawing),
        "circles": circles(drawing, scale),
        "arcs": arcs(drawing, scale),
        "ellipses": ellipses(drawing),
        "cuts": cuts::cuts(document, rank),
        "patterns": copies::patterns(document, rank),
        "mirrors": copies::mirrors(document, rank),
        "areas": areas(drawing, scale),
        "dimensions": dimensions(document, rank),
        "rules": rules(drawing),
        "degrees_of_freedom": drawing.freedom(scale).degrees_of_freedom,
        "of_which_grips": drawing.grips_left_free(),
    })
}

fn point(id: PointId) -> String {
    of_element(Element::Point(id))
}

fn line(id: SegmentId) -> String {
    of_element(Element::Segment(id))
}

fn points(drawing: &Sketch, scale: f64) -> Vec<Value> {
    drawing
        .live_points()
        .map(|(id, at)| json!({"name": point(id), "x": at.x * scale, "y": at.y * scale}))
        .collect()
}

fn lines(drawing: &Sketch) -> Vec<Value> {
    drawing
        .live_segments()
        .map(|(id, segment)| {
            json!({
                "name": line(id),
                "from": point(segment.start),
                "to": point(segment.end),
                "construction": segment.construction,
            })
        })
        .collect()
}

fn circles(drawing: &Sketch, scale: f64) -> Vec<Value> {
    drawing
        .live_circles()
        .map(|(id, circle)| {
            json!({
                "name": of_element(Element::Circle(id)),
                "center": point(circle.center),
                "radius": circle.radius * scale,
                "construction": circle.construction,
            })
        })
        .collect()
}

fn arcs(drawing: &Sketch, scale: f64) -> Vec<Value> {
    drawing
        .live_arcs()
        .map(|(id, arc)| {
            let reach = drawing.point(arc.center).distance(drawing.point(arc.start));
            json!({
                "name": of_element(Element::Arc(id)),
                "center": point(arc.center),
                "start": point(arc.start),
                "end": point(arc.end),
                "radius": reach * scale,
                "sweep_degrees": drawing.arc_sweep(id).to_degrees(),
                "construction": arc.construction,
            })
        })
        .collect()
}

fn ellipses(drawing: &Sketch) -> Vec<Value> {
    drawing
        .live_ellipses()
        .map(|(id, ellipse)| {
            let mut said = json!({
                "name": of_element(Element::Ellipse(id)),
                "center": point(ellipse.center),
                "first_axis": line(ellipse.first),
                "second_axis": line(ellipse.second),
                "construction": ellipse.construction,
            });
            // Only one cut open has ends.
            if let Some((start, end)) = drawing.ellipse_ends(id) {
                said["start"] = json!(point(start));
                said["end"] = json!(point(end));
            }
            said
        })
        .collect()
}

/// Each closed area with a place inside it, which is how a later command names
/// it.
fn areas(drawing: &Sketch, scale: f64) -> Vec<Value> {
    drawing
        .regions()
        .iter()
        .filter_map(|region| {
            let inside = inside(region)?;
            Some(json!({
                "inside": {"x": inside.x * scale, "y": inside.y * scale},
                "area": region.area() * scale * scale,
            }))
        })
        .collect()
}

/// The value of a readout is what the drawing measures now, as the application
/// shows it: the one kept with it is of when it was laid.
fn dimensions(document: &PartDocument, sketch: usize) -> Vec<Value> {
    let drawing = &document.sketches()[sketch];
    let scale = document.scale();
    drawing
        .dimensions()
        .iter()
        .enumerate()
        .map(|(rank, dimension)| {
            let target = dimension.target;
            let (kind, of) = rules::target(target);
            let measured = document.measured(sketch, target);
            let at = drawing
                .written_at(target)
                .map(|at| json!({"x": at.x * scale, "y": at.y * scale}));
            let mut said = json!({
                "name": of_dimension(rank),
                "dimension": kind,
                "of": of,
                "value": measured.filter(|_| dimension.driven).unwrap_or(dimension.value),
                "driven": dimension.driven,
                "at": at,
            });
            if let Some(formula) = document.formula_of(sketch, target) {
                said["formula"] = json!(formula);
            }
            said
        })
        .collect()
}

fn rules(drawing: &Sketch) -> Vec<Value> {
    rules_where(drawing, |_| true)
}

/// The rules a sketch holds that it did not before, as they are described.
pub(crate) fn rules_laid_since(before: &Sketch, after: &Sketch) -> Vec<Value> {
    rules_where(after, |rule| !before.constraints().contains(rule))
}

fn rules_where(drawing: &Sketch, told: impl Fn(&Constraint) -> bool) -> Vec<Value> {
    drawing
        .constraints()
        .iter()
        .enumerate()
        .filter(|(_, constraint)| told(constraint))
        .map(|(rank, constraint)| {
            let (rule, of) = rules::rule(*constraint);
            json!({"name": of_rule(rank), "rule": rule, "of": of})
        })
        .collect()
}
