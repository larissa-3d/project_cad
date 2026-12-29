//! What a point laid down by a tool lands on, and what that lands it in.
//!
//! The drawing decides what runs through a place, and `larissa_part::landing`
//! what a point laid there refers to, for a click as for a model; what this
//! adds is what a dragged point is held by where it is dropped.

use glam::DVec2;
use larissa_part::history::PointRef;
use larissa_part::landing::{AT_A_CROSSING, joined_or_born};
pub(crate) use larissa_part::landing::{born_at, landed_on};
use larissa_sketch::{PointId, Sketch, Support};

use crate::screens::SketchContext;

/// What a point the drawing already has is held by, once dropped there.
fn dropped_on(sketch: &Sketch, point: PointId, place: DVec2) -> Vec<Support> {
    let mut on = sketch.supports_for(point, place);
    on.truncate(AT_A_CROSSING);
    on
}

/// What a dragged point is held by, dropped at `landing`: what ran through
/// the place before the drag and still does in the drawing it `settled` — the
/// one shown and the one the replay rebuilds, so every hold laid is met
/// there. A trait the settling moved away is not held on, nor one the point
/// was carried onto by its own rule, a trait's middle or a tangency's contact.
/// A point something held `before` takes nothing but a middle: one sliding
/// along its own trait would otherwise catch on the first crossing it went
/// over, while the « 1/2 » shown as it passes a middle has to mean something.
pub(crate) fn held_at_drop(
    before: &Sketch,
    settled: &Sketch,
    point: PointId,
    landing: DVec2,
) -> Vec<Support> {
    let held = before.holds_on(point);
    let was_there = dropped_on(before, point, landing);
    dropped_on(settled, point, landing)
        .into_iter()
        .filter(|support| was_there.contains(support))
        .filter(|support| held.is_empty() || matches!(support, Support::Middle(_)))
        .filter(|support| !held.contains(support))
        .collect()
}

/// A point already there, or a new one — held on whatever it lands on.
pub(crate) fn point_ref_at(
    context: &SketchContext<'_>,
    index: usize,
    position: DVec2,
    snap: f64,
) -> PointRef {
    joined_or_born(&context.document.sketches()[index], position, snap)
}

#[cfg(test)]
mod tests;
