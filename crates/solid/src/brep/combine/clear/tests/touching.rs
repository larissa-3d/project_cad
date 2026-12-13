//! A band of a torus that only touches a plane along its axis or a cylinder
//! of a parallel axis, read by [`touching`] (#700): let through where the
//! band is bounded by circles about the axis alone, its farthest circle
//! reaches the other surface's cylinder about that axis and no further than
//! the rounding its two crossings read as one point, `ε²/2ρ`, and its bulge
//! stands clear of it by more than the room the boolean gives; kept declined
//! for any other surface, a slant, a band bounded by anything else, a band
//! bulging past the touch, and a surface the farthest circle stands past by
//! more than that rounding — a tolerance, a few, or the 5e-7 the room this
//! file first took let through.

use std::f64::consts::FRAC_PI_2;

use glam::{DVec2, DVec3};

use super::{plate, rod};
use crate::brep::combine::clear::CLEAR;
use crate::brep::combine::clear::round::touching;
use crate::brep::surface::{Surface, Torus};
use crate::brep::topology::{Body, FaceId};
use crate::brep::turned::tests::round::{ball, bent, ring};
use crate::brep::turned::tests::{about_y, ground};
use crate::profile::{Contour, Frame};

/// The room [`touching`] is given, as the boolean gives it: [`CLEAR`] times
/// the tolerance `body` is read at, the other operand reaching no further.
/// What the band's bulge must stand clear by.
fn room(body: &Body) -> f64 {
    CLEAR * body.scale().eps()
}

/// How far the band's farthest circle, of [`FARTHEST`], may stand past the
/// other surface and its two crossings stand within the tolerance `body` is
/// read at of each other: `ε²/2ρ`, the crossings' own reading of a touch, far
/// under the rounding of anything measured here.
fn as_one_point(body: &Body) -> f64 {
    let eps = body.scale().eps();
    eps * eps / (2.0 * FARTHEST)
}

/// The radius of the farthest circle of the fillet's band, from its axis.
const FARTHEST: f64 = 4.0;

/// The radius of the bulging band's crest, from its axis.
const CREST: f64 = 5.0;

/// The radius of the cylinder a parallel axis carries beside the band.
const BESIDE: f64 = 3.0;

/// What a fillet of 1 takes off the rim of a bore of 3 turned whole about Y,
/// the rim 10 along it: the corner `(h, r) = (10, 3)`, the bore's wall back
/// to `(9, 3)`, the quarter of the tube of 1 about `(9, 4)` out to `(10, 4)`,
/// and the top back to the corner. Its band reaches 4 from the axis at its
/// top circle, and never further.
fn fillet_band(degrees: f64) -> Body {
    let section = bent(&[&[
        ([10.0, 3.0], None),
        ([9.0, 3.0], Some(([9.0, 4.0], FRAC_PI_2))),
        ([10.0, 4.0], None),
    ]]);
    Body::turned(&section, ground(), &about_y(degrees)).expect("the fillet's section turns")
}

/// The outer half of the tube of 1 about `(10, 4)`, from `(9, 4)` over its
/// crest at `(10, 5)` to `(11, 4)`, closed along `r = 4`, turned whole about
/// Y: a band bounded by two circles of 4 that bulges out to 5 between them.
fn bulging_band() -> Body {
    let section = bent(&[&[
        ([9.0, 4.0], Some(([10.0, 4.0], -std::f64::consts::PI))),
        ([11.0, 4.0], None),
    ]]);
    Body::turned(&section, ground(), &about_y(360.0)).expect("the half tube turns")
}

/// The one face of `body` on a torus, and that torus.
fn the_band(body: &Body) -> (FaceId, Surface) {
    let bands: Vec<FaceId> = body
        .face_ids()
        .filter(|&face| matches!(body.surface(body.face(face).surface), Surface::Torus(_)))
        .collect();
    let [band] = bands[..] else {
        panic!("one face on a torus, where {bands:?} are");
    };
    (band, *body.surface(body.face(band).surface))
}

fn torus(round: &Surface) -> Torus {
    let Surface::Torus(torus) = round else {
        panic!("{round:?} is no torus");
    };
    *torus
}

/// The surface of the first face of `body` that `kind` holds of.
fn surface_of(body: &Body, kind: impl Fn(&Surface) -> bool) -> Surface {
    *body
        .face_ids()
        .map(|face| body.surface(body.face(face).surface))
        .find(|surface| kind(surface))
        .expect("a face on that surface")
}

/// A way square to the torus's axis, and one square to both.
fn square_to(axis: DVec3) -> (DVec3, DVec3) {
    let out = axis.any_orthonormal_vector();
    (out, axis.cross(out))
}

