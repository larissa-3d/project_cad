//! Which side of the bodies listed by hand a place stands on, told by their
//! closed forms alone.

use glam::{DVec2, DVec3};

use super::rise;

/// How far past the nearest of the bounds of a body a place stands, under
/// nought inside: its sign is exact, and it changes no faster than the place
/// moves, give or take the slope of a cover.
pub(crate) type Told = fn(DVec3) -> f64;

/// How far outside the box from nought to `far` a place stands, under nought
/// inside.
fn beside(at: DVec3, far: DVec3) -> f64 {
    (-at).max(at - far).max_element()
}

/// Of the whole bulging slab.
pub(crate) fn bulging(at: DVec3) -> f64 {
    let over = at.truncate().clamp(DVec2::ZERO, DVec2::new(30.0, 20.0));
    let rise = rise(over);
    let level = (at.z - 10.0 - rise).max(-rise - at.z);
    beside(at.with_z(1.0), DVec3::new(30.0, 20.0, 2.0)).max(level)
}

/// How high the rational dome stands over `at`: with `b = u(1 − u)v(1 − v)`,
/// its weight is `w = 1 + 4b`, its place `x − 20 = 40 (u − 1/2) / w`, the same
/// across, and `z = 40 + 80 b / w`. The `b` over a place is where that settles.
pub(crate) fn dome(at: DVec2) -> f64 {
    let mut b = 0.0;
    for _ in 0..200 {
        let [u, v] = [at.x, at.y].map(|x| 0.5 + (x - 20.0) * (1.0 + 4.0 * b) / 40.0);
        let next = u * (1.0 - u) * v * (1.0 - v);
        if next == b {
            break;
        }
        b = next;
    }
    40.0 + 80.0 * b / (1.0 + 4.0 * b)
}

/// Of the cube under the dome.
pub(crate) fn domed(at: DVec3) -> f64 {
    let over = at.truncate().clamp(DVec2::ZERO, DVec2::splat(40.0));
    let aside = beside(at.with_z(1.0), DVec3::new(40.0, 40.0, 2.0));
    if aside > 0.0 {
        return aside;
    }
    aside.max(-at.z).max(at.z - dome(over))
}

/// Of the box one long edge of which is rounded.
pub(crate) fn rounded(at: DVec3) -> f64 {
    let away = DVec2::new(at.y - 16.0, at.z - 6.0);
    let round = if away.min_element() > 0.0 {
        away.length() - 4.0
    } else {
        f64::NEG_INFINITY
    };
    beside(at, DVec3::new(30.0, 20.0, 10.0)).max(round)
}
