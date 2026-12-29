//! What a point laid down at a place refers to: a point already there is
//! joined rather than landed on, and a place where three curves meet holds a
//! point no better than two of them do.
//!
//! The same for a click and for a command a model gives, so that a drawing
//! made either way holds together alike.

use glam::DVec2;
use larissa_sketch::{Sketch, Support};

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
