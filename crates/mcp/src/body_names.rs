//! What the faces and the edges of the part are called, both ways: their rank
//! among those of the part as it stands, counted from one. A change of the part
//! may give a name to another, which is why they are read again after each.

use larissa_solid::{Body, EdgeName};

use crate::names::kind_and_number;
use crate::refusal::Refusal;

pub(crate) fn of_face(rank: usize) -> String {
    format!("face {}", rank + 1)
}

pub(crate) fn of_edge(rank: usize) -> String {
    format!("edge {}", rank + 1)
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
