//! What a point laid down by a tool lands on, and what that lands it in.
//!
//! The drawing decides what runs through a place, and `larissa_part::landing`
//! what a point laid or dropped there refers to, for a click as for a model;
//! what this adds is which drawing the click is in.

use glam::DVec2;
use larissa_part::history::PointRef;
use larissa_part::landing::joined_or_born;
#[cfg(test)]
use larissa_part::landing::{AT_A_CROSSING, dropped_on, held_at_drop};
pub(crate) use larissa_part::landing::{born_at, landed_on};
#[cfg(test)]
use larissa_sketch::{PointId, Sketch, Support};

use crate::screens::SketchContext;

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
