//! What [`Surface::tangents`] and [`Surface::pace`] say of a moving place is
//! how [`Surface::point`] and [`Surface::parameters`] move (#1317): in closed
//! form where it is short, and read off two places a step apart elsewhere.

use super::*;

/// How far each side of a place its derivative is read from.
const STEP: f64 = 1e-4;

/// No coordinate, no length and no radius of the surfaces is past this.
const SIZE: f64 = 16.0;

/// What a derivative of a function read off two places a [`STEP`] each side
/// of one may be wrong by: a sixth of the step's square times the third
/// derivative, `third` at most, and the last bits of the two places over the
/// step between them.
fn off_by_the_step(third: f64) -> f64 {
    STEP * STEP / 6.0 * third + 16.0 * f64::EPSILON * SIZE / STEP
}

/// One surface of each kind, about a leaning axis off the origin where it has
/// one, and the parameters of places on it: none closer than 1 to the axis,
/// nor to the centre of a meridian circle, and none by the cut of a chart.
fn one_of_each() -> [(&'static str, Surface); 6] {
    let (through, axis) = (DVec3::new(1.0, -3.0, 2.0), DVec3::new(2.0, 1.0, 2.0) / 3.0);
    let across = axis.any_orthonormal_vector();
    let slope = [DVec2::new(0.0, 3.0), DVec2::new(5.0, 6.0)];
    let ring = [DVec2::new(1.0, 6.0), DVec2::new(1.0, 8.0)];
    [
        ("a plane", Surface::Plane(Plane::through(through, axis).0)),
        (
            "a cylinder",
            Surface::Cylinder(Cylinder::about(through, axis, 4.0)),
        ),
        ("a cone", Surface::Cone(Cone::through(through, axis, slope))),
        (
            "an elliptic wall",
            Surface::Elliptic(EllipticCylinder::about(through, axis, across * 6.0, 3.5)),
        ),
        (
            "a sphere",
            Surface::Sphere(Sphere::through(through, axis, 1.0, 5.0)),
        ),
        (
            "a torus",
            Surface::Torus(Torus::through(through, axis, ring[0], 2.0, ring[1])),
        ),
    ]
}

fn places() -> impl Iterator<Item = DVec2> {
    [-2.5, 0.4, 1.9]
        .into_iter()
        .flat_map(|round| [-0.7, 1.1].map(|up| DVec2::new(round, up)))
}

/// The axis a surface turns about, and a point of it.
fn axis_of(surface: &Surface) -> Option<[DVec3; 2]> {
    match surface {
        Surface::Plane(_) | Surface::Elliptic(_) => None,
        Surface::Cylinder(cylinder) => Some([cylinder.origin, cylinder.axis]),
        Surface::Cone(cone) => Some([cone.origin, cone.axis]),
        Surface::Sphere(sphere) => Some([sphere.origin, sphere.axis]),
        Surface::Torus(torus) => Some([torus.origin, torus.axis]),
        Surface::Spline(_) => unreachable!("no step makes a free form"),
    }
}

#[test]
fn a_surface_s_tangents_are_how_fast_its_point_moves_with_each_parameter() {
    for (kind, surface) in one_of_each() {
        for at in places() {
            for (tangent, way) in surface.tangents(at).into_iter().zip(DVec2::AXES) {
                let ahead = surface.point(at + way * STEP);
                let behind = surface.point(at - way * STEP);
                let moves = (ahead - behind) / (2.0 * STEP);
                let off = (tangent - moves).length();
                assert!(
                    off <= off_by_the_step(SIZE),
                    "{kind} at {at} along {way}: {tangent} for {moves}, {off:.1e} off"
                );
            }
        }
    }
}

#[test]
fn turning_about_its_axis_a_surface_s_point_moves_square_to_it_by_its_distance() {
    for (kind, surface) in one_of_each() {
        let Some([origin, axis]) = axis_of(&surface) else {
            continue;
        };
        for at in places() {
            let [round, _] = surface.tangents(at);
            let turned = axis.cross(surface.point(at) - origin);
            assert!(
                (round - turned).length() <= CLOSE,
                "{kind} at {at}: {round} for {turned}"
            );
        }
    }
}

#[test]
fn along_a_ruling_a_surface_s_point_moves_by_what_its_parameter_does() {
    for (kind, surface) in one_of_each() {
        if matches!(surface, Surface::Sphere(_) | Surface::Torus(_)) {
            continue;
        }
        for at in places() {
            let [_, up] = surface.tangents(at);
            let moved = surface.point(at + DVec2::Y) - surface.point(at);
            assert!(
                (up - moved).length() <= CLOSE,
                "{kind} at {at}: {up} for {moved}"
            );
        }
    }
}

#[test]
fn a_point_running_on_a_surface_paces_as_its_parameters_were_run() {
    for (kind, surface) in one_of_each() {
        for at in places() {
            let [round, up] = surface.tangents(at);
            for run in [DVec2::X, DVec2::Y, DVec2::new(0.8, -1.3)] {
                let pace = surface.pace(surface.point(at), round * run.x + up * run.y);
                assert!(
                    (pace - run).length() <= CLOSE,
                    "{kind} at {at}: {pace} for {run}"
                );
            }
        }
    }
}

/// The third derivative of the parameters of a point passing at a speed of 1,
/// no closer than 1 to the axis nor to the centre of a meridian circle: that
/// of an angle about a place 1 away, 2 at most, and with it what the distance
/// to the axis bends by on its way, 3 and 3/2 at most.
const BENDS: f64 = 6.5;

#[test]
fn a_point_running_past_a_surface_paces_as_its_parameters_move() {
    let speeds = [
        DVec3::X,
        DVec3::Y,
        DVec3::Z,
        DVec3::new(-2.0, 2.0, 1.0) / 3.0,
    ];
    for (kind, surface) in one_of_each() {
        for at in places() {
            for aside in [-0.5, 0.5] {
                let point = surface.point(at) + surface.normal(at) * aside;
                for speed in speeds {
                    let pace = surface.pace(point, speed);
                    let ahead = surface.parameters(point + speed * STEP);
                    let behind = surface.parameters(point - speed * STEP);
                    let moves = (ahead - behind) / (2.0 * STEP);
                    let off = (pace - moves).length();
                    assert!(
                        off <= off_by_the_step(BENDS),
                        "{kind}, {aside} off {at}, run along {speed}: {pace} for {moves}, \
                         {off:.1e} off"
                    );
                }
            }
        }
    }
}

#[test]
fn the_angle_about_an_axis_does_not_turn_for_a_point_on_it() {
    let axis = DVec3::Z;
    let ring = [DVec2::new(0.0, 6.0), DVec2::new(0.0, 8.0)];
    let slope = [DVec2::new(0.0, 3.0), DVec2::new(5.0, 6.0)];
    for (kind, surface) in [
        (
            "a cylinder",
            Surface::Cylinder(Cylinder::about(DVec3::ZERO, axis, 4.0)),
        ),
        (
            "a cone",
            Surface::Cone(Cone::through(DVec3::ZERO, axis, slope)),
        ),
        (
            "a sphere",
            Surface::Sphere(Sphere::through(DVec3::ZERO, axis, 0.0, 5.0)),
        ),
        (
            "a torus",
            Surface::Torus(Torus::through(DVec3::ZERO, axis, ring[0], 2.0, ring[1])),
        ),
    ] {
        for speed in [DVec3::X, DVec3::Y, DVec3::Z, DVec3::ONE] {
            let pace = surface.pace(DVec3::Z * 5.0, speed);
            assert!(
                pace.x == 0.0 && pace.y.is_finite(),
                "{kind}, along {speed}: {pace}"
            );
        }
    }
}
