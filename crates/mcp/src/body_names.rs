//! What the faces, the edges and the corners of the part are called, both ways: their rank
//! among those of the part as it stands, counted from one. A change of the part
//! may give a name to another, which is why they are read again after each.

use larissa_solid::{Body, DrawnVertex, EdgeName, Element};

use crate::names::kind_and_number;
use crate::refusal::Refusal;

pub(crate) fn of_face(rank: usize) -> String {
    format!("face {}", rank + 1)
}

pub(crate) fn of_edge(rank: usize) -> String {
    format!("edge {}", rank + 1)
}

pub(crate) fn of_corner(rank: usize) -> String {
    format!("corner {}", rank + 1)
}

/// The corners of the part in the order of their names, those a click can take.
pub(crate) fn corners(body: &Body) -> Vec<DrawnVertex> {
    let mut corners = body.drawn_vertices();
    corners.sort_by(|one, other| one.name.cmp(&other.name));
    corners
}

/// Something of the matter a model names to measure it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Named {
    Face(usize),
    Element(Element),
}

pub(crate) fn named(body: &Body, name: &str) -> Result<Named, Refusal> {
    match kind_and_number(name) {
        Some(("face", _)) => face(body, name).map(Named::Face),
        Some(("edge", _)) => rank("edge", name)
            .and_then(|rank| body.edge_names().get(rank).cloned())
            .map(|edge| Named::Element(Element::Edge(edge)))
            .ok_or_else(|| Refusal::NoSuchEdge(name.to_string())),
        Some(("corner", _)) => rank("corner", name)
            .and_then(|rank| corners(body).get(rank).cloned())
            .map(|corner| Named::Element(Element::Vertex(corner.name)))
            .ok_or_else(|| Refusal::NoSuchCorner(name.to_string())),
        _ => Err(Refusal::NotOfTheBody(name.to_string())),
    }
}

/// The number the part gives the face of that name.
pub(crate) fn face(body: &Body, name: &str) -> Result<usize, Refusal> {
    rank("face", name)
        .and_then(|rank| body.faces().get(rank).copied())
        .ok_or_else(|| Refusal::NoSuchFace(name.to_string()))
}

/// The edges of those names, none named twice.
pub(crate) fn edges(body: &Body, names: &[String]) -> Result<Vec<EdgeName>, Refusal> {
    let standing = body.edge_names();
    let mut found: Vec<EdgeName> = Vec::with_capacity(names.len());
    for name in names {
        let edge = rank("edge", name)
            .and_then(|rank| standing.get(rank))
            .ok_or_else(|| Refusal::NoSuchEdge(name.clone()))?;
        if found.contains(edge) {
            return Err(Refusal::EdgeTwice(name.clone()));
        }
        found.push(edge.clone());
    }
    Ok(found)
}

fn rank(kind: &str, name: &str) -> Option<usize> {
    kind_and_number(name)
        .filter(|(found, _)| *found == kind)
        .and_then(|(_, number)| number.checked_sub(1))
}
