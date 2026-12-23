//! Two walls standing too near each other to build
//! (`relation/nearly_parallel.rs`), or a hole in the flank of a pointed cone
//! (`on_a_pointed_face`), let through once the boolean has declined them, and
//! the body looked at before it is kept (#706, #720, #711).
//!
//! What goes wrong with such a pair is mostly its drawing, the triangles of
//! the two walls, or of the cone's face beside its apex, crossing, and no
//! cheap rule tells which pairs cross: that does not grow steadily with the
//! lean, and a third wall or a cap crossing where the two stand close changes
//! it. So nothing is predicted: the body is drawn, and kept only where the
//! drawing holds.
//!
//! A body kept so stays in doubt, and every later boolean on it is looked at
//! too, whatever it does: a step reaching further draws the same pair
//! coarser, and may cross it without touching it. A body laid again from it
//! without a boolean — its edges joined, a face patched — stays in doubt but
//! is not looked at.

use super::Declined;
use crate::brep::closed;
use crate::brep::crossing::whole::first_crossing;
use crate::brep::relation::COARSEST_DRAWN;
use crate::brep::topology::Body;

/// What a boolean makes of a pair whose drawing may cross: two walls standing
/// too near each other to build, whatever the two are, a cone grazing a wall
/// without meeting it among them (`too_near_to_build`, `grazing`), and a hole
/// in a pointed cone's flank, at whatever angle (`on_a_pointed_face`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::brep) enum Near {
    Declined,
    Built,
}

/// How finely the view draws a body, as a share of its own reach: `DRAWN` in
/// `body/drawn.rs`, which says why.
pub(crate) const VIEWED: f64 = 2e-4;

/// What a boolean in doubt answers: its body, in doubt, where its drawing
/// holds, and declined as unsupported otherwise, whatever it was declined
/// for — the pair let through, or one an earlier step let through, is why.
pub(super) fn kept_where_drawn(answered: Result<Body, Declined>) -> Result<Body, Declined> {
    match answered {
        Ok(body) if drawn(&body) => Ok(Body {
            doubt: true,
            ..body
        }),
        Ok(_) | Err(_) => Err(Declined::Unsupported),
    }
}

/// Whether the body's triangles are whole, closed and uncrossed as coarse as
/// a consumer is expected to draw them, and as the view does: a body cut by a
/// tool reaching past it carries the tool's reach, and is drawn at its own.
fn drawn(body: &Body) -> bool {
    [
        COARSEST_DRAWN * body.scale().reach(),
        VIEWED * body.reach_of_its_own(),
    ]
    .into_iter()
    .all(|tolerance| {
        let cut = body.triangles_by_face(tolerance);
        cut.uncut.is_empty() && closed(&cut.triangles) && first_crossing(&cut.triangles).is_none()
    })
}
