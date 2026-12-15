//! A solid read from a file held to the way its faces face: matter behind
//! each face, which the kernel's own winding finds a little behind a point
//! inside it. A face the file writes facing into its solid — its sense
//! turned against its loops and its neighbours' — is no body to read, even
//! where the kernel builds one, and a body enclosing no matter is none
//! either.

use crate::brep::Body;

/// How many of the kernel's tolerances behind a face its matter is sought:
/// far enough to stand on one side of it, near enough to stand on that side
/// of no other face.
const BEHIND: f64 = 1e4;

/// The first face, by the rank its first number gives it in the listing,
/// that the kernel finds no matter behind; the first of all where the body
/// encloses none. None where every face it can tell faces out of its matter.
pub(super) fn inside_out(body: &Body) -> Option<usize> {
    let eps = body.scale.eps();
    for face in body.face_ids() {
        let lying = body.face(face);
        let Ok(Some(at)) = body.point_inside(face) else {
            continue;
        };
        let surface = body.surface(lying.surface);
        let outward = if lying.flipped { -1.0 } else { 1.0 };
        let behind = surface.point(at) - surface.normal(at) * (outward * BEHIND * eps);
        if body.winding(behind, eps).is_ok_and(|winding| winding != 1) {
            return lying.numbers.first().map(|&rank| rank as usize);
        }
    }
    let first = body.face_ids().next().map(|face| body.face(face));
    (body.volume() <= 0.0)
        .then(|| {
            first
                .and_then(|face| face.numbers.first())
                .map(|&rank| rank as usize)
        })
        .flatten()
}
