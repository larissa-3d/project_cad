//! What brep/listed/off.rs is held to.
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is the slack a body asks for by itself, on a post cut flat along one side
//! whose top arc is tipped about its two corners: every corner stays where it
//! was, and the arc leaves the top by the most halfway round, a distance the
//! tip and the arc's height over its chord give.
//! - The slack covers an edge off its face between its corners, not at them
//!   alone, and nothing its curve does past them —
//!   `an_edge_bulging_off_its_face_asks_for_twice_its_bulge_and_a_hundredth_more`
//! - A file that opened before opens as the same body, laid at no slack where
//!   it lies within the tolerance of its reach; a body laid at a slack is held
//!   to twice what it is off by —
//!   `a_body_within_its_tolerance_asks_for_no_slack_and_one_laid_at_a_slack_leaves_twice_over`

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::*;
use crate::brep::curve::{Circle, Curve};
use crate::profile::{Contour, Frame, Run};

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

/// Where the top arc starts and ends, round from X.
const ARC: [f64; 2] = [PI * 2.0 / 9.0, PI * 7.0 / 9.0];

/// The post, its top arc `bulge` over the top halfway round.
fn tipped(bulge: f64) -> Listing {
    let outline = Contour {
        corners: ARC.map(|angle| DVec2::from_angle(angle) * RADIUS).to_vec(),
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: ARC[1] - ARC[0],
            },
            Run::Straight,
        ],
    };
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let mut listing = Body::raised(&outline, &[], ground, DVec3::Z * HEIGHT)
        .expect("the post raises")
        .listing();
    let chord = RADIUS * ARC[0].sin();
    let (sine, cosine) = (bulge / (RADIUS - chord)).asin().sin_cos();
    let top = (listing.edges.iter_mut())
        .find_map(|edge| match &mut edge.curve {
            Curve::Circle(circle) if circle.center.z == HEIGHT => Some(circle),
            _ => None,
        })
        .expect("the top has an arc");
    *top = Circle::about(
        DVec3::new(0.0, chord * (1.0 - cosine), HEIGHT - chord * sine),
        DVec3::new(0.0, -sine, cosine),
        RADIUS,
    );
    listing
}

fn wanted(bulge: f64, slack: f64) -> Option<f64> {
    Body::bare(&tipped(bulge))
        .charted()
        .laid(slack)
        .expect("the tipped post is laid")
        .slack_wanted()
}

fn assert_twice_and_a_hundredth(bulge: f64, wanted: Option<f64>) {
    let share = wanted.map(|wanted| wanted / bulge);
    assert!(
        share.is_some_and(|share| (share - 2.02).abs() < 1e-3),
        "an arc {bulge} off its face asks for {wanted:?}"
    );
}

#[test]
fn an_edge_bulging_off_its_face_asks_for_twice_its_bulge_and_a_hundredth_more() {
    assert_twice_and_a_hundredth(1e-6, wanted(1e-6, 0.0));
}

#[test]
fn a_body_within_its_tolerance_asks_for_no_slack_and_one_laid_at_a_slack_leaves_twice_over() {
    let eps = Scale::of(HEIGHT).eps();
    assert_eq!(wanted(0.7 * eps, 0.0), None);

    let slack = 1e-6;
    assert_eq!(wanted(0.4 * slack, slack), None);
    assert_twice_and_a_hundredth(0.7 * slack, wanted(0.7 * slack, slack));
}
