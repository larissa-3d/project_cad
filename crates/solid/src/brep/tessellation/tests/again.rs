//! A body cut wrong is cut again in other ways, finer, with its relays dropped
//! or with the places its edges touch at joined (#786, #866, #872), and what
//! decides whether the cut again is drawn, held on cuts built by hand from a
//! few boxes: a box is closed and clear of itself, a box with a triangle
//! missing is open, and two boxes laid across each other are closed and cross.
//! The rest are bodies the kernel builds: the stock and the block bored
//! through, whose first cut is right and kept; which have relays, one whose cap
//! no finer cut lays out either (#866); one two of whose edges pass a tolerance
//! or so apart, cut again with the two joined there (#872); and the edges of
//! those last two, drawn the way the cut kept was made.

use std::collections::HashSet;
use std::f64::consts::{FRAC_PI_4, TAU};

use glam::{DQuat, DVec2, DVec3};

use super::super::contact::relays;
use super::super::{AGAIN, Cut, Cutting, Relays, Touches, WEIGHED, closed};
use super::conics::{elliptic_shaft_bored_by_its_minor_radius_leaning, held};
use super::{DRAWN, fixtures};
use crate::brep::crossing::whole::first_crossing;
use crate::brep::surface::Surface;
use crate::brep::topology::{Body, FaceId};
use crate::profile::{Contour, Frame, Run};
use crate::soundness::tests::{cube, unit_cube};
use crate::turning::{Axis, Straight, Turn};

type Triangle = [DVec3; 3];

fn cut(triangles: Vec<Triangle>) -> Cut {
    Cut {
        faces: triangles.iter().map(|_| FaceId(0)).collect(),
        triangles,
        uncut: Vec::new(),
        capped: false,
        cutting: 1e-3.into(),
    }
}

fn clean() -> Cut {
    cut(unit_cube())
}

fn crossed() -> Vec<Triangle> {
    let mut triangles = unit_cube();
    triangles.extend(cube(DVec3::splat(0.5), DVec3::splat(1.5)));
    triangles
}

fn crossed_cut() -> Cut {
    cut(crossed())
}

