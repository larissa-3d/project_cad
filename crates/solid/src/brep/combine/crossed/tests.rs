use glam::{DVec2, DVec3};

use super::*;
use crate::brep::canonical::{Apart, Planes};
use crate::brep::curve::Circle;
use crate::brep::surface::{Cone, Cylinder, Plane, Sphere};

fn rim() -> [Surface; 2] {
    let (floor, _) = Plane::through(DVec3::ZERO, DVec3::Z);
    let wall = Cylinder::about(DVec3::ZERO, DVec3::Z, 5.0);
    [Surface::Plane(floor), Surface::Cylinder(wall)]
}

#[test]
fn a_crossing_left_unsolved_on_a_pair_the_kernel_builds_declines_rather_than_being_skipped() {
    let scale = Scale::of(20.0);
    let support = rim();
    let support: Vec<(&Surface, Scale)> = support.iter().map(|own| (own, scale)).collect();
    let (side, _) = Plane::through(DVec3::new(1.0, 0.0, 0.0), DVec3::X);
    assert!(
        !left_to_a_declined_pair(&support, &Surface::Plane(side)),
        "a plane both surfaces of the rim are decided against owes the crossing"
    );
    let point = Cone::through(
        DVec3::new(0.0, 0.0, 2.0),
        DVec3::X,
        [DVec2::new(0.0, 3.0), DVec2::new(6.0, 0.0)],
    );
    assert!(
        !left_to_a_declined_pair(&support, &Surface::Cone(point)),
        "a cone off the rim's axis is built since #577, and owes the crossing"
    );
    let ball = Sphere::through(DVec3::new(3.0, 0.0, 2.0), DVec3::X, 0.0, 2.0);
    assert!(
        left_to_a_declined_pair(&support, &Surface::Sphere(ball)),
        "a ball off the rim's axis is a pair the kernel declines unless clear"
    );
}

fn scale() -> Scale {
    Scale::of(20.0)
}

/// A cylinder of radius 3.5 about Y and another of the same radius about a
/// line leaning 45 degrees off it, standing along Z so that the two overlap by
/// `overlap`; the circle the first has `up` along its axis, registered on it
/// and on a plane across it: the registry, the circle's rank and the second
/// cylinder.
fn a_circle_of_a_cylinder_beside_another(overlap: f64, up: f64) -> (Registry, usize, SurfaceId) {
    let first = Cylinder::about(DVec3::ZERO, DVec3::Y, 3.5);
    let leaning = DVec3::new(1.0, -1.0, 0.0).normalize();
    let second = Cylinder::about(DVec3::new(0.0, 0.0, overlap - 7.0), leaning, 3.5);
    let (across, _) = Plane::through(first.axis * up, first.axis);
    let surfaces = [
        Surface::Cylinder(first),
        Surface::Plane(across),
        Surface::Cylinder(second),
    ];
    let mut registry = Registry::new(
        scale(),
        Apart::of(&surfaces, |_| scale()),
        Planes::default(),
    );
    let curve = registry.register(
        Curve::Circle(Circle::on(&first, up)),
        &[SurfaceId(0), SurfaceId(1)],
    );
    (registry, curve, SurfaceId(2))
}

#[test]
fn a_curve_beside_the_one_point_two_cylinders_decided_to_touch_share_touches_the_other_wherever_it_comes_within_the_tolerance()
 {
    let eps = scale().eps();
    let (registry, curve, other) = a_circle_of_a_cylinder_beside_another(eps / 2.0, 32.0 * eps);
    let touches = touches(&registry, curve, other);
    assert!(
        !touches.at.is_empty(),
        "the walls overlap by half a tolerance and touch at a point: {touches:?}"
    );
    assert!(
        touches.along,
        "the circle passes {:e} from that point, a long way past the tolerance, and \
         {:e} inside the other wall, and reads as touching it only at the point: {touches:?}",
        32.0 * eps,
        eps / 2.0
    );
}

#[test]
fn two_cylinders_overlapping_touch_at_one_point_up_to_the_tolerance_and_no_further() {
    let eps = scale().eps();
    for (overlap, along) in [(0.9, true), (1.1, false)] {
        let (registry, curve, other) =
            a_circle_of_a_cylinder_beside_another(overlap * eps, 32.0 * eps);
        let touches = touches(&registry, curve, other);
        assert_eq!(touches.along, along, "{overlap} tolerances: {touches:?}");
    }
}

