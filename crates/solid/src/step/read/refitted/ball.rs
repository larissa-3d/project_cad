//! A ball laid back onto the circles its faces are bounded by. The centre of a
//! ball stands on the line through the centre of any circle of it, square to
//! that circle: two circles of two axes give it where their lines cross, two
//! about one axis where it stands as far from either rim, and one alone leaves
//! it where the file writes it along the line. A seam is a circle through both
//! poles of the ball and tells more: such a circle is about the centre itself.

use std::f64::consts::PI;

use glam::DVec3;

use super::{Outline, PARALLEL};
use crate::brep::{Circle, Sphere};

/// The room, in steradians, that is rounding alone: a whole ball's edges, each
/// run along both ways, go round none.
const ROUNDING: f64 = 1e-9;

/// The ball through `circles`, its axis as `ball` has it: none where there is
/// no circle.
pub(super) fn through(ball: &Sphere, circles: &[Circle], uncertainty: f64) -> Option<Sphere> {
    let seam = circles.iter().find(|circle| {
        circle.axis.dot(ball.axis).abs() <= PARALLEL
            && (circle.center - ball.middle()).dot(circle.axis).abs() <= uncertainty
    });
    let (rim, center) = match seam {
        Some(seam) => (seam, seam.center),
        None => {
            let rim = circles.first()?;
            (rim, center(ball, rim, circles, uncertainty))
        }
    };
    let radius = rim.center.distance(center).hypot(rim.radius);
    Some(Sphere::through(center, ball.axis, 0.0, radius))
}

/// Where the centre of the ball through `rim` and the other `circles` stands.
/// Two circles whose planes stand no further apart than `uncertainty` are one.
fn center(ball: &Sphere, rim: &Circle, circles: &[Circle], uncertainty: f64) -> DVec3 {
    let turned = |circle: &Circle| rim.axis.cross(circle.axis).length();
    let height = |circle: &Circle| (circle.center - rim.center).dot(rim.axis);
    let furthest = |far: &dyn Fn(&Circle) -> f64| {
        (circles.iter())
            .max_by(|one, other| far(one).total_cmp(&far(other)))
            .unwrap_or(rim)
    };
    let slanted = furthest(&turned);
    if turned(slanted) > PARALLEL {
        return crossing(rim, slanted);
    }
    let other = furthest(&|circle| height(circle).abs());
    let h = height(other);
    let along = if h.abs() > uncertainty {
        (h * h + other.radius * other.radius - rim.radius * rim.radius) / (2.0 * h)
    } else {
        (ball.middle() - rim.center).dot(rim.axis)
    };
    rim.center + rim.axis * along
}

/// The point halfway between the axes of two circles, where they stand
/// nearest each other.
fn crossing(one: &Circle, other: &Circle) -> DVec3 {
    let across = one.axis.cross(other.axis);
    let between = other.center - one.center;
    let along = |axis: DVec3| between.cross(axis).dot(across) / across.length_squared();
    let near = one.center + one.axis * along(other.axis);
    let far = other.center + other.axis * along(one.axis);
    (near + far) / 2.0
}

/// How far the faces of `outline` move from the ball `from` to the ball `to`:
/// the most of it stands along their edges, or where the line the centre moved
/// along comes out of the ball, at whichever of its two ends they hold.
pub(super) fn moved(from: &Sphere, to: &Sphere, outline: &Outline) -> f64 {
    let along_the_edges = outline.furthest(|point| from.distance(point));
    let Some(towards) = (to.middle() - from.middle()).try_normalize() else {
        return along_the_edges;
    };
    (held(to, towards, outline).into_iter())
        .zip([towards, -towards])
        .filter(|(held, _)| *held)
        .map(|(_, way)| from.distance(to.middle() + way * to.radius).abs())
        .fold(along_the_edges, f64::max)
}

/// Whether the faces of `outline` hold the end of `ball` towards the unit
/// `axis`, and the one away from it. Their edges run once more about the axis
/// where they hold the first alone, once less where the second alone; and where
/// they run about it as often either way, the room they are found to go round
/// is that of the faces, or, both ends held, that less the whole ball's.
fn held(ball: &Sphere, axis: DVec3, outline: &Outline) -> [bool; 2] {
    let center = ball.middle();
    let turns = outline.around(center, axis, |_| 1.0);
    let room = outline.around(center, axis, |point| {
        -(point - center).normalize().dot(axis)
    });
    let both = turns.abs() < PI && room < ROUNDING;
    [both || turns >= PI, both || turns <= -PI]
}
