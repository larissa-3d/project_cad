//! A face on a sphere or a torus, read about a line (#576). A round face
//! bulges between its edges — a zone across the equator, a lune between its
//! meridians, a whole ball with no edge at all — so how far it stands from a
//! line at most is read off the whole surface, and its reach along a
//! direction off its edges and off where it bulges ([`Body::bulges`]). A
//! face stands apart from a round's as from a cone's: beyond a plane
//! touching the round, or, a torus, inside the hollow its face leaves about
//! the axis (#1402). A band of a ring only touches a plane along its axis, or a
//! cylinder of a parallel axis, where it stands within the cylinder about
//! its axis that the other surface stands outside of, its circles crossing
//! the other at no two points the tolerance tells apart (#700).

use glam::DVec3;

use super::hollow::corners;
use super::{farthest, from_the_axis, reach, turning};
use crate::brep::curve::Curve;
use crate::brep::scale::Scale;
use crate::brep::surface::{Surface, Torus};
use crate::brep::topology::{Body, FaceId};

/// How far a face's sphere or torus stands from the line through `origin`
/// along `axis` at most, read off the whole surface: its centre's distance
/// from the line, its ring radius and its tube radius. None for any other
/// surface.
pub(super) fn all_round(surface: &Surface, origin: DVec3, axis: DVec3) -> Option<f64> {
    match surface {
        Surface::Sphere(sphere) => {
            Some(from_the_axis(sphere.middle(), origin, axis) + sphere.radius)
        }
        Surface::Torus(torus) => Some(
            from_the_axis(torus.origin + torus.axis * torus.center.x, origin, axis)
                + torus.center.y.abs()
                + torus.radius,
        ),
        Surface::Plane(_)
        | Surface::Cylinder(_)
        | Surface::Cone(_)
        | Surface::Elliptic(_)
        | Surface::Spline(_) => None,
    }
}

/// Whether a face stands beyond a plane touching the round at the point of
/// it nearest one of the face's corners, or their mean, on the side away
/// from the round — a block beside a ball knob: a sphere lies whole on one
/// side of any plane touching it, a torus on one side of a plane touching
/// the half of its tube away from the axis, and no further.
pub(super) fn beyond(round: &Surface, face: (&Body, FaceId), room: f64) -> bool {
    let corners = corners(face);
    let mean = corners.iter().sum::<DVec3>() / corners.len().max(1) as f64;
    corners.iter().chain([&mean]).any(|&corner| {
        let (at, normal) = match round {
            Surface::Sphere(sphere) => {
                let at = sphere.nearest(corner);
                (at, sphere.normal(sphere.parameters(at)))
            }
            Surface::Torus(torus) => {
                let at = torus.nearest(corner);
                let seen = torus.parameters(at);
                let normal = torus.normal(seen);
                if normal.dot(torus.radial(seen.x)) < 0.0 {
                    return false;
                }
                (at, normal)
            }
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Spline(_) => {
                return false;
            }
        };
        reach(face, normal).is_some_and(|[low, _]| low > normal.dot(at) + room)
    })
}

/// Whether a face stands nearer a torus's axis everywhere than the face on
/// the torus does anywhere: a post standing in a ring's hole, a bore in the
/// flat top a round leaves (#1402).
pub(super) fn in_the_hollow(
    round: &Surface,
    band: (&Body, FaceId),
    face: (&Body, FaceId),
    room: f64,
) -> bool {
    let Surface::Torus(torus) = round else {
        return false;
    };
    farthest(face, torus.origin, torus.axis)
        .is_some_and(|reached| reached + room < nearest(torus, band))
}

