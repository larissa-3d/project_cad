//! What of the part lies under the hand for the measure: a vertex in sight
//! within reach on screen, else an edge, else the face of what is drawn the ray
//! meets, the side of a section drawn see-through letting it through, taken
//! back to the part's own. The vertex is read on screen, never off the face
//! met: at a corner the ray meets one of the faces standing there, and says
//! nothing of the corner.

use larissa_part::PartDocument;
use larissa_solid::Body;

use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::input::edges::{Sight, edge_under, vertex_under};
use crate::screens::viewport::input::planes::lies_on_the_cut;
use crate::screens::viewport::matter::{Met, SeeThroughSide, met_on_the_part, seen};
use crate::screens::viewport::part_measure::Under;
use crate::screens::viewport::{ViewportState, to_ndc};

/// `part` is the body drawn, which every number found here belongs to.
pub(super) fn under_the_hand(
    state: &ViewportState,
    (editor, document): (&SketchEditor, &PartDocument),
    part: &Body,
    (at, rect): (egui::Pos2, egui::Rect),
) -> Option<Under> {
    if let Some(sight) = Sight::of(state, part) {
        if let Some(vertex) = vertex_under(&sight, at, rect) {
            let (name, at) = (vertex.name, vertex.point);
            return Some(Under::Vertex { name, at });
        }
        if let Some(edge) = edge_under(&sight, at, rect) {
            return Some(Under::Edge(edge));
        }
    }
    let drawn = seen(state, editor, document)?;
    let (origin, direction) = state.camera.ray(to_ndc(at, rect), rect.aspect_ratio());
    let ray = (origin.as_dvec3(), direction.as_dvec3());
    let on_the_cut = |at, normal| lies_on_the_cut(state, at, normal);
    let side = SeeThroughSide::LetsThePickThrough;
    let (face, distance, piece, face_drawn) =
        match met_on_the_part(&drawn, part, ray, on_the_cut, side)? {
            Met::Part { own, piece, drawn } => (Some(own.face), own.distance, piece, drawn.face),
            Met::Curved(piece, hit) => {
                let own = std::iter::successors(Some(hit.face), |&face| piece.parted_from(face))
                    .find(|&face| part.has_face(face));
                (own, hit.distance, piece, hit.face)
            }
            Met::Drawn(..) | Met::Nothing => return None,
        };
    Some(Under::Face {
        face: face?,
        at: ray.0 + ray.1 * distance,
        drawn: piece.triangles_of(face_drawn).collect(),
    })
}
