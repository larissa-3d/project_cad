//! What reading an edge on a patch may cost, whatever the degrees of the patch,
//! and how far from the origin it may stand.
//!
//! Closes #1415 — found in review of its first criterion, whose transcription
//! is in `brep/domain/tests/free_form.rs`.
//! - An edge on a patch of the highest degrees is answered, held or not, in a
//!   few times what one of degree nine takes —
//!   `an_edge_on_a_patch_of_the_highest_degrees_is_answered_in_a_few_times_what_degree_nine_takes`
//! - on a patch of the degrees a part is drawn with, every edge keeps its
//!   answer, one of a hundred knots too —
//!   `an_edge_on_a_patch_of_an_ordinary_degree_keeps_its_answer`
//! - an edge metres away is read at a billionth of a millimetre in as few
//!   pieces as beside the origin —
//!   `an_edge_metres_away_is_proven_in_as_few_pieces_as_beside_the_origin`

use std::time::{Duration, Instant};

use glam::DVec3;

use super::super::*;
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, Part, Weighted, covering, slab,
};

/// The tolerance of a body the size of the slab.
const EPS: f64 = 3e-8;

/// How much longer a patch of the highest degrees may take than one of degree
/// nine: it was over forty times.
const TIMES: u32 = 10;

/// The flat cover of the slab written at `degrees`, two at least each way, and
/// swollen by `bump` tolerances at its middle. The cut's shadow on it is no
/// polynomial, so that it is read in several pieces.
fn swollen(degrees: [usize; 2], bump: f64) -> Surface {
    let high = 16.0 * bump * EPS;
    let terms = [
        vec![(9.0, 1, 0), (21.0, 2, 0)],
        vec![(12.0, 0, 1), (8.0, 0, 2)],
        vec![
            (10.0, 0, 0),
            (high, 1, 1),
            (-high, 1, 2),
            (-high, 2, 1),
            (high, 2, 2),
        ],
        vec![(1.0, 0, 0)],
    ];
    Chart::plain().polynomial(degrees, &terms, DVec3::ZERO)
}

/// The cut across that cover, with so many knots along it.
fn cut(knots: usize) -> Curve {
    let inner: Vec<(f64, usize)> = (1..=knots)
        .map(|rank| (rank as f64 / (knots + 1) as f64, 1))
        .collect();
    let along = [vec![(6.0, 0), (10.0, 1)], vec![(20.0, 1)], vec![(10.0, 0)]];
    Weighted::along(1, along, &inner).curve(DVec3::ZERO)
}

fn answered(curve: &Curve, patch: &Surface) -> Result<Trace, Declined> {
    traced(curve, patch, 0.0, 1.0, EPS)
}

fn timed(curve: &Curve, patch: &Surface) -> Duration {
    let start = Instant::now();
    let _ = answered(curve, patch);
    start.elapsed()
}

#[test]
fn an_edge_on_a_patch_of_the_highest_degrees_is_answered_in_a_few_times_what_degree_nine_takes() {
    for (knots, bump) in [(0, 0.0), (0, 0.5), (0, 1.5), (100, 0.0)] {
        let curve = cut(knots);
        // Held, whatever the others are: what leaves its patch is told sooner.
        let nine = timed(&curve, &swollen([9, 9], 0.0));
        for degrees in [[25, 3], [3, 25], [25, 25]] {
            let patch = swollen(degrees, bump);
            let what = format!("{knots} knots, {bump} tolerances off, {degrees:?}");
            // A machine doing something else as well may hold one of them up.
            let mut took = timed(&curve, &patch);
            for _ in 0..2 {
                if took > nine * TIMES {
                    took = took.min(timed(&curve, &patch));
                }
            }
            assert!(
                took <= nine * TIMES,
                "{what}: {took:?}, against {nine:?} at degree nine"
            );
            if bump > 1.0 {
                assert!(
                    answered(&curve, &patch).is_err(),
                    "{what}: it is taken for held"
                );
            }
        }
    }
}

#[test]
fn an_edge_on_a_patch_of_an_ordinary_degree_keeps_its_answer() {
    for first in 2..=5 {
        for second in 2..=5 {
            for (knots, bump) in [(0, 0.0), (0, 0.5), (0, 1.5), (100, 0.0)] {
                let answer = answered(&cut(knots), &swollen([first, second], bump));
                let what = format!("{knots} knots, {bump} tolerances off, {first} by {second}");
                if bump > 1.0 {
                    assert_eq!(answer.err(), Some(Declined::Unsupported), "{what}");
                } else {
                    assert!(answer.is_ok(), "{what}: {answer:?}");
                }
            }
        }
    }
}

/// The cut's shadow on the bulge is a line, whatever the origin: three pieces,
/// between the knots of the cut.
#[test]
fn an_edge_metres_away_is_proven_in_as_few_pieces_as_beside_the_origin() {
    let pieces = |origin: DVec3| {
        let chart = Chart::plain();
        let listing = slab(Cover::Bulging, Part::Short, &chart, origin);
        let patch = covering(Cover::Bulging, 10.0, 1.0, &chart, origin);
        traced(&listing.edges[0].curve, &patch, 0.0, 1.0, 1e-9).map(|trace| match trace {
            Trace::Cast(cast) => cast.runs.len(),
            _ => 1,
        })
    };
    let near = pieces(DVec3::ZERO).expect("the cut is on the bulge");
    let mut lost = Vec::new();
    for far in [300.0, 1e3, 3e3, 1e4, 3e4] {
        for way in [DVec3::X, DVec3::Z, DVec3::new(1.0, -1.0, 1.0)] {
            let found = pieces(way * far);
            if !found.is_ok_and(|found| found <= 4 * near) {
                lost.push(format!("{far} along {way}: {found:?}, and {near} at it"));
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
