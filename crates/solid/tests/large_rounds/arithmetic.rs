use std::f64::consts::{PI, TAU};

use super::bodies::{BASE, FOOT, INNER, PLATE, POCKET, RING_FROM, RING_HIGH, RING_TO, THICK};

/// How far below its top a sphere stands `radius` from its axis.
pub fn sag(sphere: f64, radius: f64) -> f64 {
    radius * radius / (sphere + (sphere * sphere - radius * radius).sqrt())
}

/// How far an arc of the circle of radius `tube`, `half` out to either side of
/// the middle, stands over its chord at `across` from the middle.
fn over_the_chord(tube: f64, half: f64, across: f64) -> f64 {
    (half * half - across * across)
        / ((tube * tube - across * across).sqrt() + (tube * tube - half * half).sqrt())
}

/// Simpson's rule over two thousand panels.
fn integral(from: f64, to: f64, f: impl Fn(f64) -> f64) -> f64 {
    const PANELS: usize = 2000;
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

/// The dome less half the matter between `INNER` and the foot over the pocket's
/// floor, which stands `POCKET` under the wall's top: the height of the cap over
/// the wall, less how far the sphere stands below its top at each radius.
pub fn cut_dome_volume(sphere: f64) -> f64 {
    let taken = integral(INNER, FOOT, |radius| radius * sag(sphere, radius));
    let height = POCKET + sag(sphere, FOOT);
    dome_volume(sphere) - PI * (height * (FOOT * FOOT - INNER * INNER) / 2.0 - taken)
}

/// The ring's rectangle and, over it, the crown: a body of revolution about
/// the axis, whose matter is the middle's radius times `TAU` times the crown's
/// section, as the crown is as wide on one side of the middle as on the other.
pub fn crowned_ring_volume(tube: f64) -> f64 {
    let half = (RING_TO - RING_FROM) / 2.0;
    let middle = (RING_FROM + RING_TO) / 2.0;
    let crown = integral(-half, half, |across| over_the_chord(tube, half, across));
    PI * (RING_TO * RING_TO - RING_FROM * RING_FROM) * RING_HIGH + TAU * middle * crown
}

/// The plate's disc and the ring of matter its edge bulges by, `π(2 r g + g²)`
/// over each height, `g` being how far the edge stands out there.
pub fn crowned_plate_volume(tube: f64) -> f64 {
    let half = THICK / 2.0;
    let bulge = integral(-half, half, |across| {
        let out = over_the_chord(tube, half, across);
        2.0 * PLATE * out + out * out
    });
    PI * PLATE * PLATE * THICK + PI * bulge
}

/// The cap of the dome: `TAU` times the sphere's radius times how far the cap
/// stands over its foot.
pub fn dome_cap_area(sphere: f64) -> f64 {
    TAU * sphere * sag(sphere, FOOT)
}

/// What the half ring leaves of the cap: the disc inside `INNER`, and the half
/// of the ring of the cap between `INNER` and the foot that it spares, each a
/// zone of the sphere, which is `TAU` times its radius times its height.
pub fn cut_dome_cap_area(sphere: f64) -> f64 {
    PI * sphere * (sag(sphere, FOOT) + sag(sphere, INNER))
}

/// The crown of the ring: `TAU` times the middle's radius times the length of
/// the arc, the arc being as far out on one side of the middle as on the other.
pub fn crown_area(tube: f64) -> f64 {
    let half = (RING_TO - RING_FROM) / 2.0;
    let middle = (RING_FROM + RING_TO) / 2.0;
    TAU * middle * 2.0 * tube * (half / tube).asin()
}

/// The plate's edge: `TAU` times the radius it stands out at, along the arc's
/// length element `tube / sqrt(tube² - w²)`.
pub fn plate_edge_area(tube: f64) -> f64 {
    let half = THICK / 2.0;
    let edge = integral(-half, half, |across| {
        (PLATE + over_the_chord(tube, half, across)) * tube / (tube * tube - across * across).sqrt()
    });
    TAU * edge
}
