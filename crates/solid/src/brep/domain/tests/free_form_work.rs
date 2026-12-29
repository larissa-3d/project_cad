//! What reading an edge on a patch may cost, whatever the degrees of the patch,
//! and how far from the origin it may stand.
//!
//! Closes #1415 — found in review of its first criterion, whose transcription
//! is in `brep/domain/tests/free_form.rs`.
//! - An edge on a patch of the highest degrees is answered, held or not, in a
//!   few times what one of degree nine takes —
//!   `an_edge_on_a_patch_of_the_highest_degrees_is_answered_in_a_few_times_what_degree_nine_takes`
//! - an edge that jumps from one sheet of a patch to another, which no search
//!   settles, is declined in the time of a few long ones —
//!   `an_edge_from_one_sheet_of_a_hairpin_to_the_other_is_declined_as_soon_as_a_long_one_is_read`
//! - on a patch of the degrees a part is drawn with, every edge keeps its
//!   answer, one of a hundred knots too —
//!   `an_edge_on_a_patch_of_an_ordinary_degree_keeps_its_answer`
//! - an edge metres away is read at a billionth of a millimetre in as few
//!   pieces as beside the origin —
//!   `an_edge_metres_away_is_proven_in_as_few_pieces_as_beside_the_origin`

use std::time::{Duration, Instant};

use glam::{DVec2, DVec3};

use super::super::*;
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, Part, Weighted, covering, slab,
};

/// The tolerance of a body the size of the slab.
const EPS: f64 = 3e-8;

/// How much longer a patch of the highest degrees may take than one of degree
/// nine: it has seven times the poles and takes nine times as long, and took
/// forty. Halfway between the two, a busy machine having to double one time
/// and not the other to be taken for the fault.
const TIMES: u32 = 20;

/// Far more knots than the work of one trace goes round on a patch of the
/// highest degrees, and few enough for a trace nothing stops to end in seconds.
const ENDLESS: usize = 3000;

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

fn evenly(knots: usize) -> Vec<(f64, usize)> {
    (1..=knots)
        .map(|rank| (rank as f64 / (knots + 1) as f64, 1))
        .collect()
}

/// The cut across that cover, with so many knots along it.
fn cut(knots: usize) -> Curve {
    let along = [vec![(6.0, 0), (10.0, 1)], vec![(20.0, 1)], vec![(10.0, 0)]];
    Weighted::along(1, along, &evenly(knots)).curve(DVec3::ZERO)
}

fn answered(curve: &Curve, patch: &Surface) -> Result<Trace, Declined> {
    traced(curve, patch, 0.0, 1.0, EPS)
}

/// The quickest of three: a machine doing something else as well may hold one
/// of them up.
fn timed(curve: &Curve, patch: &Surface) -> Duration {
    let once = |_| {
        let start = Instant::now();
        let _ = answered(curve, patch);
        start.elapsed()
    };
    (0..3).map(once).min().expect("it is timed")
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
            let took = timed(&curve, &patch);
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
    // Last, for a trace as slow as it was to be told above and not waited for.
    let answer = answered(&cut(ENDLESS), &swollen([25, 25], 0.0));
    assert_eq!(answer.err(), Some(Declined::Unproven), "{ENDLESS} knots");
}

/// A sheet 20 wide that runs out by `long` and back, a cubic along its first
/// parameter and straight along its second, its two ends `apart`.
fn hairpin(long: f64, apart: f64) -> Surface {
    let terms = [
        vec![(4.0 * long, 1, 0), (-4.0 * long, 2, 0)],
        vec![(20.0, 0, 1)],
        vec![(3.0 * apart, 2, 0), (-2.0 * apart, 3, 0)],
        vec![(1.0, 0, 0)],
    ];
    Chart::plain().polynomial([3, 1], &terms, DVec3::ZERO)
}

/// The straight edge between two places of a patch, with so many knots.
fn between(patch: &Surface, ends: [[f64; 2]; 2], knots: usize) -> Curve {
    let [start, end] = ends.map(|at| patch.point(DVec2::from(at)));
    let along = [0, 1, 2].map(|axis| vec![(start[axis], 0), (end[axis] - start[axis], 1)]);
    Weighted::along(1, along, &evenly(knots)).curve(DVec3::ZERO)
}

/// Every place of the edge stands within the tolerance of one sheet or of the
/// other, and somewhere its foot jumps between them: halved for ever there, each
/// piece searches the whole patch again. The bound is taken against an edge of
/// thousands of pieces on a patch of the same degrees, none of which is
/// searched for: the hairpins took over forty times as long. With the boxes searched
/// counted as work they take twice as long, and with the searches capped a
/// quarter as long.
#[test]
fn an_edge_from_one_sheet_of_a_hairpin_to_the_other_is_declined_as_soon_as_a_long_one_is_read() {
    const LONGER: u32 = 10;
    let open = hairpin(10.0, 10.0);
    let ruling = between(&open, [[0.3, 0.0], [0.3, 1.0]], ENDLESS);
    assert!(answered(&ruling, &open).is_ok(), "the ruling is held");
    let long = timed(&ruling, &open);
    for (out, apart, ends) in [
        (10.0, 1.5e-7, [[0.1, 0.1], [0.9, 0.9]]),
        (0.1, 2e-7, [[0.1, 0.1], [0.7, 0.9]]),
    ] {
        let patch = hairpin(out, apart);
        let edge = between(&patch, ends, 0);
        let what = format!("{out} out and back, {apart} apart");
        // Once: three times what it took would be waited for.
        let start = Instant::now();
        let answer = traced(&edge, &patch, 0.0, 1.0, 1e-7);
        let took = start.elapsed();
        assert_eq!(answer.err(), Some(Declined::Unproven), "{what}");
        assert!(
            took <= long * LONGER,
            "{what}: {took:?}, against {long:?} for {ENDLESS} pieces"
        );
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
