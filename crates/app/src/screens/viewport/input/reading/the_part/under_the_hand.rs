//! What of the part lies under the hand for the measure: a vertex in sight
//! within reach on screen, else an edge, else the face the ray meets. The
//! vertex is read on screen, never off the face met: at a corner the ray meets
//! one of the faces standing there, and says nothing of the corner.

use larissa_solid::{Body, Element, VertexName};

use crate::screens::viewport::input::edges::{edge_under, in_sight};
use crate::screens::viewport::render::to_screen;
use crate::screens::viewport::{EDGE_REACH, ViewportState, to_ndc};

/// A vertex or an edge, which a second pick measures a distance to, or a face.
pub(super) enum Picked {
    Element(Element),
    Face(usize),
}

pub(super) fn under_the_hand(
    state: &ViewportState,
    body: &Body,
    at: egui::Pos2,
    rect: egui::Rect,
) -> Option<Picked> {
    if let Some(vertex) = vertex_under(state, body, at, rect) {
        return Some(Picked::Element(Element::Vertex(vertex)));
    }
    if let Some(edge) = edge_under(state, body, at, rect) {
        return Some(Picked::Element(Element::Edge(edge)));
    }
    let (origin, direction) = state.camera.ray(to_ndc(at, rect), rect.aspect_ratio());
    body.ray_hit(origin.as_dvec3(), direction.as_dvec3())
        .map(|hit| Picked::Face(hit.face))
}

/// The vertex nearest the hand on screen, within the reach an edge is picked
/// at, that nothing of the part hides.
fn vertex_under(
    state: &ViewportState,
    body: &Body,
    at: egui::Pos2,
    rect: egui::Rect,
) -> Option<VertexName> {
    let view_projection = state.camera.view_projection(rect.aspect_ratio());
    let mut within: Vec<_> = body
        .drawn_vertices()
        .into_iter()
        .filter_map(|vertex| {
            let seen = to_screen(vertex.point, view_projection, rect)?;
            let distance = seen.distance(at);
            (distance <= EDGE_REACH).then_some((distance, vertex, seen))
        })
        .collect();
    within.sort_by(|one, other| one.0.total_cmp(&other.0));
    within
        .into_iter()
        .find(|(_, vertex, seen)| in_sight(state, body, Some(*seen), vertex.point, rect))
        .map(|(_, vertex, _)| vertex.name)
}
