//! What a free-form surface makes with another: nothing the kernel can say,
//! but that a patch is itself.
//!
//! Closes #1406 — the last half of its fourth criterion only; what a body
//! holding one declines is answered in `body/exact/tests/free_form.rs`.
//! - The relation of a free form with each other kind of surface is
//!   `Unsupported` —
//!   `the_relation_of_a_free_form_with_every_kind_of_surface_is_unsupported`

use glam::{DVec2, DVec3};

use super::*;
use crate::brep::curve::{Circle, SplineCurve};
use crate::brep::knots::tests::quarter;
use crate::brep::relation::{Crossings, crossings};
use crate::brep::surface::{Cone, EllipticCylinder, Sphere, SplineSurface, Torus, WrittenSurface};

/// A dome 30 by 20 standing over the ground, its middle pole `rise` above the
/// others.
fn dome(rise: f64) -> Surface {
    let poles = (0..9).map(|rank| {
        let height = if rank == 4 { rise } else { 0.0 };
        DVec3::new(
            15.0 * f64::from(rank / 3),
            10.0 * f64::from(rank % 3),
            height,
        )
    });
    let written = WrittenSurface {
        degrees: [2, 2],
        counts: [3, 3],
        poles: poles.collect(),
        weights: None,
        knots: [vec![(0.0, 3), (1.0, 3)], vec![(0.0, 3), (1.0, 3)]],
    };
    Surface::Spline(SplineSurface::try_from(written).expect("the dome is held"))
}

/// One surface of each kind, each across the dome, the first the plane its
/// border lies in.
fn every_kind() -> Vec<Surface> {
    let middle = DVec3::new(15.0, 10.0, 0.0);
    vec![
        plane(DVec3::ZERO, DVec3::Z),
        plane(middle, DVec3::X),
        cylinder(middle, DVec3::Z, 5.0),
        Surface::Cone(Cone::through(
            middle,
            DVec3::Z,
            [DVec2::new(0.0, 4.0), DVec2::new(6.0, 10.0)],
        )),
        Surface::Elliptic(EllipticCylinder::about(
            middle,
            DVec3::Z,
            DVec3::X * 6.0,
            3.0,
        )),
        Surface::Sphere(Sphere::through(middle, DVec3::Z, 0.0, 4.0)),
        Surface::Torus(Torus::through(
            middle,
            DVec3::Z,
            DVec2::new(0.0, 8.0),
            2.0,
            DVec2::new(0.0, 10.0),
        )),
    ]
}

#[test]
fn the_relation_of_a_free_form_with_every_kind_of_surface_is_unsupported() {
    let dome = dome(5.0);
    for other in every_kind() {
        assert_eq!(
            relation(&dome, &other, scale()),
            Relation::Unsupported,
            "the dome first, then {other:?}"
        );
        assert_eq!(
            relation(&other, &dome, scale()),
            Relation::Unsupported,
            "{other:?} first, then the dome"
        );
    }
}

#[test]
fn a_free_form_is_one_surface_with_itself_and_unsupported_with_another() {
    let one = dome(5.0);
    assert_eq!(
        relation(&one, &dome(5.0), scale()),
        Relation::Same { agree: true }
    );
    for other in [dome(6.0), dome(-5.0)] {
        assert_eq!(relation(&one, &other, scale()), Relation::Unsupported);
        assert_eq!(relation(&other, &one, scale()), Relation::Unsupported);
    }
}

#[test]
fn no_crossing_is_told_of_a_curve_and_a_free_form_surface_nor_of_a_free_form_curve_and_any() {
    let dome = dome(5.0);
    let middle = DVec3::new(15.0, 10.0, 0.0);
    let free = Curve::Spline(SplineCurve::try_from(quarter()).expect("the curve is held"));

    let slanted = plane(middle, DVec3::new(0.0, 0.6, 0.8));
    let Relation::Conic(conics) = relation(&slanted, &cylinder(middle, DVec3::Z, 5.0), scale())
    else {
        panic!("a plane at a slant cuts a cylinder along a conic");
    };
    let mut curves = vec![
        Curve::Line(Line::through(middle, DVec3::Z)),
        Curve::Circle(Circle::about(middle, DVec3::X, 4.0)),
        free.clone(),
    ];
    curves.extend(conics.into_iter().map(Curve::Conic));
    for curve in &curves {
        assert_eq!(
            crossings(curve, &dome, scale()),
            Crossings::Unsupported,
            "{curve:?} across the dome"
        );
    }
    for surface in every_kind() {
        assert_eq!(
            crossings(&free, &surface, scale()),
            Crossings::Unsupported,
            "a free-form curve across {surface:?}"
        );
    }
}