/// How near its axis a face on a torus stands, or nearer. Inside the face
/// the distance is least at a pole or on the inner equator alone, `φ = π`:
/// a face holding any of that circle holds it whole, a point of it telling,
/// or has an edge crossing it, read there as near as the circle is. An edge
/// is read exactly on a circle about the axis; any other as near as it goes
/// along the direction from the axis to its centre, no further than it
/// stands from the axis, and exactly that on a meridian; an edge of any
/// other kind as on the axis. No face stands nearer than the whole tube.
fn nearest(torus: &Torus, (body, face): (&Body, FaceId)) -> f64 {
    let (origin, axis) = (torus.origin, torus.axis);
    let within = (body.poles_held(face).into_iter())
        .chain(body.bulges(face, torus.u))
        .map(|point| from_the_axis(point, origin, axis));
    let edges = body.face(face).loops.iter().flatten().map(|coedge| {
        let edge = body.edge(coedge.edge);
        let Curve::Circle(circle) = body.curve(edge.curve) else {
            return 0.0;
        };
        let centre = circle.center - origin;
        let centre = centre - axis * axis.dot(centre);
        if circle.axis.cross(axis).length() <= Scale::RELATIVE {
            return (circle.radius - centre.length()).abs();
        }
        let outward = centre.normalize_or_zero();
        turning(circle, outward, edge.from, edge.to)
            .into_iter()
            .chain([edge.from, edge.to].map(|end| circle.point(end)))
            .map(|point| outward.dot(point - origin))
            .fold(f64::INFINITY, f64::min)
    });
    within
        .chain(edges)
        .fold(f64::INFINITY, f64::min)
        .max(torus.center.y.abs() - torus.radius)
}

/// Whether a face on a torus stands within the cylinder about the torus's
/// axis that `other` — a plane along that axis, or a cylinder of an axis
/// parallel to it — stands outside of, so that the two meet at most where
/// the face reaches that cylinder: a band bounded by circles about the axis
/// alone, as a blend's round turned whole is (#700), its bulge toward
/// `other`, where it holds one, clear of it by more than `room`, and its
/// farthest circle short of `other` or past it by so little that the two
/// points it would cross `other` at stand within the body's tolerance of
/// each other: `ε²/2ρ`, `ρ` the circle's radius, the crossings' own reading
/// of a touch. There the circle touches `other` at one point, which its
/// crossings find: a fillet's round in a top whose set-back touches a bore
/// beside it, or the block's side. A circle past it by any more crosses it
/// at two points, between which the band crosses `other` along a curve the
/// kernel does not build: let through, the boolean laid the two operands
/// side by side, as two shells cutting into each other.
pub(super) fn touching(
    round: &Surface,
    (body, face): (&Body, FaceId),
    other: &Surface,
    room: f64,
) -> bool {
    let Surface::Torus(torus) = round else {
        return false;
    };
    let (origin, axis) = (torus.origin, torus.axis);
    let (outside, toward) = match other {
        Surface::Plane(plane) if plane.normal.dot(axis).abs() <= Scale::RELATIVE => {
            let off = plane.distance(origin);
            (off.abs(), -plane.normal * off.signum())
        }
        Surface::Cylinder(cylinder) if cylinder.axis.cross(axis).length() <= Scale::RELATIVE => {
            let apart = cylinder.origin - origin;
            let apart = apart - axis * axis.dot(apart);
            (apart.length() - cylinder.radius, apart.normalize_or_zero())
        }
        _ => return false,
    };
    let mut reached: f64 = 0.0;
    for coedge in body.face(face).loops.iter().flatten() {
        let Curve::Circle(circle) = body.curve(body.edge(coedge.edge).curve) else {
            return false;
        };
        let about = from_the_axis(circle.center, origin, axis) <= room
            && circle.axis.cross(axis).length() <= Scale::RELATIVE;
        if !about {
            return false;
        }
        reached = reached.max(circle.radius + from_the_axis(circle.center, origin, axis));
    }
    let bulged = (body.bulges(face, toward).into_iter())
        .map(|at| from_the_axis(at, origin, axis))
        .fold(0.0, f64::max);
    let eps = body.scale().eps();
    let past = eps * eps / (2.0 * reached.max(eps));
    toward != DVec3::ZERO && reached <= outside + past && bulged + room < outside
}