/// The plane `apart` from the torus's axis, facing away from it, leant from
/// along the axis toward it by `tilt` radians about the line where it stands
/// nearest the torus's centre.
fn plane_beside(round: &Torus, apart: f64, tilt: f64) -> Surface {
    let (out, _) = square_to(round.axis);
    let normal = out * tilt.cos() + round.axis * tilt.sin();
    let centre = round.origin + round.axis * round.center.x;
    let slab = plate(centre + out * apart, normal, 40.0);
    surface_of(&slab, |surface| match surface {
        Surface::Plane(plane) => plane.distance(centre + out * apart).abs() < 1e-12,
        _ => false,
    })
}

/// The cylinder of [`BESIDE`] about the line `apart` from the torus's axis,
/// leant from parallel to it by `tilt` radians.
fn cylinder_beside(round: &Torus, apart: f64, tilt: f64) -> Surface {
    let (out, across) = square_to(round.axis);
    let along = round.axis * tilt.cos() + across * tilt.sin();
    let centre = round.origin + round.axis * round.center.x;
    let shaft = rod(centre + out * apart - along * 20.0, along, BESIDE, 40.0);
    surface_of(&shaft, |surface| matches!(surface, Surface::Cylinder(_)))
}

/// Whether the band of `body` only touches `other`.
fn touches(body: &Body, other: &Surface) -> bool {
    let (band, round) = the_band(body);
    touching(&round, (body, band), other, room(body))
}

#[test]
fn the_fillet_s_band_is_a_torus_about_y_reaching_4_from_its_axis_at_its_top_circle() {
    let body = fillet_band(360.0);
    let (_, round) = the_band(&body);
    let round = torus(&round);
    assert!(
        round.axis.cross(DVec3::Y).length() < 1e-12
            && (round.center.y.abs() - FARTHEST).abs() < 1e-12
            && (round.radius - 1.0).abs() < 1e-12,
        "the fixture's band lies on {round:?}"
    );
}

#[test]
fn a_fillet_s_band_whose_farthest_circle_touches_a_plane_along_its_axis_within_rounding_or_stands_short_of_it_is_let_through()
 {
    let body = fillet_band(360.0);
    let round = torus(&the_band(&body).1);

    for (apart, what) in [
        (FARTHEST, "at its farthest circle"),
        (
            FARTHEST - 0.5 * as_one_point(&body),
            "half what the crossings read as one point in",
        ),
        (FARTHEST + 0.5 * room(&body), "half the room out"),
        (FARTHEST + 1e-3, "a thousandth out, clear of it"),
    ] {
        assert!(
            touches(&body, &plane_beside(&round, apart, 0.0)),
            "the plane along the axis {apart} from it, {what}, is kept declined"
        );
    }
}

#[test]
fn a_fillet_s_band_whose_farthest_circle_touches_a_cylinder_of_a_parallel_axis_within_rounding_or_stands_short_of_it_is_let_through()
 {
    let body = fillet_band(360.0);
    let round = torus(&the_band(&body).1);
    let touch = FARTHEST + BESIDE;

    for (apart, what) in [
        (touch, "at its farthest circle"),
        (
            touch - 0.5 * as_one_point(&body),
            "half what the crossings read as one point in",
        ),
        (touch + 0.5 * room(&body), "half the room out"),
        (touch + 1e-3, "a thousandth out, clear of it"),
    ] {
        assert!(
            touches(&body, &cylinder_beside(&round, apart, 0.0)),
            "the cylinder of 3 whose axis stands {apart} from the band's, {what}, is kept declined"
        );
    }
}

#[test]
fn a_plane_along_the_axis_or_a_parallel_cylinder_the_band_s_farthest_circle_stands_past_by_more_than_rounding_is_kept_declined()
 {
    let body = fillet_band(360.0);
    let round = torus(&the_band(&body).1);
    let eps = body.scale().eps();
    let within = [
        (FARTHEST * 1e-9, "a billionth of its radius in"),
        (2.0 * eps, "twice the tolerance in"),
        (1e-7, "a ten-millionth in"),
        (5e-7, "half the room this file first took in"),
        (1e-3, "a thousandth in"),
    ];

    for (apart, what) in within
        .iter()
        .map(|&(past, what)| (FARTHEST - past, what))
        .chain([(3.5, "through the band"), (0.0, "through the axis")])
    {
        assert!(
            !touches(&body, &plane_beside(&round, apart, 0.0)),
            "the plane along the axis {apart} from it, {what}, is let through"
        );
    }
    let touch = FARTHEST + BESIDE;
    for (apart, what) in within
        .iter()
        .map(|&(past, what)| (touch - past, what))
        .chain([(6.5, "through the band")])
    {
        assert!(
            !touches(&body, &cylinder_beside(&round, apart, 0.0)),
            "the cylinder of 3 whose axis stands {apart} from the band's, {what}, is let through"
        );
    }
}

