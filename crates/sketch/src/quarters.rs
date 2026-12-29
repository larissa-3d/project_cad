//! The four angles two lines cut, or a line and an axis, and which of them
//! already measures a value.

use crate::axis_angle::AxisToward;
use crate::constraints::{DimensionTarget, Toward};
use crate::corner_angle::Along;
use crate::sketch::Sketch;

impl Sketch {
    /// Of the angles cut by the two lines `target` is of, one that measures
    /// that many degrees on the drawing, give or take `within`: `target` itself
    /// first. Nothing when none does, or when `target` is no such angle.
    pub fn angle_drawn_at(
        &self,
        target: DimensionTarget,
        degrees: f64,
        within: f64,
    ) -> Option<DimensionTarget> {
        [target].into_iter().chain(quarters(target)).find(|angle| {
            self.opening(*angle)
                .is_some_and(|opening| (opening - degrees).abs() <= within)
        })
    }
}

fn quarters(target: DimensionTarget) -> Vec<DimensionTarget> {
    const TOWARD: [Toward; 2] = [Toward::End, Toward::Start];
    const ALONG: [Along; 2] = [Along::Trait, Along::Prolongation];
    match target {
        DimensionTarget::AxisAngle { segment, axis, .. } => {
            each_with_each(TOWARD, [AxisToward::Positive, AxisToward::Negative])
                .map(|(segment_toward, axis_toward)| DimensionTarget::AxisAngle {
                    segment,
                    segment_toward,
                    axis,
                    axis_toward,
                })
                .collect()
        }
        DimensionTarget::AngleBetween { first, second, .. } => each_with_each(TOWARD, TOWARD)
            .map(
                |(first_toward, second_toward)| DimensionTarget::AngleBetween {
                    first,
                    first_toward,
                    second,
                    second_toward,
                },
            )
            .collect(),
        DimensionTarget::Angle { first, second, .. } => each_with_each(ALONG, ALONG)
            .map(|(first_along, second_along)| DimensionTarget::Angle {
                first,
                first_along,
                second,
                second_along,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn each_with_each<A: Copy, B: Copy>(one: [A; 2], other: [B; 2]) -> impl Iterator<Item = (A, B)> {
    one.into_iter()
        .flat_map(move |one| other.into_iter().map(move |other| (one, other)))
}
