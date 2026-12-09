//! A profile across its axis is turned only within the band of the axis,
//! where the drawing can only have meant it on the axis (#487, #488): past
//! it, the turn is declined.
//!
//! The flats' own turn, which laid such a profile on its axis first, went
//! with them (#579), and its tests with it. The numbers a turn names are
//! still counted on the points the profile was sampled into, as the flats'
//! sweep counted them: the sweep's tests come back here, held to the numbers
//! that count gives when they went, a run one number, an end of a partial
//! turn one more.

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};

use super::*;
use crate::Body;
use crate::Loop;
use crate::brep::Declined;
use crate::profile::Contour;
use crate::soundness::closed;
use crate::turning::{Axis, ON_THE_AXIS, SHORTEST, THINNEST};

const FLAT: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

const V: Axis = Axis {
    origin: DVec2::ZERO,
    direction: DVec2::Y,
};

fn drawn(points: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((Contour::straight(points.to_vec()), Vec::new())),
        sampled: Loop::straight(points),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn square(left: f64) -> Vec<DVec2> {
    vec![
        DVec2::new(left, 0.0),
        DVec2::new(1.0, 0.0),
        DVec2::new(1.0, 1.0),
        DVec2::new(left, 1.0),
    ]
}

#[test]
fn a_profile_across_its_axis_past_the_band_is_declined() {
    for (left, declined) in [(-1.1e-3, true), (-0.9e-3, false)] {
        let across = square(left);
        let profile = drawn(&across);
        let turn = Turn::of(V, TAU, 0.0, &profile);
        let turned = Body::default().tool_turned(&profile, FLAT, &turn);
        if declined {
            assert_eq!(turned, Err(Declined::Profile), "{left} across the axis");
        } else {
            let turned = turned.expect("a square within the band of its axis");
            assert_eq!(
                closed(&turned.triangles()),
                Ok(()),
                "{left} across the axis"
            );
        }
    }
}

fn rectangle(low: DVec2, high: DVec2) -> Vec<DVec2> {
    Contour::rectangle(low, high).corners
}

/// A polygon cut into triangles by a fan from its first corner.
fn fan(points: &[DVec2]) -> Vec<[DVec2; 3]> {
    (1..points.len() - 1)
        .map(|index| [points[0], points[index], points[index + 1]])
        .collect()
}

/// A profile of straight runs as a drawing hands it over: its runs, the
/// points it was sampled into, which the numbers are counted on, and the
/// triangles it is filled with.
fn filled<'a>(
    outline: &'a [DVec2],
    holes: &'a [Vec<DVec2>],
    triangles: &'a [[DVec2; 3]],
) -> Profile<'a> {
    Profile {
        exact: Some((
            Contour::straight(outline.to_vec()),
            holes
                .iter()
                .map(|hole| Contour::straight(hole.clone()))
                .collect(),
        )),
        sampled: Loop::straight(outline),
        sampled_holes: holes.iter().map(|hole| Loop::straight(hole)).collect(),
        triangles,
    }
}

/// How many numbers a turn of `profile` about V by `angle` names.
fn named(profile: &Profile, angle: f64) -> u32 {
    numbers_turned(profile, FLAT, &Turn::of(V, angle, 0.0, profile))
}

/// A rectangle on its axis with a hole a hair from its far side, and the
/// triangles a drawing fills the room between them with.
fn a_wall_a_hair_thin(hair: f64) -> (Vec<DVec2>, Vec<DVec2>, Vec<[DVec2; 3]>) {
    let outline = rectangle(DVec2::ZERO, DVec2::new(5.0, 7.0));
    let hole = vec![
        DVec2::new(3.0, 2.5),
        DVec2::new(3.0, 6.5),
        DVec2::new(5.0 - hair, 6.5),
        DVec2::new(5.0 - hair, 2.5),
    ];
    let (o, h) = (&outline, &hole);
    let quads = [
        [o[0], o[1], h[3], h[0]],
        [o[0], h[0], h[1], o[3]],
        [o[3], h[1], h[2], o[2]],
        [o[1], o[2], h[2], h[3]],
    ];
    let triangles = quads
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect();
    (outline, hole, triangles)
}

/// Three runs off the axis and the hole's four, the run on the axis kept in
/// the count by the ones after it, and the two ends: ten numbers, the wall
/// between the hole and the outline counted however thin.
#[test]
fn a_wall_a_hair_thin_keeps_its_two_ends() {
    for hair in [1e-8, 2e-7, 3e-7] {
        let (outline, hole, triangles) = a_wall_a_hair_thin(hair);
        let holes = [hole];
        let profile = filled(&outline, &holes, &triangles);
        for angle in [FRAC_PI_2, -FRAC_PI_2, TAU - 2e-3] {
            assert_eq!(
                named(&profile, angle),
                10,
                "a wall {hair} thin turned {angle} rad",
            );
        }
    }
}

/// A piece of the drawing whose corners stand in a line along the axis
/// sweeps no end: the ends a partial turn names are kept by a piece that
/// has an area, and by nothing else.
#[test]
fn a_piece_in_a_line_is_no_end() {
    let outline = rectangle(DVec2::ZERO, DVec2::new(5.0, 2.0));
    let in_a_line = [[DVec2::ZERO, DVec2::new(0.0, 1.0), DVec2::new(0.0, 2.0)]];
    let filled_too: Vec<[DVec2; 3]> = fan(&outline).into_iter().chain(in_a_line).collect();
    for angle in [FRAC_PI_2, -FRAC_PI_2] {
        assert_eq!(
            named(&filled(&outline, &[], &in_a_line), angle),
            3,
            "turned {angle} rad, the three runs off the axis and no end",
        );
        assert_eq!(
            named(&filled(&outline, &[], &filled_too), angle),
            named(&filled(&outline, &[], &fan(&outline)), angle),
            "turned {angle} rad, a piece in a line beside the fan",
        );
        assert_eq!(named(&filled(&outline, &[], &fan(&outline)), angle), 6);
    }
}

