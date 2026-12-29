//! The curves two walls meet along, read from the wall their face is laid on
//! (#1209). A wall counts its angles from a reference told by its axis alone,
//! and a rounding of the axis may turn it a quarter: of two walls a file writes
//! for one, about (0, -1, 0) and about (1.11e-15, -1, 0), one counts from X and
//! the other from Z. Both faces are laid on the first, and a curve still read
//! from the second would bound its face a quarter turn from where it runs.
//!
//! The wall of the curve is turned to the reference and left where it stands: a
//! curve two walls touch along has one of them moved onto the touch, and taken
//! back it would part at its crossing. An elliptic wall's reference is its own
//! major half-axis, so it is the laid one that is taken. A curve read along the
//! rulings of a cone counts its parameter from the reference too, and its
//! components round from it: the edge is read again there, on the component
//! and over the stretch it stood on, and left as it was where none is found.

use glam::DVec3;

use crate::brep::curve::{Curve, Meet, Wall};
use crate::brep::scale::Scale;
use crate::brep::surface::{Cone, Cylinder, Plane, Sphere, Surface, Torus};
use crate::brep::topology::{Body, Face};

/// How far along an edge it is held to run where it ran.
const PLACES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

impl Body {
    /// Reads each curve two walls meet along round `face` from the reference of
    /// `laid`, the surface the face is laid on, where one of its two walls is
    /// that surface within `eps`: of a body each of whose edges has its own
    /// curve.
    pub(super) fn rewalled(&mut self, face: &Face, laid: &Surface, eps: f64) {
        let Some(wall) = walled(laid) else {
            return;
        };
        for coedge in face.loops.iter().flatten() {
            let edge = &mut self.edges[coedge.edge.0 as usize];
            let Curve::Meet(meet) = &mut self.curves[edge.curve.0 as usize] else {
                continue;
            };
            let mut rewalled = *meet;
            let own = match meet.own(&wall, eps) {
                Some(true) => &mut rewalled.first,
                Some(false) => &mut rewalled.second,
                None => continue,
            };
            let Some(turned) = turned(own, &wall) else {
                continue;
            };
            *own = turned;
            if let Some((again, from)) = read_again(meet, rewalled, [edge.from, edge.to], eps) {
                *meet = again;
                edge.to = from + (edge.to - edge.from);
                edge.from = from;
            }
        }
    }
}

fn walled(surface: &Surface) -> Option<Wall> {
    Some(match surface {
        Surface::Plane(plane) => Wall::Plane(*plane),
        Surface::Cylinder(cylinder) => Wall::Cylinder(*cylinder),
        Surface::Cone(cone) => Wall::Cone(*cone),
        Surface::Elliptic(oval) => Wall::Elliptic(*oval),
        Surface::Sphere(sphere) => Wall::Sphere(*sphere),
        Surface::Torus(torus) => Wall::Torus(*torus),
        Surface::Spline(_) => return None,
    })
}

/// `own` counting its angles from the reference of `laid`: none where it does.
fn turned(own: &Wall, laid: &Wall) -> Option<Wall> {
    let [from, to] = [own, laid].map(reference);
    if from.dot(to) > 0.0 && from.cross(to).length() <= Scale::RELATIVE {
        return None;
    }
    let axis = own.axis();
    let u = to.reject_from_normalized(axis).normalize();
    let v = axis.cross(u);
    Some(match *own {
        Wall::Plane(own) => Wall::Plane(Plane { u, v, ..own }),
        Wall::Cylinder(own) => Wall::Cylinder(Cylinder { u, v, ..own }),
        Wall::Cone(own) => Wall::Cone(Cone { u, v, ..own }),
        Wall::Elliptic(_) => *laid,
        Wall::Sphere(own) => Wall::Sphere(Sphere { u, v, ..own }),
        Wall::Torus(own) => Wall::Torus(Torus { u, v, ..own }),
    })
}

fn reference(wall: &Wall) -> DVec3 {
    match wall {
        Wall::Plane(plane) => plane.u,
        Wall::Cylinder(cylinder) => cylinder.u,
        Wall::Cone(cone) => cone.u,
        Wall::Elliptic(oval) => oval.u,
        Wall::Sphere(sphere) => sphere.u,
        Wall::Torus(torus) => torus.u,
    }
}

/// The component of the curve `to` runs on that the stretch of `meet` from
/// `from` to `end` runs along within `eps`, and where that stretch starts on
/// it.
fn read_again(meet: &Meet, to: Meet, [from, end]: [f64; 2], eps: f64) -> Option<(Meet, f64)> {
    let places = PLACES.map(|share| {
        let at = from + (end - from) * share;
        (at, meet.point(at))
    });
    [to.component, 1 - to.component]
        .into_iter()
        .map(|component| Meet { component, ..to })
        .find_map(|again| {
            let period = again.period()?;
            let found = places.map(|(at, point)| again.parameter(point) - at);
            [0.0].into_iter().chain(found).find_map(|shift| {
                (places.iter())
                    .all(|&(at, point)| again.point(at + shift).distance(point) <= eps)
                    .then(|| match shift {
                        0.0 => (again, from),
                        _ => (again, (from + shift).rem_euclid(period)),
                    })
            })
        })
}
