//! The matter of the part, face by face and edge by edge.

use std::collections::BTreeMap;

use larissa_part::PartDocument;
use larissa_solid::FaceKind;
use serde_json::{Value, json};

use super::space::vector;
use crate::body_names::{of_edge, of_face};
use crate::matter::volume;
use crate::names;

pub(crate) fn body(document: &PartDocument) -> Value {
    let scale = document.scale();
    let bounds = document.body().bounds();
    let numbers = document.body().faces();
    json!({
        "volume": volume(document),
        "from": bounds.map(|(low, _)| vector(low * scale)),
        "to": bounds.map(|(_, high)| vector(high * scale)),
        "size": bounds.map(|(low, high)| vector((high - low) * scale)),
        "faces": faces(document, &numbers),
        "edges": edges(document, &numbers),
    })
}

fn faces(document: &PartDocument, numbers: &[usize]) -> Vec<Value> {
    let (body, scale) = (document.body(), document.scale());
    let made_by = steps_by_face(document);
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
fn steps_by_face(document: &PartDocument) -> BTreeMap<usize, usize> {
    let history = &document.history;
    (0..history.applied())
        .filter_map(|position| history.number_at(position))
        .flat_map(|number| {
            let step = names::step(document, number);
            let made = document.faces_made_by(number);
            made.into_iter().map(move |face| (face, step))
        })
        .collect()
}

fn edges(document: &PartDocument, numbers: &[usize]) -> Vec<Value> {
    let scale = document.scale();
    document
        .body()
        .edges()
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