/// A turn within a thousandth of a radian of a whole one is whole: its four
/// runs, and no end. A turn two thousandths short has its two ends.
#[test]
fn a_turn_a_hair_short_of_whole_closes_on_itself() {
    let outline = rectangle(DVec2::new(3.0, 0.0), DVec2::new(5.0, 2.0));
    let triangles = fan(&outline);
    let profile = filled(&outline, &[], &triangles);
    for angle in [TAU - 8e-4, 8e-4 - TAU, TAU + 8e-4] {
        let turn = Turn::of(V, angle, 0.0, &profile);
        assert_eq!(
            numbers_turned_whole(&profile, FLAT, &turn),
            Some(4),
            "turned {angle} rad"
        );
        assert_eq!(named(&profile, angle), 4, "turned {angle} rad");
    }
    for angle in [TAU - 2e-3, 2e-3 - TAU] {
        let turn = Turn::of(V, angle, 0.0, &profile);
        assert_eq!(
            numbers_turned_whole(&profile, FLAT, &turn),
            None,
            "turned {angle} rad, a partial turn"
        );
        assert_eq!(named(&profile, angle), 6, "turned {angle} rad");
    }
}

/// A turn shorter than the shortest names nothing, whichever way it goes,
/// and the shortest names its four runs and its two ends; so does any turn
/// about an axis with a direction, and none about one without.
#[test]
fn a_turn_shorter_than_the_shortest_names_no_number_and_the_shortest_names_them_all() {
    let outline = rectangle(DVec2::new(3.0, 0.0), DVec2::new(5.0, 2.0));
    let triangles = fan(&outline);
    let profile = filled(&outline, &[], &triangles);
    for angle in [SHORTEST / 2.0, -SHORTEST / 2.0, 0.0] {
        assert_eq!(named(&profile, angle), 0, "turned {angle} rad");
    }
    for angle in [SHORTEST, -SHORTEST, FRAC_PI_2] {
        assert_eq!(named(&profile, angle), 6, "turned {angle} rad");
    }
    let pointless = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::ZERO,
    };
    assert_eq!(
        numbers_turned(
            &profile,
            FLAT,
            &Turn::of(pointless, FRAC_PI_2, 0.0, &profile)
        ),
        0,
    );
}

/// The same profile turned about an axis standing 4 to the left of the
/// origin, 7 to 9 from it: the numbers do not depend on where the axis
/// stands, read from the axis rather than from the origin.
#[test]
fn a_turn_about_an_axis_beside_the_origin_names_what_one_through_it_names() {
    let outline = rectangle(DVec2::new(3.0, 0.0), DVec2::new(5.0, 2.0));
    let triangles = fan(&outline);
    let profile = filled(&outline, &[], &triangles);
    let beside = Axis {
        origin: DVec2::new(-4.0, 0.0),
        direction: DVec2::Y,
    };
    let turned = |angle: f64| Turn::of(beside, angle, 0.0, &profile);
    assert_eq!(numbers_turned(&profile, FLAT, &turned(FRAC_PI_2)), 6);
    assert_eq!(numbers_turned_whole(&profile, FLAT, &turned(TAU)), Some(4));
}

/// A profile across its axis past the band names nothing, nor one thinner
/// than the thinnest; one a hair across it, within the band or as far as
/// the band reaches, or as thin as the thinnest, names its runs and its two
/// ends. Turned whole, a profile is read as drawn, its points within the
/// band left where they stand: one whose first corner stands as far across
/// as the band reaches, a thousandth of 4, still lies on its side and names
/// its four runs.
#[test]
fn a_profile_across_its_axis_or_thinner_than_the_thinnest_names_no_number() {
    for (low, high, numbers) in [
        (DVec2::new(-0.5, 0.0), DVec2::new(5.0, 2.0), 0),
        (DVec2::new(-1.0, 0.0), DVec2::new(1.0, 2.0), 0),
        (DVec2::ZERO, DVec2::new(THINNEST / 2.0, 2.0), 0),
        (DVec2::new(-1e-3, 0.0), DVec2::new(5.0, 2.0), 6),
        (DVec2::new(-4.0 * ON_THE_AXIS, 0.0), DVec2::new(4.0, 2.0), 6),
        (DVec2::ZERO, DVec2::new(THINNEST, 2.0), 6),
    ] {
        let outline = rectangle(low, high);
        let triangles = fan(&outline);
        assert_eq!(
            named(&filled(&outline, &[], &triangles), FRAC_PI_2),
            numbers,
            "from {low} to {high}",
        );
    }
    let as_far_as_the_band = rectangle(DVec2::new(-4.0 * ON_THE_AXIS, 0.0), DVec2::new(4.0, 2.0));
    let triangles = fan(&as_far_as_the_band);
    let profile = filled(&as_far_as_the_band, &[], &triangles);
    assert_eq!(
        numbers_turned_whole(&profile, FLAT, &Turn::of(V, TAU, 0.0, &profile)),
        Some(4),
    );
}
