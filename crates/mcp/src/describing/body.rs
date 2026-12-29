//! The matter of the part, face by face, edge by edge and corner by corner.

use std::collections::BTreeMap;

use larissa_part::{PartDocument, StepReopened};
use larissa_solid::{Body, FaceKind};
use serde_json::{Value, json};

use super::space::vector;
use crate::body_names::{corners, of_corner, of_edge, of_face};
use crate::matter::volume;
use crate::steps;

pub(crate) fn body(document: &PartDocument) -> Value {
    described(document, document.body(), |step| {
        document.faces_made_by(step)
    })
}

/// The matter as it stood just before a step, by the names a change of that
/// step takes.
pub(crate) fn body_before(document: &PartDocument, reopened: &StepReopened) -> Value {
    described(document, reopened.body(), |step| {
        reopened.faces_made_by(step)
    })
}

fn described(
    document: &PartDocument,
    body: &Body,
    faces_made_by: impl Fn(u32) -> Vec<usize>,
) -> Value {
    let scale = document.scale();
    let bounds = body.bounds();
    let numbers = body.faces();
    let made_by = steps_by_face(document, faces_made_by);
    json!({
        "volume": volume(body, scale),
        "from": bounds.map(|(low, _)| vector(low * scale)),
        "to": bounds.map(|(_, high)| vector(high * scale)),
        "size": bounds.map(|(low, high)| vector((high - low) * scale)),
        "faces": faces(body, scale, &numbers, &made_by),
        "edges": edges(body, scale, &numbers),
        "corners": standing(body, scale),
    })
}

fn faces(
    body: &Body,
    scale: f64,
    numbers: &[usize],
    made_by: &BTreeMap<usize, usize>,
) -> Vec<Value> {
    numbers
        .iter()
        .enumerate()
        .map(|(rank, face)| {
            let point = body.point_on(*face);
            json!({
                "name": of_face(rank),
                "kind": body.kind_of(*face).map(kind),
                "point": point.map(|point| vector(point.at * scale)),
                "normal": point.map(|point| vector(point.normal)),
                "area": body.area_of(*face).map(|area| area * scale * scale),
                "step": made_by.get(face),
            })
        })
        .collect()
}

/// The step that made each face. One lying on faces of two steps goes by the
/// number of the earlier, which is the step it is given to.
fn steps_by_face(
    document: &PartDocument,
    faces_made_by: impl Fn(u32) -> Vec<usize>,
) -> BTreeMap<usize, usize> {
    let history = &document.history;
    (0..history.applied())
        .filter_map(|position| history.number_at(position))
        .flat_map(|number| {
            let step = steps::of(document, number);
            let made = faces_made_by(number);
            made.into_iter().map(move |face| (face, step))
        })
        .collect()
}

fn edges(body: &Body, scale: f64, numbers: &[usize]) -> Vec<Value> {
    body.edges()
        .into_iter()
        .enumerate()
        .map(|(rank, edge)| {
            let [from, to] = edge.ends.map(|end| vector(end * scale));
            let between: Vec<String> = edge
                .between
                .iter()
                .filter_map(|face| numbers.binary_search(face).ok())
                .map(of_face)
                .collect();
            json!({
                "name": of_edge(rank),
                "from": from,
                "to": to,
                "length": edge.length * scale,
                "faces": between,
            })
        })
        .collect()
}

fn standing(body: &Body, scale: f64) -> Vec<Value> {
    corners(body)
        .iter()
        .enumerate()
        .map(|(rank, corner)| json!({"name": of_corner(rank), "at": vector(corner.point * scale)}))
        .collect()
}

fn kind(kind: FaceKind) -> &'static str {
    match kind {
        FaceKind::Flat => "flat",
        FaceKind::Cylinder => "cylinder",
        FaceKind::Cone => "cone",
        FaceKind::Sphere => "sphere",
        FaceKind::Torus => "torus",
        FaceKind::Elliptic => "elliptic",
    }
}