#[test]
fn a_finer_cut_with_a_face_left_uncut_does_not_stand_in_for_the_first() {
    let finer = Cut {
        uncut: vec![FaceId(3)],
        ..clean()
    };
    assert!(!finer.stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_left_open_does_not_stand_in_for_the_first() {
    let mut triangles = unit_cube();
    triangles.pop();
    assert!(!cut(triangles).stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_whose_triangles_cross_does_not_stand_in_for_the_first() {
    assert!(!crossed_cut().stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_capped_where_the_first_was_not_does_not_stand_in_for_it() {
    let finer = Cut {
        capped: true,
        ..clean()
    };
    assert!(!finer.stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_capped_as_the_first_was_stands_in_for_it() {
    let finer = Cut {
        capped: true,
        ..clean()
    };
    let first = Cut {
        capped: true,
        ..crossed_cut()
    };
    assert!(finer.stands_in_for(&first));
}

#[test]
fn a_finer_cut_not_capped_stands_in_for_a_first_that_was() {
    let first = Cut {
        capped: true,
        ..crossed_cut()
    };
    assert!(clean().stands_in_for(&first));
}

#[test]
fn a_whole_closed_clear_cut_stands_in_for_the_first() {
    assert!(clean().stands_in_for(&crossed_cut()));
}

#[test]
fn a_cut_of_boxes_laid_across_each_other_is_closed_and_cross() {
    let triangles = crossed();
    assert!(closed(&triangles));
    assert!(first_crossing(&triangles).is_some());
}

#[test]
fn a_cut_with_every_face_cut_and_no_triangle_crossing_is_right() {
    assert!(clean().is_right());
}

#[test]
fn a_cut_with_a_face_left_uncut_is_not_right_though_its_triangles_stand_clear() {
    let uncut = Cut {
        uncut: vec![FaceId(3)],
        ..clean()
    };
    assert!(!uncut.is_right());
}

#[test]
fn a_cut_whose_triangles_cross_is_not_right() {
    assert!(!crossed_cut().is_right());
}

/// The boxes laid across each other, and as many triangles standing far
/// apart from them and from each other as it takes to reach `count`.
fn crossing_in(count: usize) -> Cut {
    let mut triangles = crossed();
    let strays = count - triangles.len();
    triangles.extend((0..strays).map(|at| {
        let corner = DVec3::new(3.0 * (at % 150) as f64, 10.0 + 3.0 * (at / 150) as f64, 0.0);
        [corner, corner + DVec3::X, corner + DVec3::Y]
    }));
    cut(triangles)
}

#[test]
fn a_cut_whose_triangles_cross_is_not_right_at_the_most_triangles_that_are_weighed() {
    let cut = crossing_in(WEIGHED);
    assert_eq!(cut.triangles.len(), WEIGHED);
    assert!(!cut.is_right());
}

#[test]
fn a_cut_whose_triangles_cross_is_taken_as_right_past_the_most_triangles_that_are_weighed() {
    let cut = crossing_in(WEIGHED + 1);
    assert_eq!(cut.triangles.len(), WEIGHED + 1);
    assert!(cut.is_right());
}

#[test]
fn a_cut_past_the_most_triangles_that_are_weighed_with_a_face_left_uncut_is_not_right() {
    let uncut = Cut {
        uncut: vec![FaceId(3)],
        ..crossing_in(WEIGHED + 1)
    };
    assert!(!uncut.is_right());
}

#[test]
fn a_curved_body_cut_right_the_first_time_is_drawn_as_that_cut_at_the_tolerance_asked() {
    for body in [fixtures::stock(), fixtures::block_with_a_hole()] {
        for tolerance in [DRAWN, 0.5] {
            let first = body.cut_at(tolerance);
            assert!(
                first.is_right(),
                "the first cut at {tolerance} is not right"
            );
            assert!(
                AGAIN
                    .into_iter()
                    .filter(|way| way.relays == Relays::Kept && way.touches == Touches::Apart)
                    .map(|way| Cutting {
                        tolerance: way.tolerance * tolerance,
                        ..way
                    })
                    .any(|way| body.cut_at(way).stands_in_for(&first)),
                "no finer cut stands in for the first at {tolerance}",
            );
            let drawn = body.triangles_by_face(tolerance);
            assert_eq!(drawn.cutting, Cutting::from(tolerance));
            assert!(
                drawn.triangles == first.triangles && drawn.faces == first.faces,
                "the triangles drawn at {tolerance} are not the first cut's",
            );
        }
    }
}

/// #858's elliptic shaft of height 5, its round hole leaning `lean` degrees off
/// it, and across both a bore of radius 1 at 45 degrees about X, whose axis
/// leaves the top cap at y 3: it runs clear of the foot, whose cap is the one
/// left uncut, a crescent on each side of the hole, when the hole leans a hair.
fn an_elliptic_shaft_a_hole_leaning_and_a_bore_across_them(lean: f64) -> Body {
    let turn = DQuat::from_rotation_x(FRAC_PI_4);
    let slanted = Frame {
        origin: DVec3::Z * 8.0 - turn * DVec3::Z * 20.0,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    };
    let round = Contour {
        corners: vec![DVec2::X],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let bore =
        Body::raised(&round, &[], slanted, slanted.normal() * 45.0).expect("the bore raises");
    elliptic_shaft_bored_by_its_minor_radius_leaning(lean)
        .cut_by(&bore)
        .expect("the bore is cut")
}

fn an_elliptic_shaft_a_hole_leaning_a_hair_and_a_bore_across_them() -> Body {
    an_elliptic_shaft_a_hole_leaning_and_a_bore_across_them(5e-2)
}

#[test]
fn a_bore_across_an_elliptic_shaft_and_a_hole_leaning_from_a_hair_to_a_degree_has_relays() {
    for lean in [5e-4, 5e-2, 1.0] {
        let body = an_elliptic_shaft_a_hole_leaning_and_a_bore_across_them(lean);
        assert!(
            !relays(&body).is_empty(),
            "a hole leaning {lean} degrees leaves the bore across it no relay",
        );
    }
}

#[test]
fn a_bore_across_an_elliptic_shaft_and_a_hole_leaning_nothing_or_five_degrees_has_no_relays() {
    for lean in [0.0, 5.0] {
        let body = an_elliptic_shaft_a_hole_leaning_and_a_bore_across_them(lean);
        let found = relays(&body);
        assert!(
            found.is_empty(),
            "a hole leaning {lean} degrees gives the bore across it relays: {found:?}",
        );
    }
}

#[test]
fn an_elliptic_shaft_and_a_hole_leaning_from_a_hair_to_a_degree_with_no_bore_across_has_no_relays()
{
    for lean in [5e-4, 5e-2, 1.0] {
        let body = elliptic_shaft_bored_by_its_minor_radius_leaning(lean);
        let found = relays(&body);
        assert!(
            found.is_empty(),
            "a hole leaning {lean} degrees with no bore across it has relays: {found:?}",
        );
    }
}

#[test]
fn a_shaft_whose_first_cut_leaves_a_cap_uncut_beside_a_third_wall_comes_out_whole_closed_and_uncrossed()
 {
    let body = an_elliptic_shaft_a_hole_leaning_a_hair_and_a_bore_across_them();
    for share in [1e-3, 2e-4] {
        let tolerance = share * body.scale().reach();
        let first = body.cut_at(tolerance);
        assert!(
            first
                .uncut
                .iter()
                .any(|&face| matches!(body.surface(body.face(face).surface), Surface::Plane(_))),
            "at {share} of the reach the first cut leaves no cap uncut, so nothing here is cut \
             again: {:?}",
            first.uncut,
        );
        held(&body, tolerance, body.volume());
    }
}

/// Every point the edges of `body` are drawn through, cut the way `cut` was, is
/// a corner of the triangles of `cut`, bit for bit.
fn edges_stand_on_the_corners_of(body: &Body, cut: &Cut, share: f64) {
    let bits = |point: DVec3| point.to_array().map(f64::to_bits);
    let corners: HashSet<[u64; 3]> = cut.triangles.iter().flatten().copied().map(bits).collect();
    let lines = body.edge_lines(cut.cutting);
    assert!(
        lines.iter().all(|line| line.len() >= 2),
        "at {share} of the reach an edge is drawn as no line",
    );
    let astray: Vec<DVec3> = lines
        .into_iter()
        .flatten()
        .filter(|&point| !corners.contains(&bits(point)))
        .collect();
    assert!(
        astray.is_empty(),
        "at {share} of the reach {} points of the edges stand on no corner of the triangles: \
         {astray:?}",
        astray.len(),
    );
}

#[test]
fn every_edge_of_a_shaft_cut_again_without_its_relays_is_drawn_on_the_corners_of_its_triangles_bit_for_bit()
 {
    let body = an_elliptic_shaft_a_hole_leaning_a_hair_and_a_bore_across_them();
    for share in [1e-3, 2e-4] {
        let cut = body.triangles_by_face(share * body.scale().reach());
        assert_eq!(
            cut.cutting.relays,
            Relays::Dropped,
            "at {share} of the reach the cut kept is not the one with its relays dropped, so \
             its edges say nothing of it",
        );
        edges_stand_on_the_corners_of(&body, &cut, share);
    }
}

/// A box from x -4 to 0, y -2 to 2 and z -1 to 5, a cone joined through it
/// whose axis, in the plane x -2, leans 35 degrees off Z towards Y, and a
/// round post of radius 1.5 along Z beside it, whose wall runs 1e-8 inside
/// the box's side at y -2 (354000000013724, shrunk): on the cone, the conic
/// that side cuts and the post's meet pass 1.17 tolerances apart, with no
/// vertex between them.
fn a_box_a_leaning_cone_and_a_post_a_hair_inside_its_side() -> Body {
    let upright = |z: f64| Frame {
        origin: DVec3::Z * z,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let stock = Contour::rectangle(DVec2::new(-4.0, -2.0), DVec2::new(0.0, 2.0));
    let stock = Body::raised(&stock, &[], upright(-1.0), DVec3::Z * 6.0).expect("the box raises");
    let along = DVec2::from_angle((-35f64).to_radians()).rotate(DVec2::Y);
    let section = Contour::straight(
        [[-6.0, 0.0], [16.0, 0.0], [16.0, 1.0], [-6.0, 2.0]]
            .map(|[a, s]: [f64; 2]| along * a + along.perp() * s)
            .to_vec(),
    );
    let side = Frame {
        origin: DVec3::X * -2.0,
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let turn = Turn {
        axis: Axis {
            origin: DVec2::ZERO,
            direction: along,
        },
        angle: TAU,
        resolution: 0.0,
        on_the_axis: 1e-9,
    };
    let section = Straight::of(&section, &[], side, &turn, 0.0).expect("the section is straight");
    let cone = Body::turned(&section, side, &turn).expect("the cone turns");
    let post = Contour {
        corners: vec![DVec2::new(-0.5, -3.49999999)],
        runs: vec![Run::Round {
            center: DVec2::new(-2.0, -3.49999999),
            turn: TAU,
        }],
    };
    let post = Body::raised(&post, &[], upright(-8.0), DVec3::Z * 22.0).expect("the post raises");
    stock
        .joined(&cone)
        .expect("the cone is joined")
        .joined(&post)
        .expect("the post is joined")
}

#[test]
fn every_edge_of_a_body_cut_again_with_its_touches_joined_is_drawn_on_the_corners_of_its_triangles_bit_for_bit()
 {
    let body = a_box_a_leaning_cone_and_a_post_a_hair_inside_its_side();
    for share in [1e-3, 2e-4] {
        let cut = body.triangles_by_face(share * body.scale().reach());
        assert_eq!(
            cut.cutting.touches,
            Touches::Joined,
            "at {share} of the reach the cut kept is not one with its touches joined, so its \
             edges say nothing of it",
        );
        edges_stand_on_the_corners_of(&body, &cut, share);
    }
}
