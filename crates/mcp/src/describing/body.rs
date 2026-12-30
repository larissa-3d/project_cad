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
    described(document, document.bodies(), |step| {
        document.faces_made_by(step)
    })
}

/// The matter as it stood just before a step, by the names a change of that
/// step takes.
pub(crate) fn body_before(document: &PartDocument, reopened: &StepReopened) -> Value {
    let before = std::slice::from_ref(reopened.body());
    described(document, before, |step| reopened.faces_made_by(step))
}

/// The names run on from one body to the next.
fn described(
    document: &PartDocument,
    bodies: &[Body],
    faces_made_by: impl Fn(u32) -> Vec<usize>,
) -> Value {
    let scale = document.scale();
    let bounds = bodies
        .iter()
        .filter_map(Body::bounds)
        .reduce(|(low, high), (lower, higher)| (low.min(lower), high.max(higher)));
    let made_by = steps_by_face(document, faces_made_by);
    json!({
        "volume": bodies.iter().map(|body| volume(body, scale)).sum::<f64>(),
        "bodies": bodies.iter().filter(|body| !body.is_empty()).count(),
        "closed": bodies.iter().all(Body::is_closed),
        "from": bounds.map(|(low, _)| vector(low * scale)),
        "to": bounds.map(|(_, high)| vector(high * scale)),
        "size": bounds.map(|(low, high)| vector((high - low) * scale)),
        "faces": faces(bodies, scale, &made_by),
        "edges": edges(bodies, scale),
        "corners": standing(bodies, scale),
    })
}

fn faces(bodies: &[Body], scale: f64, made_by: &BTreeMap<usize, usize>) -> Vec<Value> {
    bodies
        .iter()
        .flat_map(|body| body.faces().into_iter().map(move |face| (body, face)))
        .enumerate()
        .map(|(rank, (body, face))| {
            let point = body.point_on(face);
            json!({
                "name": of_face(rank),
                "kind": body.kind_of(face).map(kind),
                "point": point.map(|point| vector(point.at * scale)),
                "normal": point.map(|point| vector(point.normal)),
                "area": body.area_of(face).map(|area| area * scale * scale),
                "step": made_by.get(&face),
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
    history
        .in_effect()
        .filter_map(|(position, _)| history.number_at(position))
        .flat_map(|number| {
            let step = steps::of(document, number);
            let made = faces_made_by(number);
            made.into_iter().map(move |face| (face, step))
        })
        .collect()
}

fn edges(bodies: &[Body], scale: f64) -> Vec<Value> {
    let mut said = Vec::new();
    let mut faces_before = 0;
    for body in bodies {
        let numbers = body.faces();
        for edge in body.edges() {
            let [from, to] = edge.ends.map(|end| vector(end * scale));
            let between: Vec<String> = edge
                .between
                .iter()
                .filter_map(|face| numbers.binary_search(face).ok())
                .map(|rank| of_face(faces_before + rank))
                .collect();
            said.push(json!({
                "name": of_edge(said.len()),
                "from": from,
                "to": to,
                "length": edge.length * scale,
                "faces": between,
            }));
        }
        faces_before += numbers.len();
    }
    said
}

fn standing(bodies: &[Body], scale: f64) -> Vec<Value> {
    bodies
        .iter()
        .flat_map(corners)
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
        FaceKind::FreeForm => "free_form",
    }
}
