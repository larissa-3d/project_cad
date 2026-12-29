//! What a point laid down at a place refers to: a point already there is
//! joined rather than landed on, and a place where three curves meet holds a
//! point no better than two of them do.
//!
//! The same for a click and for a command a model gives, so that a drawing
//! made either way holds together alike.

use glam::DVec2;
use larissa_sketch::{PointId, Sketch, Support};

use crate::history::PointRef;

/// How many things one point is held on at most. Two is a crossing, which is
/// already a place a point cannot move away from; a third would take nothing
/// more from it and leave one more mark to read.
pub const AT_A_CROSSING: usize = 2;

/// What a point laid at this place is held by.
pub fn landed_on(sketch: &Sketch, place: DVec2) -> Vec<Support> {
    let mut on = sketch.supports_at(place);
    on.truncate(AT_A_CROSSING);
    on
}

/// A new point, held on whatever it lands on.
pub fn born_at(sketch: &Sketch, place: DVec2) -> PointRef {
    match landed_on(sketch, place) {
        on if on.is_empty() => PointRef::New(place),
        on => PointRef::Held { at: place, on },
    }
}

/// The point already there within `reach`, or else a new one.
pub fn joined_or_born(sketch: &Sketch, place: DVec2, reach: f64) -> PointRef {
    match sketch.nearest_point(place, reach) {
        Some(point) => PointRef::Existing(point),
        None => born_at(sketch, place),
    }
}

/// What a point the drawing already has is held by, once dropped there.
pub fn dropped_on(sketch: &Sketch, point: PointId, place: DVec2) -> Vec<Support> {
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
pub fn held_at_drop(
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