#[test]
fn a_plane_or_a_cylinder_leaning_off_the_axis_by_more_than_the_kernel_s_relative_tolerance_is_kept_declined()
 {
    let body = fillet_band(360.0);
    let round = torus(&the_band(&body).1);

    for (tilt, let_through) in [(1e-10, true), (1e-8, false), (1e-3, false)] {
        assert_eq!(
            touches(&body, &plane_beside(&round, FARTHEST, tilt)),
            let_through,
            "the plane touching the farthest circle, leant {tilt} rad off the axis"
        );
        assert_eq!(
            touches(&body, &cylinder_beside(&round, FARTHEST + BESIDE, tilt)),
            let_through,
            "the cylinder of 3 touching the farthest circle, leant {tilt} rad off parallel"
        );
    }
}

#[test]
fn a_fillet_s_band_against_a_sphere_a_cone_another_torus_or_a_cylinder_of_its_own_axis_is_kept_declined()
 {
    let body = fillet_band(360.0);
    let round = torus(&the_band(&body).1);
    let sphere = surface_of(
        &Body::turned(&ball(), ground(), &about_y(360.0)).expect("the ball turns"),
        |surface| matches!(surface, Surface::Sphere(_)),
    );
    let cone = surface_of(
        &Body::turned(
            &bent(&[&[([0.0, 0.0], None), ([0.0, 4.0], None), ([4.0, 0.0], None)]]),
            ground(),
            &about_y(360.0),
        )
        .expect("the cone turns"),
        |surface| matches!(surface, Surface::Cone(_)),
    );
    let other_torus = surface_of(
        &Body::turned(&ring(), ground(), &about_y(360.0)).expect("the ring turns"),
        |surface| matches!(surface, Surface::Torus(_)),
    );
    let own_axis = surface_of(
        &rod(
            round.origin + round.axis * (round.center.x - 20.0),
            round.axis,
            10.0,
            40.0,
        ),
        |surface| matches!(surface, Surface::Cylinder(_)),
    );

    for (other, what) in [
        (sphere, "a sphere"),
        (cone, "a cone"),
        (other_torus, "another torus"),
        (own_axis, "a cylinder about the torus's own axis"),
    ] {
        assert!(
            !touches(&body, &other),
            "the band against {what} is let through"
        );
    }
}

#[test]
fn a_band_bulging_out_between_its_circles_toward_a_plane_or_a_cylinder_is_kept_declined_unless_its_crest_stands_clear_by_more_than_the_room()
 {
    let body = bulging_band();
    let round = torus(&the_band(&body).1);
    let room = room(&body);

    for (apart, let_through, what) in [
        (CREST + 2.0 * room, true, "twice the room past its crest"),
        (CREST + 0.5 * room, false, "half the room past its crest"),
        (CREST - 0.5 * room, false, "half the room inside its crest"),
        (CREST - 1e-3, false, "a thousandth inside its crest"),
        (FARTHEST, false, "at its circles, through its bulge"),
    ] {
        assert_eq!(
            touches(&body, &plane_beside(&round, apart, 0.0)),
            let_through,
            "the plane along the axis {apart} from it, {what}"
        );
        assert_eq!(
            touches(&body, &cylinder_beside(&round, apart + BESIDE, 0.0)),
            let_through,
            "the cylinder of 3 whose axis stands {} from the band's, {what}",
            apart + BESIDE
        );
    }
}

#[test]
fn a_band_bounded_by_meridians_or_by_the_curve_a_slanted_plane_cuts_it_along_is_kept_declined() {
    let half = fillet_band(180.0);
    let round = torus(&the_band(&half).1);
    assert!(
        !touches(&half, &plane_beside(&round, FARTHEST, 0.0)),
        "the band turned half way, bounded by two meridians, is let through"
    );

    let whole = Body::turned(&ring(), ground(), &about_y(360.0)).expect("the ring turns");
    let normal = DVec3::new(0.5, 3f64.sqrt() / 2.0, 0.0);
    let u = normal.any_orthonormal_vector();
    let slab = Body::raised(
        &Contour::rectangle(DVec2::splat(-30.0), DVec2::splat(30.0)),
        &[],
        Frame {
            origin: DVec3::Y * 3.0,
            u,
            v: normal.cross(u),
        },
        normal * 20.0,
    )
    .expect("the slab raises");
    let cut = whole
        .cut_by(&slab)
        .expect("the ring is cut at 30° through its centre, as #624 cuts one");
    let ring_round = torus(&surface_of(&whole, |surface| {
        matches!(surface, Surface::Torus(_))
    }));
    let crest = ring_round.center.y.abs() + ring_round.radius;
    let others = [
        plane_beside(&ring_round, crest, 0.0),
        cylinder_beside(&ring_round, crest + BESIDE, 0.0),
    ];
    let bands: Vec<FaceId> = cut
        .face_ids()
        .filter(|&face| matches!(cut.surface(cut.face(face).surface), Surface::Torus(_)))
        .collect();
    assert!(!bands.is_empty(), "the cut ring keeps a face on its torus");
    for band in bands {
        let round = *cut.surface(cut.face(band).surface);
        for other in &others {
            assert!(
                !touching(&round, (&cut, band), other, room(&cut)),
                "a piece of the band bounded by the curve a slanted plane cuts it along is let \
                 through against {other:?}"
            );
        }
    }
}
