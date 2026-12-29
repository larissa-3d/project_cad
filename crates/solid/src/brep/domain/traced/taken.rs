//! A stretch of a curve a surface does not carry, seen as the curve it was
//! taken for (decision 6): the curve the surface meets the curve's own wall
//! along — one wall square to it (`met`), or any of the curve's walls, at
//! any angle (`abreast`, #853) — the conic it meets the curve's own plane or
//! wall along, or the chord between the stretch's corners.

use glam::{DVec2, DVec3};

use super::unwrapped;
use crate::brep::Declined;
use crate::brep::conic::{Conic, On, Round};
use crate::brep::curve::{Curve, Meet, Wall};
use crate::brep::relation::{Relation, relation};
use crate::brep::scale::Scale;
use crate::brep::surface::{Plane, Surface};
use crate::brep::trace::Trace;

/// A stretch of a curve lying on `own`, a wall square to `other`, seen on
/// `other` as the curve the two meet along, by [`nearest`], the two walls
/// taken as they stand. None where `own` is a sphere: the curve a cylinder
/// meets it along is read with the sphere second alone (#805).
pub(super) fn met(
    curve: &Curve,
    own: Wall,
    other: Wall,
    stretch: [f64; 2],
    eps: f64,
) -> Option<Trace> {
    if matches!(own, Wall::Sphere(_)) {
        return None;
    }
    let meets = (0..2).map(|component| Meet {
        first: own,
        second: other,
        component,
    });
    nearest(curve, meets, &other, stretch, eps)
}

/// A stretch of a curve lying on each of the walls `own`, seen on a surface
/// running a hair beside it as the curve that surface was decided to meet
/// one of them along, by [`nearest`] (#853).
pub(super) fn abreast(
    curve: &Curve,
    own: &[Wall],
    surface: &Surface,
    stretch: [f64; 2],
    eps: f64,
) -> Option<Trace> {
    let seen = Wall::of(surface)?;
    let scale = Scale::of(eps / Scale::RELATIVE);
    let meets = own
        .iter()
        .filter_map(|own| match relation(&own.surface(), surface, scale) {
            Relation::Meet(meeting) => Some(meeting.components),
            _ => None,
        })
        .flatten();
    nearest(curve, meets, &seen, stretch, eps)
}

/// How far along a stretch its curve and a meet are compared: two walls a
/// hair from coaxial meet along curves that leave the stretch however near
/// they pass its middle, and come back to it a whole turn on.
const PLACES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// The one of `meets` a stretch of a curve stands nearest, seen on `wall`,
/// one of the two it runs on: the stretch of it the curve's ends and middle
/// stand on, when the curve stands within `eps` of it at all its [`PLACES`].
fn nearest(
    curve: &Curve,
    meets: impl IntoIterator<Item = Meet>,
    wall: &Wall,
    [from, to]: [f64; 2],
    eps: f64,
) -> Option<Trace> {
    let places = PLACES.map(|share| curve.point(from + (to - from) * share));
    let (meet, period, off) = meets
        .into_iter()
        .filter_map(|meet| {
            let off = |place: DVec3| meet.point(meet.parameter(place)).distance(place);
            let furthest = places.map(off).into_iter().max_by(f64::total_cmp)?;
            Some((meet, meet.period()?, furthest))
        })
        .min_by(|one, other| one.2.total_cmp(&other.2))?;
    let at = meet.parameter(places[2]);
    let [start, end] = [places[0], places[4]].map(|end| {
        let t = meet.parameter(end);
        t + period * ((at - t) / period).round()
    });
    (off <= eps && (start - at) * (end - at) < 0.0).then_some(Trace::Graph {
        meet,
        on_first: meet.first == *wall,
        beside: None,
        from: start,
        to: end,
    })
}

/// A stretch of a curve lying on a plane and a wall, `own`, seen on a
/// surface a hair beside one of them as the conic that surface meets the
/// other along: on a plane, the conic it cuts the wall along; on a wall,
/// the conic the plane cuts it along. The component and the stretch of it
/// the curve's ends and middle stand on, when the middle stands within
/// `eps` of it; read round the turns a stretch of a closed curve runs, a
/// whole loop of it a whole loop of the conic.
pub(super) fn beside(
    curve: &Curve,
    (plane, round): (&Plane, &Round),
    surface: &Surface,
    [from, to]: [f64; 2],
    eps: f64,
) -> Option<Trace> {
    let scale = Scale::of(eps / Scale::RELATIVE);
    let (conics, on) = match surface {
        Surface::Plane(beside) => (Conic::cut(beside, round, scale), On::Plane),
        Surface::Cylinder(wall) => (Conic::cut(plane, &Round::Cylinder(*wall), scale), On::Wall),
        Surface::Cone(wall) => (Conic::cut(plane, &Round::Cone(*wall), scale), On::Wall),
        Surface::Elliptic(wall) => (Conic::cut(plane, &Round::Elliptic(*wall), scale), On::Wall),
        Surface::Sphere(_) | Surface::Torus(_) | Surface::Spline(_) => return None,
    };
    let middle = curve.point((from + to) / 2.0);
    let off = |conic: &Conic, at: f64| {
        if conic.holds(middle) {
            conic.point(at).distance(middle)
        } else {
            f64::INFINITY
        }
    };
    let (conic, at) = conics
        .into_iter()
        .map(|conic| (conic, conic.parameter(middle)))
        .min_by(|(one, at), (other, then)| off(one, *at).total_cmp(&off(other, *then)))?;
    if off(&conic, at) > eps {
        return None;
    }
    let [start, end] = [from, to].map(|end| conic.parameter(curve.point(end)));
    let [start, end] = match (conic.period(), curve.period()) {
        (Some(period), Some(turn)) => {
            let way = curve
                .derivative((from + to) / 2.0)
                .dot(conic.derivative(at))
                .signum();
            let run = way * (to - from) / turn * period;
            let start = start + period * ((at - run / 2.0 - start) / period).round();
            [start, end + period * ((start + run - end) / period).round()]
        }
        (Some(period), None) => {
            [start, end].map(|end| end + period * ((at - end) / period).round())
        }
        (None, _) => [start, end],
    };
    ((start - at) * (end - at) < 0.0).then_some(Trace::Conic {
        conic,
        on,
        from: start,
        to: end,
    })
}

/// The segment between the parameters of a stretch's ends, when the stretch
/// stands within `eps` of its chord at its middle.
pub(super) fn chord(
    curve: &Curve,
    surface: &Surface,
    from: f64,
    to: f64,
    eps: f64,
) -> Result<Trace, Declined> {
    let [start, end] = [from, to].map(|at| curve.point(at));
    let middle = curve.point((from + to) / 2.0) - start;
    let along = end - start;
    let share = if along.length_squared() == 0.0 {
        0.0
    } else {
        (middle.dot(along) / along.length_squared()).clamp(0.0, 1.0)
    };
    if (middle - along * share).length() > eps {
        return Err(Declined::Unsupported);
    }
    let [from, to] = [start, end].map(|point| surface.parameters(point));
    Ok(Trace::Segment {
        from,
        to: match surface {
            Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Sphere(_)
            | Surface::Torus(_) => DVec2::new(unwrapped(to.x, from.x), to.y),
            Surface::Plane(_) | Surface::Spline(_) => to,
        },
    })
}
