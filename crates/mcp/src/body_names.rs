//! What the faces, the edges and the corners of the part are called, both ways: their rank
//! among those of the part as it stands, counted from one. A change of the part
//! may give a name to another, which is why they are read again after each.

use larissa_solid::{Body, DrawnVertex, EdgeName, Element};

use crate::names::kind_and_number;
use crate::pictures::Thing;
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

/// Something of the matter a model names to measure it, and which of the bodies
/// of the part has it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Named {
    Face(usize, usize),
    Element(usize, Element),
}

/// What a name is of, among all the bodies of the part: the ranks run on from
/// one to the next.
pub(crate) fn named(bodies: &[Body], name: &str) -> Result<Named, Refusal> {
    match kind_and_number(name) {
        Some(("face", _)) => rank("face", name)
            .and_then(|rank| nth(bodies, rank, Body::faces))
            .map(|(body, face)| Named::Face(body, face))
            .ok_or_else(|| Refusal::NoSuchFace(name.to_string())),
        Some(("edge", _)) => rank("edge", name)
            .and_then(|rank| nth(bodies, rank, Body::edge_names))
            .map(|(body, edge)| Named::Element(body, Element::Edge(edge)))
            .ok_or_else(|| Refusal::NoSuchEdge(name.to_string())),
        Some(("corner", _)) => rank("corner", name)
            .and_then(|rank| nth(bodies, rank, corners))
            .map(|(body, corner)| Named::Element(body, Element::Vertex(corner.name)))
            .ok_or_else(|| Refusal::NoSuchCorner(name.to_string())),
        _ => Err(Refusal::NotOfTheBody(name.to_string())),
    }
}

/// The same, as it is pointed at on a picture.
pub(crate) fn thing(bodies: &[Body], name: &str) -> Result<Thing, Refusal> {
    Ok(match named(bodies, name)? {
        Named::Face(body, face) => Thing::Face { body, face },
        Named::Element(body, Element::Edge(edge)) => Thing::Edge { body, edge },
        Named::Element(body, Element::Vertex(corner)) => Thing::Corner { body, corner },
    })
}

/// What a face, an edge or a corner is called, or nothing when it is gone, as
/// for a dimension, which is not of the matter.
pub(crate) fn of_thing(bodies: &[Body], thing: &Thing) -> Option<String> {
    match thing {
        Thing::Face { body, face } => {
            rank_of(bodies, *body, Body::faces, |found| found == face).map(of_face)
        }
        Thing::Edge { body, edge } => {
            rank_of(bodies, *body, Body::edge_names, |found| found == edge).map(of_edge)
        }
        Thing::Corner { body, corner } => {
            rank_of(bodies, *body, corners, |found| found.name == *corner).map(of_corner)
        }
        Thing::Dimension { .. } => None,
    }
}

/// The rank of something of that body among those of all, as [`nth`] counts.
fn rank_of<T>(
    bodies: &[Body],
    body: usize,
    listed: impl Fn(&Body) -> Vec<T>,
    is_it: impl Fn(&T) -> bool,
) -> Option<usize> {
    let rank = listed(bodies.get(body)?).iter().position(is_it)?;
    let before = bodies[..body].iter().map(|body| listed(body).len());
    Some(before.sum::<usize>() + rank)
}

fn nth<T>(bodies: &[Body], rank: usize, listed: impl Fn(&Body) -> Vec<T>) -> Option<(usize, T)> {
    let mut before = rank;
    for (body, listed) in bodies.iter().map(listed).enumerate() {
        match before.checked_sub(listed.len()) {
            Some(left) => before = left,
            None => return listed.into_iter().nth(before).map(|found| (body, found)),
        }
    }
    None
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
