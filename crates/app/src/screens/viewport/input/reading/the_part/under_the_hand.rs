//! What of the part lies under the hand for the measure: a vertex in sight
//! within reach on screen, else an edge, else the face of what is drawn the ray
//! meets, taken back to the part's own. The vertex is read on screen, never
//! off the face met: at a corner the ray meets one of the faces standing
//! there, and says nothing of the corner.

use larissa_part::PartDocument;
use larissa_solid::Element;

use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::input::edges::{edge_under, vertex_under};
use crate::screens::viewport::matter::{drawn_under, seen};
use crate::screens::viewport::{ViewportState, to_ndc};

/// A vertex or an edge, which a second pick measures a distance to, or a face.
pub(super) enum Picked {
    Element(Element),
    Face(usize),
}

pub(super) fn under_the_hand(
    state: &ViewportState,
    (editor, document): (&SketchEditor, &PartDocument),
    at: egui::Pos2,
    rect: egui::Rect,
) -> Option<Picked> {
    let part = document.body();
    if let Some(vertex) = vertex_under(state, part, at, rect) {
        return Some(Picked::Element(Element::Vertex(vertex)));
    }
    if let Some(edge) = edge_under(state, part, at, rect) {
        return Some(Picked::Element(Element::Edge(edge)));
    }
    let drawn = seen(state, editor, document)?;
    let (origin, direction) = state.camera.ray(to_ndc(at, rect), rect.aspect_ratio());
    let (piece, hit) = drawn_under(&drawn, origin.as_dvec3(), direction.as_dvec3())?;
    std::iter::successors(Some(hit.face), |&face| piece.parted_from(face))
        .find(|&face| part.has_face(face))
        .map(Picked::Face)
}
