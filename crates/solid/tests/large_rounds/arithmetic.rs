use std::f64::consts::{PI, TAU};

use super::bodies::{
    Arc, BASE, CREST, DIMPLED_BASE, FOOT, FURTHER, INNER, NEAR, PLATE, POCKET, RING_FROM,
    RING_HIGH, RING_TO, THICK,
};

/// How far below its top a sphere stands `radius` from its axis.
pub fn sag(sphere: f64, radius: f64) -> f64 {
    radius * radius / (sphere + (sphere * sphere - radius * radius).sqrt())
}

/// How far an arc of the circle of radius `tube` stands at `across` from its
/// middle over where it stands at `half` from it.
fn over(tube: f64, half: f64, across: f64) -> f64 {
    (half - across) * (half + across)
        / ((tube * tube - across * across).sqrt() + (tube * tube - half * half).sqrt())
}

/// How long the arc of the circle of radius `tube` is, at `across` from its
/// middle, for each unit across.
fn stretch(tube: f64, across: f64) -> f64 {
    tube / (tube * tube - across * across).sqrt()
}

/// Simpson's rule over eight hundred panels.
fn integral(from: f64, to: f64, f: impl Fn(f64) -> f64) -> f64 {
    const PANELS: usize = 800;
    let step = (to - from) / PANELS as f64;
    let at = |panel: usize| f(from + step * panel as f64);
    let ends = at(0) + at(PANELS);
    let odd: f64 = (1..PANELS).step_by(2).map(at).sum();
    let even: f64 = (2..PANELS).step_by(2).map(at).sum();
    step / 3.0 * (ends + 4.0 * odd + 2.0 * even)
}

/// A cylinder of the foot and the wall, and the cap of the sphere over it.
pub fn dome_volume(sphere: f64) -> f64 {
    let height = sag(sphere, FOOT);
    PI * FOOT * FOOT * BASE + PI * height * (3.0 * FOOT * FOOT + height * height) / 6.0
}

/// The cylinder of the foot and the higher wall, and over it what stands under
/// the arc at each distance from the axis.
pub fn dimpled_dome_volume(tube: f64) -> f64 {
    let over_the_wall = integral(0.0, FOOT, |radius| {
        radius * over(tube, FOOT - CREST, radius - CREST)
    });
    PI * FOOT * FOOT * DIMPLED_BASE + TAU * over_the_wall
}

/// The dome less half the matter between `INNER` and the foot over the pocket's
/// floor, which stands `POCKET` under the wall's top: the height of the cap over
/// the wall, less how far the sphere stands below its top at each radius.
pub fn cut_dome_volume(sphere: f64) -> f64 {
    let taken = integral(INNER, FOOT, |radius| radius * sag(sphere, radius));
    let height = POCKET + sag(sphere, FOOT);
    dome_volume(sphere) - PI * (height * (FOOT * FOOT - INNER * INNER) / 2.0 - taken)
}

/// The sum of `f` of the distance to the axis over the slab's foot, between
/// its two planes and out to the dome's wall on both sides, whose square root
/// is smooth in the angle the wall is seen at.
fn over_the_slab(f: impl Fn(f64) -> f64) -> f64 {
    integral((NEAR / FOOT).asin(), (FURTHER / FOOT).asin(), |angle| {
        let (off, half) = (FOOT * angle.sin(), FOOT * angle.cos());
        half * integral(-half, half, |along| f(off.hypot(along)))
    })
}

/// The slab under the wall's top and the cap over it.
pub fn slab_volume(sphere: f64) -> f64 {
    let height = BASE + sag(sphere, FOOT);
    over_the_slab(|radius| height - sag(sphere, radius))
}

/// The ring's rectangle and, over it or into it, the arc: a body of revolution
/// about the axis, whose matter is the middle's radius times `TAU` times the
/// section between the arc and its chord, as wide on one side of the middle as
/// on the other.
pub fn ring_volume(shape: Arc, tube: f64) -> f64 {
    let half = (RING_TO - RING_FROM) / 2.0;
    let middle = (RING_FROM + RING_TO) / 2.0;
    let section = integral(-half, half, |across| over(tube, half, across));
    PI * (RING_TO * RING_TO - RING_FROM * RING_FROM) * RING_HIGH
        + shape.out() * TAU * middle * section
}

/// The ring from `from` to `to` out whose top and bottom are arcs of one circle:
/// `TAU` times the middle's radius times the part of the disc of radius `tube`
/// between the two sides, `2(a s + r² asin(a / r))`, `a` being half the width
/// and `s` how high the corners stand over the circle's centre.
pub fn ring_of_one_circle_volume([from, to]: [f64; 2], tube: f64) -> f64 {
    let half = (to - from) / 2.0;
    let high = ((tube - half) * (tube + half)).sqrt();
    let section = 2.0 * (half * high + tube * tube * (half / tube).asin());
    TAU * (from + half) * section
}

/// The plate's disc and the ring of matter its edge bulges by, `π(2 r g + g²)`
/// over each height, `g` being how far the edge stands out there, and less than
/// nought where it is hollowed.
pub fn plate_volume(shape: Arc, tube: f64) -> f64 {
    let half = THICK / 2.0;
    let bulge = integral(-half, half, |across| {
        let out = shape.out() * over(tube, half, across);
        2.0 * PLATE * out + out * out
    });
    PI * PLATE * PLATE * THICK + PI * bulge
}

/// The cap of the dome: `TAU` times the sphere's radius times how far the cap
/// stands over its foot.
pub fn dome_cap_area(sphere: f64) -> f64 {
    TAU * sphere * sag(sphere, FOOT)
}

/// The top of the dimpled dome, along the arc at each distance from the axis.
pub fn dimpled_dome_top_area(tube: f64) -> f64 {
    TAU * integral(0.0, FOOT, |radius| radius * stretch(tube, radius - CREST))
}

/// What the half ring leaves of the cap: the disc inside `INNER`, and the half
/// of the ring of the cap between `INNER` and the foot that it spares, each a
/// zone of the sphere, which is `TAU` times its radius times its height.
pub fn cut_dome_cap_area(sphere: f64) -> f64 {
    PI * sphere * (sag(sphere, FOOT) + sag(sphere, INNER))
}

/// The top of the slab.
pub fn slab_top_area(sphere: f64) -> f64 {
    over_the_slab(|radius| stretch(sphere, radius))
}

/// The top of the ring: `TAU` times the middle's radius times the length of the
/// arc, the arc being as far out on one side of the middle as on the other.
pub fn ring_top_area(tube: f64) -> f64 {
    let half = (RING_TO - RING_FROM) / 2.0;
    let middle = (RING_FROM + RING_TO) / 2.0;
    TAU * middle * 2.0 * tube * (half / tube).asin()
}

/// The plate's edge: `TAU` times the radius it stands out at, along the arc.
pub fn plate_edge_area(shape: Arc, tube: f64) -> f64 {
    let half = THICK / 2.0;
    let edge = integral(-half, half, |across| {
        (PLATE + shape.out() * over(tube, half, across)) * stretch(tube, across)
    });
    TAU * edge
}
