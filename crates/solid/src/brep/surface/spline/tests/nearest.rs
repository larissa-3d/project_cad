//! How far a place stands from a free-form surface, and where the surface is
//! nearest it, against the closed forms of the round patches.
//!
//! Closes #1406 — its second criterion's distances only; its points and
//! normals are answered in `brep/surface/spline/tests.rs`.
//! - Distances of a cylinder, a sphere and a torus written as rational patches
//!   agree with the closed forms to 1e-12, inside and outside —
//!   `the_distance_to_the_three_round_patches_is_the_closed_form_inside_and_out`
//! - nothing is nearer than the radius from the centre of the sphere —
//!   `nothing_of_a_sphere_is_nearer_its_centre_than_its_radius`
//!
//! Closes #1415 — the word for a nearest place not proven only; its criteria
//! are answered in `brep/domain/tests/free_form.rs` and the files it names.
//! - A nearest place that could not be proven is said as such, in its own
//!   words, rather than as a body holding a free form —
//!   `a_nearest_place_that_is_not_proven_is_said_in_a_word_of_its_own`

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::{CLOSE, Stand, Turned, UPRIGHT, crossed, cylinder, held, sphere, stands, torus};
use crate::brep::knots::tests::clamped;
use crate::brep::surface::Surface;
use crate::brep::surface::spline::{SplineSurface, WrittenSurface};

