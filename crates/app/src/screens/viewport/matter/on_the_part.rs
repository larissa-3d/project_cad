//! What a ray meets of the part as drawn, read on the part itself. What is
//! drawn may be the part shown with its volumes' states, cut by a section or
//! a sketch, and the ghosts of the volumes shown see-through, and the numbers
//! its faces carry are not relied on. A flat face — the same plane however it
//! is cut into triangles — is found on the part by where the ray meets it. A
//! see-through face the part has nothing of — a ghost's, or what stands in
//! front of a sketch or a section drawn see-through — lets the ray go on; an
//! opaque one stops it on nothing. Where the part has a face, the side a
//! sketch or a section draws see-through either takes the pick or lets it go
//! on to what is behind it, as the caller asks. A curved face stops the ray
//! where it is met. A part of several bodies is gone through as one, the
//! nearest of its bodies hiding the others, each face met read on the body it
//! is drawn of.

use glam::DVec3;
use larissa_solid::{Body, FaceHit};

use super::{Drawn, ranked_under};
use crate::screens::viewport::boxed::Boxed;

/// How many faces a ray goes through before it gives up looking.
const FACES_GONE_THROUGH: usize = 64;

/// What the ray meets: the part's own face — met where a drawn flat face lies
/// on it, its distance from the ray's origin — or a drawn flat face the part
/// has nothing of, where the caller asked the ray to stop, or a curved face,
/// or an opaque face the part has nothing of, which hides what is behind it
/// and offers nothing.
pub(crate) enum Met<'a> {
    /// The part's own face, the rank of its body among those of the part,
    /// and the piece and face drawn on it.
    Part {
        body: usize,
        own: FaceHit,
        piece: &'a Body,
        drawn: FaceHit,
    },
    Drawn(&'a Body, FaceHit),
    /// A curved face drawn, of the body of that rank, where the ray stops
    /// whatever the part has there: its triangles stand wherever its piece's
    /// cutting put them, so where it is met says nothing of the part's own
    /// face.
    Curved(usize, &'a Body, FaceHit),
    Nothing,
}

/// How far apart two places may stand and still be one place on the part,
/// for a part of its size: well past the hundred-thousandth a ray travels
/// before it may meet a triangle, and well short of any face's width.
pub(crate) fn nearness(part: &(impl Boxed + ?Sized)) -> f64 {
    let reach = part
        .box_around()
        .map_or(1.0, |(low, high)| (high - low).length());
    reach.max(10.0) * 1e-5
}

/// What the side a sketch or a section draws see-through does with a ray that
/// meets it where the part has a face.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SeeThroughSide {
    /// Its face is the part's, whatever lies behind it.
    TakesThePick,
    /// The ray goes on to what lies behind it, and comes back to the first
    /// face of it met when nothing behind takes the pick.
    LetsThePickThrough,
}

/// The first place along the ray where what is drawn lies on a face of the
/// part, or where `stops`, told where and facing which way, says the ray
/// stops on a drawn face the part has nothing of, or where an opaque face
/// the part has nothing of hides the rest. The see-through side, where the
/// part has a face, does as `side` says. `parts` are the bodies `drawn` is
/// drawn of, in its order.
pub(crate) fn met_on_the_part<'a>(
    drawn: &'a Drawn<'_>,
    parts: &[Body],
    (origin, direction): (DVec3, DVec3),
    stops: impl Fn(DVec3, DVec3) -> bool,
    side: SeeThroughSide,
) -> Option<Met<'a>> {
    let near = nearness(parts);
    let mut veiled = None;
    let mut travelled = 0.0;
    for _ in 0..FACES_GONE_THROUGH {
        let from = origin + direction * travelled;
        let Some((body, piece, mut hit)) = ranked_under(drawn, from, direction) else {
            break;
        };
        hit.distance += travelled;
        if !piece.is_flat(hit.face) {
            return Some(Met::Curved(body, piece, hit));
        }
        let at = origin + direction * hit.distance;
        let own = parts.get(body);
        if let Some(mut own) = own.and_then(|part| the_part_s_face_at(part, at, hit.normal, near)) {
            own.distance = hit.distance;
            let met = Met::Part {
                body,
                own,
                piece,
                drawn: hit,
            };
            let see_through = drawn.of_each_body().any(|each| {
                (each.see_through.as_ref())
                    .is_some_and(|see_through| std::ptr::eq(piece, see_through))
            });
            if !see_through || side == SeeThroughSide::TakesThePick {
                return Some(met);
            }
            veiled.get_or_insert(met);
        }
        if stops(at, hit.normal) {
            return Some(Met::Drawn(piece, hit));
        }
        if drawn
            .of_each_body()
            .any(|each| std::ptr::eq(piece, &*each.opaque))
        {
            return Some(Met::Nothing);
        }
        travelled = hit.distance + 10.0 * near;
    }
    veiled
}

/// The part's own face lying at `at`, square to `normal` one way or the
/// other: the face a ray from a hair off it, back along the normal, meets
/// right there.
fn the_part_s_face_at(part: &Body, at: DVec3, normal: DVec3, near: f64) -> Option<FaceHit> {
    let hit = part.ray_hit(at + normal * near, -normal)?;
    let there = (hit.distance - near).abs() <= near / 2.0;
    let square = hit.normal.dot(normal).abs() > 1.0 - 1e-6;
    (there && square).then_some(hit)
}
