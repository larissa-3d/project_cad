//! Which of the four angles of two lines, or of a line and an axis, a value is
//! put on.

use glam::DVec2;
use larissa_part::PartDocument;
use larissa_sketch::{DimensionTarget, Sketch};

use super::rank_of;
use crate::describing::rules;
use crate::measures::to_units;

/// How near the place given for an angle has to be to where one is written to
/// mean that one, in millimetres.
const WRITTEN_THERE: f64 = 1e-2;

/// How near the value of an angle has to be to one drawn to name it, in
/// degrees: what is lost of a line whose ends are given to two decimals.
const SAME_ANGLE: f64 = 1e-2;

pub(super) fn same_angle(one: f64, other: f64) -> bool {
    (one - other).abs() <= SAME_ANGLE
}

/// Whether this is an angle lines make, not how far round an arc runs.
pub(super) fn is_of_two_lines(target: DimensionTarget) -> bool {
    target.is_angle() && !matches!(target, DimensionTarget::ArcSweep(_))
}

/// The angle meant: the one a dimension already writes at the place given, or
/// else one that already measures the value, or else the one the place opens
/// in. By hand the angle is read before a value is typed, and a model reads
/// nothing. With no place, a value typed over a dimension is of that one.
/// Anything but an angle measures the same wherever it is written.
pub(super) fn the_one_meant(
    document: &PartDocument,
    drawing: &Sketch,
    target: DimensionTarget,
    at: Option<DVec2>,
    value: f64,
) -> DimensionTarget {
    if !is_of_two_lines(target) {
        return target;
    }
    let facing = match at {
        Some(at) => match written_there(document, drawing, target, at) {
            Some(laid) => return laid,
            None => drawing.oriented(target, at),
        },
        None if rank_of(drawing, target).is_some() => return target,
        None => target,
    };
    drawing
        .angle_drawn_at(facing, value, SAME_ANGLE)
        .unwrap_or(facing)
}

fn written_there(
    document: &PartDocument,
    drawing: &Sketch,
    target: DimensionTarget,
    at: DVec2,
) -> Option<DimensionTarget> {
    let measured = |target| {
        let (_, mut of) = rules::target(target);
        of.sort_unstable();
        of
    };
    let near = to_units(document, WRITTEN_THERE);
    drawing
        .dimensions()
        .iter()
        .map(|dimension| dimension.target)
        .filter(|laid| laid.is_angle() && measured(*laid) == measured(target))
        .find(|laid| {
            drawing
                .written_at(*laid)
                .is_some_and(|written| written.distance(at) <= near)
        })
}