#[test]
fn a_curve_of_a_cylinder_touching_a_cone_at_one_point_touches_the_cone_wherever_it_stands() {
    let radius_over_height = 0.5;
    let cone = Cone::through(
        DVec3::ZERO,
        DVec3::Z,
        [DVec2::ZERO, DVec2::new(8.0, 8.0 * radius_over_height)],
    );
    let place = DVec3::new(4.0 * radius_over_height, 0.0, 4.0);
    let outward = DVec3::new(1.0, 0.0, -radius_over_height).normalize();
    for (overlap, along) in [(0.5, true), (500.0, false)] {
        let axis = place + outward * (1.5 - overlap * scale().eps());
        let wall = Cylinder::about(axis, DVec3::Y, 1.5);
        let surfaces = [Surface::Cylinder(wall), Surface::Cone(cone)];
        let mut registry = Registry::new(
            scale(),
            Apart::of(&surfaces, |_| scale()),
            Planes::default(),
        );
        let beside = 32.0 * scale().eps();
        let curve = registry.register(Curve::Circle(Circle::on(&wall, beside)), &[SurfaceId(0)]);
        let touches = touches(&registry, curve, SurfaceId(1));
        assert_eq!(touches.along, along, "{overlap} tolerances: {touches:?}");
    }
}

#[test]
fn a_curve_beside_two_cylinders_crossing_in_a_loop_touches_the_other_nowhere_wherever_it_stands() {
    let eps = scale().eps();
    let (registry, curve, other) = a_circle_of_a_cylinder_beside_another(500.0 * eps, 32.0 * eps);
    let touches = touches(&registry, curve, other);
    assert!(
        !touches.along,
        "the walls overlap by five hundred tolerances and cross in a loop of their own: {touches:?}"
    );
}

#[test]
fn a_curve_on_a_cylinder_whose_axis_meets_another_of_its_radius_touches_it_at_the_two_nodes_alone()
{
    let first = Cylinder::about(DVec3::ZERO, DVec3::Y, 3.5);
    let leaning = DVec3::new(1.0, -1.0, 0.0).normalize();
    let second = Cylinder::about(DVec3::ZERO, leaning, 3.5);
    let surfaces = [Surface::Cylinder(first), Surface::Cylinder(second)];
    let mut registry = Registry::new(
        scale(),
        Apart::of(&surfaces, |_| scale()),
        Planes::default(),
    );
    let curve = registry.register(Curve::Circle(Circle::on(&first, 2.0)), &[SurfaceId(0)]);
    let touches = touches(&registry, curve, SurfaceId(1));
    assert!(
        !touches.along,
        "the walls cross along two ellipses, which touch nowhere else: {touches:?}"
    );
    assert_eq!(touches.at.len(), 2, "{touches:?}");
    for node in &touches.at {
        assert!(
            first.distance(*node).abs() < 1e-9 && second.distance(*node).abs() < 1e-9,
            "{node:?} is no node of the two walls"
        );
    }
}

#[test]
fn a_circle_a_hair_beside_the_node_of_two_cylinders_crosses_the_other_on_both_sides_of_it() {
    let first = Cylinder::about(DVec3::ZERO, DVec3::Y, 3.5);
    let leaning = DVec3::new(1.0, -1.0, 0.0).normalize();
    let second = Cylinder::about(DVec3::ZERO, leaning, 3.5);
    let surfaces = [Surface::Cylinder(first), Surface::Cylinder(second)];
    let mut registry = Registry::new(
        scale(),
        Apart::of(&surfaces, |_| scale()),
        Planes::default(),
    );
    let beside = 32.0 * scale().eps();
    let circle = Curve::Circle(Circle::on(&first, beside));
    let curve = registry.register(circle.clone(), &[SurfaceId(0)]);
    let touches = touches(&registry, curve, SurfaceId(1));
    let Crossings::At(found) = crossings_lying(&circle, &[], &surfaces[1], scale(), &touches)
    else {
        panic!("points expected");
    };
    for node in [DVec3::Z * 3.5, DVec3::Z * -3.5] {
        let near: Vec<_> = found
            .iter()
            .filter(|crossing| crossing.point.distance(node) < 1.0)
            .collect();
        assert_eq!(near.len(), 2, "beside {node}: {found:?}");
        assert!(
            near[0].point.x * near[1].point.x < 0.0,
            "one crossing each side of {node}: {near:?}"
        );
    }
}
