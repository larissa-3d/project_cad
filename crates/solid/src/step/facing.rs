//! A solid read from a file held to the way its faces face: matter behind
//! each face, which the kernel's own winding finds a little behind a point
//! inside it. A face the file writes facing into its solid — its sense
//! turned against its loops and its neighbours' — is no body to read, even
//! where the kernel builds one, and a body enclosing no matter is none
//! either.

use crate::brep::{Body, Scale};

/// How many of the kernel's tolerances behind a face its matter is sought
/// at most: far enough to stand on one side of it.
const BEHIND: f64 = 1e4;

/// The first face, by the rank its first number gives it in the listing,
/// that the kernel finds no matter behind; the first of all where the body
/// encloses none. None where every face it can tell faces out of its matter.
///
/// The matter is sought halfway to the next face the line along the face's
/// normal passes through behind it, so that a sheet thinner than the step
/// is never stepped across, wherever it stands; where the kernel cannot
/// follow that line, at the step alone, and a face whose winding there ties
/// is left untold.
///
/// The tolerance is that of the body's reach, whatever slack its corners ask
/// for (#1290): so many slacks behind a face would step out through the far
/// side of the part.
pub(super) fn inside_out(body: &Body) -> Option<usize> {
    let eps = Scale::of(body.scale.reach()).eps();
    for face in body.face_ids() {
        let lying = body.face(face);
        let Ok(Some(at)) = body.point_inside(face) else {
            continue;
        };
        let surface = body.surface(lying.surface);
        let point = surface.point(at);
        let inward = surface.normal(at) * if lying.flipped { 1.0 } else { -1.0 };
        let next = match body.crossings_along(point, inward, eps) {
            Ok(crossings) => (crossings.iter())
                .map(|&(along, _)| along)
                .filter(|&along| along > Scale::HAIR * eps)
                .fold(f64::INFINITY, f64::min),
            Err(_) => f64::INFINITY,
        };
        let behind = point + inward * (next / 2.0).min(BEHIND * eps);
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
