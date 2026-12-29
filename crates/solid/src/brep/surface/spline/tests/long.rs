//! What it costs to hold a free form: no more for a pole among many than for
//! one among few, whichever way they run, and no degree too high to be cut is
//! tried.
//!
//! Closes #1406 — found in review of its first criterion only: what a file
//! writes is held, or refused by name, without keeping its reader waiting.
//! - a curve or a ribbon of thousands of poles costs as much a pole as a short
//!   one, both ways across —
//!   `a_pole_of_a_long_curve_or_ribbon_costs_what_one_of_a_short_one_does`
//! - a degree past 25 is refused as malformed at once, whatever the count of
//!   poles — `a_degree_past_25_is_malformed_at_once_however_many_the_poles`
//! - a degree up to 25 is held —
//!   `a_curve_or_a_patch_of_degree_25_is_held_and_is_itself`

use std::time::{Duration, Instant};

use glam::{DVec2, DVec3};

use super::refused::grid;
use super::{crossed, held};
use crate::brep::curve::{SplineCurve, WrittenCurve};
use crate::brep::knots::Broken;
use crate::brep::knots::tests::{blossom, clamped, windows};
use crate::brep::surface::spline::{SplineSurface, WrittenSurface};

const HIGHEST: usize = 25;

/// Knots a unit apart that answer for `count` poles.
fn evenly(degree: usize, count: usize) -> Vec<(f64, usize)> {
    let last = count - degree;
    (0..=last)
        .map(|rank| {
            let times = if rank == 0 || rank == last {
                degree + 1
            } else {
                1
            };
            (rank as f64, times)
        })
        .collect()
}

fn wave(rank: usize) -> DVec3 {
    let x = rank as f64;
    DVec3::new(x, 0.0, (0.1 * x).sin())
}

fn long_curve(degree: usize, count: usize) -> WrittenCurve {
    WrittenCurve {
        degree,
        poles: (0..count).map(wave).collect(),
        weights: None,
        knots: evenly(degree, count),
    }
}

/// `count` rows of two poles.
fn ribbon(degree: usize, count: usize) -> WrittenSurface {
    let rows: Vec<[DVec3; 2]> = (0..count)
        .map(|rank| [0.0, 10.0].map(|y| wave(rank) + DVec3::Y * y))
        .collect();
    grid([degree, 1], &rows, [evenly(degree, count), clamped(1, &[])])
}

/// The least time `make` took of a few: what else the machine does only ever
/// adds to it.
fn quickest<T: Clone, R>(written: &T, make: impl Fn(T) -> R) -> Duration {
    (0..5)
        .map(|_| {
            let written = written.clone();
            let started = Instant::now();
            std::hint::black_box(make(written));
            started.elapsed()
        })
        .min()
        .expect("it was made a few times")
}

/// A time over another taken beside it, so that a slow machine or a debug
/// build weighs on both: ten times the poles take ten times as long where each
/// costs the same, and a hundred times where each costs them all; and a ribbon
/// takes as long either way across.
#[test]
fn a_pole_of_a_long_curve_or_ribbon_costs_what_one_of_a_short_one_does() {
    const SHORT: usize = 1_000;
    const LONG: usize = 10_000;
    let curve = |count| {
        quickest(&long_curve(3, count), |written| {
            SplineCurve::try_from(written).expect("the curve is held")
        })
    };
    let along = |count| quickest(&ribbon(3, count), held);
    let across = |count| quickest(&crossed(&ribbon(3, count)), held);

    let mut wrong = Vec::new();
    let [ribbon, read_across] = [along(LONG), across(LONG)];
    for (what, short, long, most) in [
        ("a curve", curve(SHORT), curve(LONG), 30.0),
        ("a ribbon", along(SHORT), ribbon, 30.0),
        ("a ribbon read across", across(SHORT), read_across, 30.0),
        (
            "a ribbon beside itself read across",
            read_across,
            ribbon,
            6.0,
        ),
        (
            "a ribbon read across beside itself",
            ribbon,
            read_across,
            6.0,
        ),
    ] {
        let grown = long.as_secs_f64() / short.as_secs_f64();
        if grown > most {
            wrong.push(format!("{what}: {long:?} for {short:?}, {grown:.0} times"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_degree_past_25_is_malformed_at_once_however_many_the_poles() {
    // The higher ones would keep the test waiting for minutes if they were cut,
    // so the lowest is asked first.
    for (degree, count) in [
        (26, 27),
        (26, 400),
        (40, 41),
        (2_000, 2_001),
        (26, 100_000),
        (50_000, 100_000),
    ] {
        let what = format!("degree {degree}, {count} poles");
        let curve = long_curve(degree, count);
        let along = ribbon(degree, count);
        let across = crossed(&along);
        let started = Instant::now();
        assert_eq!(
            SplineCurve::try_from(curve).map(|_| ()),
            Err(Broken::Malformed),
            "a curve of {what}"
        );
        for (read, patch) in [("", along), (", read across", across)] {
            assert_eq!(
                SplineSurface::try_from(patch).map(|_| ()),
                Err(Broken::Malformed),
                "a ribbon of {what}{read}"
            );
        }
        let took = started.elapsed();
        assert!(took < Duration::from_secs(2), "{what}: refused in {took:?}");
    }
}

/// `x = 30t`, `z = 4t^25 + t^2`, over one span and over three.
#[test]
fn a_curve_or_a_patch_of_degree_25_is_held_and_is_itself() {
    let place = |t: f64| DVec3::new(30.0 * t, 0.0, 4.0 * t.powi(25) + t * t);
    for inner in [&[][..], &[(0.3, 1), (0.7, 2)]] {
        let knots = clamped(HIGHEST, inner);
        let poles: Vec<DVec3> = (windows(HIGHEST, &knots).iter())
            .map(|window| {
                let [first, second, last] = [1, 2, HIGHEST].map(|power| blossom(power, window));
                DVec3::new(30.0 * first, 0.0, 4.0 * last + second)
            })
            .collect();
        let rows: Vec<[DVec3; 2]> = (poles.iter())
            .map(|&pole| [0.0, 10.0].map(|y| pole + DVec3::Y * y))
            .collect();
        let ribbon = grid([HIGHEST, 1], &rows, [knots.clone(), clamped(1, &[])]);
        let across = held(crossed(&ribbon));
        let along = held(ribbon);
        let curve = SplineCurve::try_from(WrittenCurve {
            degree: HIGHEST,
            poles,
            weights: None,
            knots,
        })
        .expect("the curve is held");
        for t in [0.0, 0.1, 0.3, 0.55, 0.7, 0.98, 1.0] {
            let half = place(t) + DVec3::Y * 5.0;
            for (what, off) in [
                ("the curve", curve.point(t).distance(place(t))),
                ("the ribbon", along.point(DVec2::new(t, 0.5)).distance(half)),
                (
                    "the ribbon read across",
                    across.point(DVec2::new(0.5, t)).distance(half),
                ),
            ] {
                assert!(off < 1e-11, "{what}, at {t}, {inner:?} within: {off} off");
            }
        }
    }
}
