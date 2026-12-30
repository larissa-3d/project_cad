//! What a line met with a free form may cost, counted in the pieces of the
//! patch looked at and never in seconds: a line lying in one, or touching it,
//! leaves pieces nothing settles however small they are cut.
//!
//! `on_spline(patch, origin, direction, eps, &mut left)` looks at no more
//! pieces than `left`, which it counts down. Where they run out the line is
//! doubtful, as where it runs along the patch, and never a line that misses.
//! The criteria of #1432 are transcribed in `free_form.rs`.

use glam::DVec3;

use super::super::hits::{Hits, on_spline};
use crate::brep::surface::{SplineSurface, Surface};
use crate::brep::topology::tests::free_form::bodies::Chart;
use crate::brep::topology::tests::free_form::bodies::comb::{MIDDLE, parabolas};

const EPS: f64 = 4e-8;

/// The wall of a post of parabolas, 10 high, its pieces those of the wave.
fn wall(pieces: usize) -> SplineSurface {
    let wall = Chart::plain().swept(&parabolas(pieces), DVec3::Z * 10.0, DVec3::ZERO);
    match wall {
        Surface::Spline(patch) => patch,
        other => panic!("a wave sweeps a patch, not {other:?}"),
    }
}

/// How many times a line meets the patch, none where that is doubtful, and how
/// many pieces were looked at of the `most` that may be.
fn met(patch: &SplineSurface, [from, along]: [DVec3; 2], most: usize) -> (Option<usize>, usize) {
    let mut left = most;
    let count = match on_spline(patch, from, along.normalize(), EPS, &mut left) {
        Hits::Along => None,
        Hits::At(found) => Some(found.into_iter().flatten().count()),
        Hits::Many(found) => Some(found.len()),
    };
    assert!(left <= most, "{left} pieces left of {most}");
    (count, most - left)
}

fn along_the_wave(off: f64) -> [DVec3; 2] {
    [
        DVec3::new(MIDDLE + off, -5.0, 3.0),
        DVec3::new(0.0, 1.0, 0.1),
    ]
}

#[test]
fn a_line_whose_pieces_run_out_is_doubtful_and_never_told_short_of_a_crossing() {
    let wall = wall(10);
    // Four crests are past the second line, each crossed twice, and the start
    // of the wall is, crossed once.
    for (off, count) in [(0.0, 9), (0.5, 9)] {
        let line = along_the_wave(off);
        let (every, looked) = met(&wall, line, 100_000);
        assert_eq!(every, Some(count), "{off} beside the middle");
        assert!(looked > 0, "no piece was counted");
        for most in 0..=looked {
            let (found, _) = met(&wall, line, most);
            assert!(
                found.is_none_or(|found| found == count),
                "{found:?} of {count} crossings told from {most} pieces"
            );
        }
    }
}

#[test]
fn a_line_crossing_a_free_form_many_times_looks_at_a_few_pieces_a_crossing() {
    for (pieces, count) in [(10, 9), (25, 24), (200, 199)] {
        let (found, looked) = met(&wall(pieces), along_the_wave(0.0), 1_000_000);
        assert_eq!(found, Some(count), "of {pieces} pieces");
        assert!(
            looked <= 100 * pieces,
            "{looked} pieces looked at for {count} crossings"
        );
    }
}

#[test]
fn a_line_no_piece_settles_is_given_up_once_its_pieces_run_out() {
    let most = 20_000;
    for pieces in [10, 3000] {
        let wall = wall(pieces);
        let width = 20.0 / pieces as f64;
        let level = |z: f64| DVec3::new(MIDDLE, 4.0, z);
        // Up it at a knot, up it at a crest, and touching each crest of a side.
        let lines = [
            [level(-4.0), DVec3::Z],
            [DVec3::new(MIDDLE + 1.0, 2.5 * width, -4.0), DVec3::Z],
            along_the_wave(1.0),
        ];
        for line in lines {
            let (found, looked) = met(&wall, line, most);
            assert_eq!(found, None, "{line:?} on {pieces} pieces");
            assert!(looked <= most);
        }
    }
}
