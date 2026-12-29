//! How a place moving in a surface's parameters moves in space, and how the
//! parameters of a point moving in space move: the derivatives of
//! [`Surface::point`] and of [`Surface::parameters`].

use glam::{DVec2, DVec3};

use super::Surface;

impl Surface {
    /// The derivatives of the point at `at` with respect to its two
    /// parameters.
    pub(in crate::brep) fn tangents(&self, at: DVec2) -> [DVec3; 2] {
        match self {
            Surface::Plane(plane) => [plane.u, plane.v],
            Surface::Cylinder(cylinder) => [
                cylinder.axis.cross(cylinder.radial(at.x)) * cylinder.radius,
                cylinder.axis,
            ],
            Surface::Cone(cone) => {
                let radial = cone.radial(at.x);
                [
                    cone.axis.cross(radial) * cone.radius_at(at.y),
                    cone.axis * cone.ruling.x + radial * cone.ruling.y,
                ]
            }
            Surface::Elliptic(wall) => {
                let (sin, cos) = at.x.sin_cos();
                [
                    wall.v * (wall.minor * cos) - wall.u * (wall.major * sin),
                    wall.axis,
                ]
            }
            Surface::Sphere(sphere) => {
                along_a_meridian_circle(sphere.axis, sphere.radial(at.x), 0.0, sphere.radius, at.y)
            }
            Surface::Spline(patch) => patch.tangents(at),
            Surface::Torus(torus) => along_a_meridian_circle(
                torus.axis,
                torus.radial(at.x),
                torus.center.y,
                torus.radius,
                at.y,
            ),
        }
    }

    /// The derivative of the parameters of a point passing through `point` at
    /// `speed`; the angle about an axis does not turn on that axis.
    pub(in crate::brep) fn pace(&self, point: DVec3, speed: DVec3) -> DVec2 {
        match self {
            // No edge is traced on a free form yet, so none runs across one.
            Surface::Spline(_) => DVec2::ZERO,
            Surface::Plane(plane) => DVec2::new(speed.dot(plane.u), speed.dot(plane.v)),
            Surface::Cylinder(cylinder) => {
                let (turning, _, along) = about(cylinder.origin, cylinder.axis, point, speed);
                DVec2::new(turning, along.x)
            }
            Surface::Cone(cone) => {
                let (turning, _, along) = about(cone.origin, cone.axis, point, speed);
                DVec2::new(turning, along.dot(cone.ruling))
            }
            Surface::Elliptic(wall) => {
                let squashed =
                    |v: DVec3| DVec2::new(v.dot(wall.u) / wall.major, v.dot(wall.v) / wall.minor);
                let (at, run) = (squashed(point - wall.origin), squashed(speed));
                DVec2::new(at.perp_dot(run) / at.length_squared(), speed.dot(wall.axis))
            }
            Surface::Sphere(sphere) => {
                let center = DVec2::new(sphere.center, 0.0);
                round_a_meridian_circle(center, about(sphere.origin, sphere.axis, point, speed))
            }
            Surface::Torus(torus) => {
                round_a_meridian_circle(torus.center, about(torus.origin, torus.axis, point, speed))
            }
        }
    }
}

/// The tangents of a surface whose meridian is a circle of `radius` about a
/// place standing `ring` off the axis, at the angle `phi` along it.
fn along_a_meridian_circle(
    axis: DVec3,
    radial: DVec3,
    ring: f64,
    radius: f64,
    phi: f64,
) -> [DVec3; 2] {
    let (sin, cos) = phi.sin_cos();
    [
        axis.cross(radial) * (ring + radius * cos),
        (axis * cos - radial * sin) * radius,
    ]
}

/// How fast a point passing through `point` at `speed` turns about the axis
/// through `origin`, its `(h, ρ)`, and how fast those run.
fn about(origin: DVec3, axis: DVec3, point: DVec3, speed: DVec3) -> (f64, DVec2, DVec2) {
    let from = point - origin;
    let height = from.dot(axis);
    let radial = from - axis * height;
    let rho = radial.length();
    let rise = speed.dot(axis);
    if rho == 0.0 {
        return (0.0, DVec2::new(height, rho), DVec2::new(rise, 0.0));
    }
    let outward = radial / rho;
    (
        speed.dot(axis.cross(outward)) / rho,
        DVec2::new(height, rho),
        DVec2::new(rise, speed.dot(outward)),
    )
}

fn round_a_meridian_circle(
    center: DVec2,
    (turning, meridian, along): (f64, DVec2, DVec2),
) -> DVec2 {
    let from = meridian - center;
    DVec2::new(turning, along.perp_dot(from) / from.length_squared())
}
