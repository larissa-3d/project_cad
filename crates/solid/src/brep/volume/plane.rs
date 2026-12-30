//! Where a plane or a wall is read from when its face is integrated (#1316).
//!
//! A plane's flux is its offset times the area its loops sweep from the origin
//! of its parameters. An edge read where it stands leaves a gap within the
//! rounding of the body's reach (`closing.rs`), and a loop so left open sweeps
//! the triangle of the gap and that origin besides: the gap's width times the
//! distance of the face from it. That origin is the plane's foot, its point
//! nearest the world's origin, and a face may stand far from it whatever its
//! own size. So such a face is read from one of its own places, from which no
//! gap stands further than the face reaches.
//!
//! A cylinder or an elliptic wall counts a height from the point of its axis
//! nearest the origin, times the angle turned there: what rounding moves on a
//! loop costs as much again as the face stands far. So one a cone meets is read
//! from beside its face too (#1419): the places of that curve are solved for,
//! each off by a rounding of its own. Any other wall is read from the foot.

use glam::DVec3;

use crate::brep::curve::Curve;
use crate::brep::surface::{Cylinder, EllipticCylinder, Plane, Surface};
use crate::brep::topology::{Body, FaceId};

/// How many times its own size a face may stand from the plane's foot and
/// still be read from it, a gap costing it then a few times what it costs a
/// face read from itself. Only the face's size against that distance counts,
/// and a body about the world's origin is not spared: a small face of it to the
/// side of its plane's foot is read from itself too, and gives a flux that may
/// differ by a rounding from the one read from the foot.
pub(super) const FAR: f64 = 4.0;

impl Body {
    /// The surface a face is read on: its own, but for a plane, or a wall
    /// a cone meets, whose face stands more than [`FAR`] times its own
    /// size from the foot, whose parameters are then read from the face's first
    /// place.
    pub(super) fn read_on(&self, face: FaceId) -> Surface {
        let lying = self.face(face);
        let surface = self.surface(lying.surface);
        let is_read_from_beside = match surface {
            Surface::Plane(_) => true,
            Surface::Cylinder(_) | Surface::Elliptic(_) => {
                lying.loops.iter().flatten().any(|coedge| {
                    let curve = self.curve(self.edge(coedge.edge).curve);
                    matches!(curve, Curve::Meet(meet) if meet.is_along_rulings())
                })
            }
            _ => false,
        };
        if !is_read_from_beside {
            return surface.clone();
        }
        let places: Vec<DVec3> = lying
            .loops
            .iter()
            .flatten()
            .flat_map(|coedge| {
                let edge = self.edge(coedge.edge);
                let curve = self.curve(edge.curve);
                [edge.from, (edge.from + edge.to) / 2.0, edge.to].map(|at| curve.point(at))
            })
            .collect();
        let Some(&first) = places.first() else {
            return surface.clone();
        };
        let size = places
            .iter()
            .map(|place| place.distance(first))
            .fold(0.0, f64::max);
        match surface {
            Surface::Plane(plane) => {
                let from_foot = plane.parameters(first);
                if from_foot.length() <= FAR * size {
                    return surface.clone();
                }
                Surface::Plane(Plane {
                    origin: plane.point(from_foot),
                    ..*plane
                })
            }
            Surface::Cylinder(wall) => {
                let height = wall.parameters(first).y;
                Surface::Cylinder(Cylinder {
                    origin: raised(wall.origin, wall.axis, height, size),
                    ..*wall
                })
            }
            Surface::Elliptic(wall) => {
                let height = wall.parameters(first).y;
                Surface::Elliptic(EllipticCylinder {
                    origin: raised(wall.origin, wall.axis, height, size),
                    ..*wall
                })
            }
            _ => surface.clone(),
        }
    }
}

/// The point of an axis through `origin` a wall's heights are read from: level
/// with a place of its face `height` along, where that is more than [`FAR`]
/// times the face's `size`.
fn raised(origin: DVec3, axis: DVec3, height: f64, size: f64) -> DVec3 {
    if height.abs() <= FAR * size {
        origin
    } else {
        origin + axis * height
    }
}