/// Each round patch with how far off it a place may stand and still have its
/// foot where the normal there says: short of its axis, its centre or its ring
/// inside, and of the axis of the torus outside.
fn shapes() -> [(Turned, &'static [f64]); 3] {
    const ROUND: &[f64] = &[-9.0, -3.0, -1e-3, 0.0, 1e-6, 1e-2, 3.0, 40.0];
    const TUBE: &[f64] = &[-5.5, -1.0, -1e-3, 0.0, 1e-6, 1e-2, 3.0, 8.0];
    [(cylinder(), ROUND), (sphere(), ROUND), (torus(), TUBE)]
}

/// The patch as its kind, for the questions a surface alone answers.
fn spline(shape: &Turned, stand: &Stand) -> SplineSurface {
    held(shape.written(stand))
}

#[test]
fn the_distance_to_the_three_round_patches_is_the_closed_form_inside_and_out() {
    for stand in stands() {
        for (shape, offs) in shapes() {
            let what = shape.what;
            let patch = shape.held(&stand);
            for at in shape.places() {
                let (foot, normal) = (shape.point(at, &stand), shape.normal(at, &stand));
                for &off in offs {
                    let place = foot + normal * off;
                    let read = patch.distance(place);
                    assert!(
                        (read - off).abs() < stand.close,
                        "{what}: {place} stands {off} off it over {at}, read {read}"
                    );
                    let back = patch.point(patch.parameters(place));
                    assert!(
                        back.distance(foot) < 1e-8,
                        "{what}: the parameters of {place} are those of {back}, not of {foot}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_patch_read_across_signs_its_distance_the_other_way() {
    for (shape, offs) in shapes() {
        let across = Surface::Spline(held(crossed(&shape.written(&UPRIGHT))));
        for at in shape.places() {
            for &off in offs {
                let place = shape.point(at, &UPRIGHT) + shape.normal(at, &UPRIGHT) * off;
                let read = across.distance(place);
                assert!(
                    (read + off).abs() < CLOSE,
                    "{}: {off} off it over {at}, read {read}",
                    shape.what
                );
            }
        }
    }
}

#[test]
fn a_place_has_a_foot_within_a_distance_a_little_over_its_own_and_none_within_a_little_less() {
    for stand in stands() {
        for (shape, offs) in shapes() {
            let what = shape.what;
            let patch = spline(&shape, &stand);
            let surface = Surface::Spline(patch.clone());
            for at in shape.places().into_iter().step_by(3) {
                let expected = shape.point(at, &stand);
                for &off in offs.iter().filter(|off| off.abs() >= 1e-2) {
                    let place = expected + shape.normal(at, &stand) * off;
                    let far = off.abs();

                    let foot = patch
                        .nearest(place, far * 1.001)
                        .unwrap_or_else(|declined| panic!("{what}, {off} off: {declined:?}"))
                        .unwrap_or_else(|| panic!("{what}: no foot {off} off, over {at}"));
                    assert!(
                        (foot.distance - far).abs() < stand.close,
                        "{what}: a foot {} away, {off} off",
                        foot.distance
                    );
                    assert!(foot.point.distance(expected) < 1e-8, "{what}, {off} off");
                    assert!(
                        surface.point(foot.at).distance(foot.point) < stand.close,
                        "{what}: the foot's parameters are another point's"
                    );

                    let short = patch.nearest(place, far * 0.999);
                    assert_eq!(short, Ok(None), "{what}: {off} off, over {at}");
                }
            }
        }
    }
}

/// Every point of the sphere is as near its centre as any other. Short of the
/// radius the answer is that nothing is; past it, no one foot is the nearest,
/// and the search declines rather than hand back one it could not prove.
#[test]
fn nothing_of_a_sphere_is_nearer_its_centre_than_its_radius() {
    for stand in stands() {
        let patch = spline(&sphere(), &stand);
        for within in [5e-3, 1.0, 5.0, 9.0] {
            assert_eq!(patch.nearest(stand.origin, within), Ok(None), "{within}");
        }
        for within in [9.99, 9.999_999, 10.0 - 1e-9] {
            let found = patch.nearest(stand.origin, within);
            assert!(
                !matches!(found, Ok(Some(_))),
                "within {within} of its centre: {found:?}"
            );
        }
        for within in [10.0 + 1e-9, 11.0, 1000.0] {
            match patch.nearest(stand.origin, within) {
                Err(_) => {}
                Ok(Some(foot)) => assert!((foot.distance - 10.0).abs() < stand.close, "{foot:?}"),
                Ok(None) => panic!("the sphere is within {within} of its centre"),
            }
        }
        let read = Surface::Spline(patch).distance(stand.origin);
        assert!(
            (read + 10.0).abs() < stand.close,
            "its centre is read {read} off it"
        );
    }
}

/// A flat square 10 wide on the ground, facing up.
fn square() -> SplineSurface {
    held(WrittenSurface {
        degrees: [1, 1],
        counts: [2, 2],
        poles: vec![
            DVec3::ZERO,
            DVec3::Y * 10.0,
            DVec3::X * 10.0,
            DVec3::new(10.0, 10.0, 0.0),
        ],
        weights: None,
        knots: [vec![(0.0, 2), (1.0, 2)], vec![(0.0, 2), (1.0, 2)]],
    })
}

#[test]
fn a_place_past_the_border_has_its_foot_on_the_side_or_the_corner_nearest_it() {
    let patch = square();
    for (place, at, far) in [
        (DVec3::new(4.0, 7.0, 5.0), DVec2::new(0.4, 0.7), 5.0),
        (DVec3::new(4.0, -3.0, 4.0), DVec2::new(0.4, 0.0), 5.0),
        (DVec3::new(13.0, 14.0, 0.0), DVec2::new(1.0, 1.0), 5.0),
        (DVec3::new(-2.0, 13.0, -6.0), DVec2::new(0.0, 1.0), 7.0),
        (
            DVec3::new(10.0 + 1e-6, 5.0, 0.0),
            DVec2::new(1.0, 0.5),
            1e-6,
        ),
    ] {
        let foot = patch
            .nearest(place, 8.0)
            .expect("the search ends")
            .expect("the square is within 8 of it");
        assert!((foot.distance - far).abs() < CLOSE, "{place}: {foot:?}");
        assert!((foot.at - at).length() < 1e-9, "{place}: {foot:?}");
        assert_eq!(patch.nearest(place, far * 0.99), Ok(None), "{place}");

        let read = Surface::Spline(patch.clone()).distance(place).abs();
        assert!((read - far).abs() < CLOSE, "{place} is read {read} off");
    }
}

/// Three quarters of a wall about Z written in seventeen thousand strips, each
/// a hair nearer the axis at its middle than at its ends: seen from the axis,
/// every one of them has to be looked into, and the search gives up first. The
/// word is read as it is written, which says the same whether or not there is
/// one yet: no other of the kernel's will do.
#[test]
fn a_nearest_place_that_is_not_proven_is_said_in_a_word_of_its_own() {
    const STRIPS: usize = 17_000;
    let inner: Vec<(f64, usize)> = (1..STRIPS)
        .map(|rank| (rank as f64 / STRIPS as f64, 1))
        .collect();
    let rows = STRIPS + 2;
    let patch = held(WrittenSurface {
        degrees: [2, 1],
        counts: [rows, 2],
        poles: (0..2 * rows)
            .map(|rank| {
                let turn = 1.5 * PI * (rank / 2) as f64 / (rows - 1) as f64;
                let way = DVec2::from_angle(turn);
                (way * 10.0).extend(if rank % 2 == 0 { -5.0 } else { 5.0 })
            })
            .collect(),
        weights: None,
        knots: [clamped(2, &inner), clamped(1, &[])],
    });
    let near = patch.nearest(DVec3::X * 9.0, 20.0);
    assert!(matches!(near, Ok(Some(_))), "beside the wall: {near:?}");
    let declined = patch
        .nearest(DVec3::ZERO, 20.0)
        .expect_err("the search ends");
    assert_eq!(format!("{declined:?}"), "Unproven");
}
