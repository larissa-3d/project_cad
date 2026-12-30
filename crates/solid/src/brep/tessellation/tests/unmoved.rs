//! A body without a free form is drawn as it was before there was one: the
//! same triangles, in the same order, on the same places.
//!
//! Closes #1432 — what it must not break only; its criteria are answered in
//! `free_form.rs` beside this file and in `brep/ray/tests/free_form.rs`.
//! - No body without a free form is drawn otherwise, not by a bit —
//!   `a_flat_body_is_drawn_to_the_same_bits`; where a drawing takes sines,
//!   which two machines may round apart, its triangles are told alike to a
//!   billionth — `every_kind_of_round_is_drawn_by_the_triangles_it_was`

use glam::{DVec2, DVec3};

use super::fixtures::{block_with_a_hole, stock_cut_at_a_slant};
use super::slanted::frustum_cut_at_a_slant;
use crate::brep::VIEWED;
use crate::brep::tessellation::Cut;
use crate::brep::topology::Body;
use crate::brep::turned::tests::round::{ball, ring, rounded_shaft, turned};
use crate::profile::{Contour, Frame, Run};

fn viewed(body: &Body) -> Cut {
    body.triangles_by_face(VIEWED * body.reach_of_its_own())
}

#[test]
fn a_flat_body_is_drawn_to_the_same_bits() {
    let outline = |corners: &[[f64; 2]]| Contour {
        corners: corners.iter().copied().map(DVec2::from).collect(),
        runs: vec![Run::Straight; corners.len()],
    };
    let around = [
        [-7.3, -5.1],
        [9.7, -4.9],
        [12.1, 3.3],
        [2.9, 8.7],
        [-6.1, 4.3],
    ];
    let hole = [[-1.0, -1.3], [2.1, -0.9], [0.4, 2.2]];
    let frame = Frame {
        origin: DVec3::new(1.7, -2.3, 0.9),
        u: DVec3::new(0.6, 0.0, 0.8),
        v: DVec3::Y,
    };
    let body = Body::raised(
        &outline(&around),
        &[outline(&hole)],
        frame,
        frame.u.cross(frame.v) * 6.7,
    )
    .expect("the post raises");
    let cut = viewed(&body);
    // FNV-1a over the corners' bits and the face of each triangle, in order.
    let told = (cut.triangles.iter().zip(&cut.faces)).fold(
        0xcbf2_9ce4_8422_2325u64,
        |told, (corners, face)| {
            let corners = corners.iter().flat_map(|corner| corner.to_array());
            (corners.map(f64::to_bits).chain([u64::from(face.0)])).fold(told, |told, word| {
                (told ^ word).wrapping_mul(0x0000_0100_0000_01b3)
            })
        },
    );
    assert_eq!((cut.triangles.len(), told), (32, 7_557_760_431_164_383_744));
}

/// A sum no triangle can leave, change places in or move in unseen.
fn weighed(cut: &Cut) -> f64 {
    let ways = [
        DVec3::new(1.0, 2.3, 5.1),
        DVec3::new(7.7, 3.2, 1.9),
        DVec3::new(2.9, 8.3, 4.7),
    ];
    (cut.triangles.iter().zip(&cut.faces).enumerate())
        .map(|(rank, (corners, face))| {
            let corners: f64 = corners.iter().zip(ways).map(|(at, way)| at.dot(way)).sum();
            (1.0 + rank as f64 / 64.0) * (100.0 + corners + f64::from(face.0))
        })
        .sum()
}

#[test]
fn every_kind_of_round_is_drawn_by_the_triangles_it_was() {
    let leaning = {
        let frame = Frame {
            origin: DVec3::new(1.0, 1.5, 2.0),
            u: DVec3::new(0.6, 0.0, 0.8),
            v: DVec3::Y,
        };
        let side = Contour::rectangle(DVec2::splat(-20.0), DVec2::splat(20.0));
        Body::raised(&side, &[], frame, frame.u.cross(frame.v) * 20.0).expect("a slab raises")
    };
    let bore = {
        let round = Contour {
            corners: vec![DVec2::new(6.7, 3.0)],
            runs: vec![Run::Round {
                center: DVec2::new(6.0, 3.0),
                turn: std::f64::consts::TAU,
            }],
        };
        let frame = Frame {
            origin: DVec3::NEG_Z * 10.0,
            u: DVec3::X,
            v: DVec3::Y,
        };
        Body::raised(&round, &[], frame, DVec3::Z * 20.0).expect("a bore raises")
    };
    let cut = |body: Body, tool: &Body| body.cut_by(tool).expect("it is cut");
    let bodies = [
        ("a bored block", block_with_a_hole()),
        ("a stock cut at a slant", stock_cut_at_a_slant(0.3)),
        ("a cone cut at a slant", frustum_cut_at_a_slant(0.3)),
        ("a shaft ending in a ball", turned(&rounded_shaft(), 360.0)),
        ("a ring", turned(&ring(), 360.0)),
        (
            "a ball cut at a slant",
            cut(turned(&ball(), 360.0), &leaning),
        ),
        (
            "a ring bored through its tube",
            cut(turned(&ring(), 360.0), &bore),
        ),
    ];
    let drawn = [
        (336, 347_749.595_372_441_9),
        (796, 886_617.858_607_580_1),
        (716, 1_354_613.788_093_315),
        (10_918, 260_589_057.487_159_07),
        (56_640, 3_336_446_410.058_279_5),
        (29_558, 742_045_124.991_762_6),
        (66_924, 4_773_378_170.526_972),
    ];
    for ((what, body), (count, sum)) in bodies.iter().zip(drawn) {
        let cut = viewed(body);
        assert!(cut.uncut.is_empty(), "{what}");
        let found = weighed(&cut);
        assert!(
            cut.triangles.len() == count && (found - sum).abs() <= 1e-9 * sum,
            "{what}: {} triangles weighing {found}, not {count} weighing {sum}",
            cut.triangles.len()
        );
    }
}
