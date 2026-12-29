//! A patch whose normal is nought somewhere, by a hair that rounding gives
//! or takes: refused however it is turned and wherever it stands, and held as
//! soon as its normal is told from rounding.
//!
//! Closes #1406 — found in review of its third criterion's refusals only.
//! - a corner whose two sides are in line has no normal and is refused
//!   `Folded`, near the origin, 3 m and 500 m from it; one off line by more
//!   than rounding can turn it is held —
//!   `a_corner_whose_two_sides_are_in_line_is_folded_however_the_patch_is_turned`
//!   and `a_corner_whose_two_sides_are_barely_off_line_is_held`
//! - so is a patch that stands still along a whole line, and one that only
//!   slows down there is held —
//!   `a_patch_that_stands_still_along_a_line_is_folded_and_one_that_slows_down_is_held`

use glam::{DQuat, DVec3};

use super::crossed;
use super::refused::grid;
use crate::brep::knots::Broken;
use crate::brep::knots::tests::{blossom, clamped, windows};
use crate::brep::surface::spline::{SplineSurface, WrittenSurface};
use crate::soundness::Random;

/// How far from the origin a patch stands along each axis: beside it, 3 m and
/// 500 m.
const AWAY: [f64; 3] = [0.0, 3e3, 5e5];

fn anyhow_turned(random: &mut Random) -> DQuat {
    let mut part = || random.between(-1.0, 1.0);
    let way = glam::DVec4::new(part(), part(), part(), part());
    DQuat::from_vec4(way.normalize())
}

/// The patch turned, then stood `away` from the origin along each axis.
fn stood(mut written: WrittenSurface, turned: DQuat, away: f64) -> WrittenSurface {
    let origin = DVec3::new(away, -away, away);
    (written.poles.iter_mut()).for_each(|pole| *pole = turned * *pole + origin);
    written
}

/// The patch written from another of its corners on, or read across.
fn begun_elsewhere(mut written: WrittenSurface, which: usize) -> WrittenSurface {
    if which & 1 == 1 {
        written.poles.reverse();
    }
    if which & 2 == 2 {
        written = crossed(&written);
    }
    written
}

/// A patch leaving its first corner by two sides `one` and `other` long, `off`
/// radians short of being in line, the rest of it spread over what is on one
/// side of them and not quite flat.
fn cornered([one, other]: [f64; 2], off: f64, random: &mut Random) -> WrittenSurface {
    let mut about = |x: f64, y: f64| {
        DVec3::new(
            x + random.between(-1.0, 1.0),
            y + random.between(-1.0, 1.0),
            random.between(-1.0, 1.0),
        )
    };
    let rows = [
        [
            DVec3::ZERO,
            DVec3::new(-other * off.cos(), other * off.sin(), 0.0),
            about(-other - 8.0, 14.0),
        ],
        [
            DVec3::X * one,
            about((one - other) / 2.0, 20.0),
            about(-other / 2.0 - 4.0, 34.0),
        ],
        [
            about(one + 8.0, 14.0),
            about(one / 2.0 + 4.0, 34.0),
            about((one - other) / 2.0, 48.0),
        ],
    ];
    grid([2, 2], &rows, [clamped(2, &[]), clamped(2, &[])])
}

/// How many of 400 corners off line by `off` get another answer than
/// `expected`, `off` being told the distance from the origin and the shorter
/// side.
fn answered_otherwise(
    away: f64,
    off: impl Fn(f64) -> f64,
    expected: Result<(), Broken>,
) -> Vec<Result<(), Broken>> {
    let mut random = Random::seeded(1406);
    (0..400)
        .map(|which| {
            let sides = [random.between(5.0, 30.0), random.between(5.0, 30.0)];
            let patch = cornered(sides, off(sides[0].min(sides[1])), &mut random);
            let turned = anyhow_turned(&mut random);
            let written = begun_elsewhere(stood(patch, turned, away), which);
            SplineSurface::try_from(written).map(|_| ())
        })
        .filter(|answer| *answer != expected)
        .collect()
}

#[test]
fn a_corner_whose_two_sides_are_in_line_is_folded_however_the_patch_is_turned() {
    let held = AWAY.map(|away| answered_otherwise(away, |_| 0.0, Err(Broken::Folded)).len());
    assert_eq!(
        held, [0; 3],
        "of 400 corners with no normal, those not refused as folded, {AWAY:?} from the origin"
    );
}

/// A pole is written to one bit of its largest coordinate, which turns a side
/// by that much over its length: a corner a thousand times further off line
/// has a normal, whatever is lost on the way to it. Between the two, either
/// answer will do.
#[test]
fn a_corner_whose_two_sides_are_barely_off_line_is_held() {
    for away in AWAY {
        let bit = (away + 60.0) * f64::EPSILON;
        for (what, others) in [
            ("a millionth", answered_otherwise(away, |_| 1e-6, Ok(()))),
            (
                "a thousand bits",
                answered_otherwise(away, |side| 1e3 * bit / side, Ok(())),
            ),
        ] {
            assert!(
                others.is_empty(),
                "{} corners of 400, off line by {what}, {away} from the origin: {:?}",
                others.len(),
                others[0]
            );
        }
    }
}

/// A flat patch 10 wide whose first parameter `u` runs along
/// `100 ((u - still)^5 + least (u - still))`.
fn slowed(still: f64, least: f64) -> WrittenSurface {
    let knots = clamped(5, &[]);
    let rows: Vec<[DVec3; 2]> = (windows(5, &knots).iter())
        .map(|window| {
            let off: Vec<f64> = window.iter().map(|knot| knot - still).collect();
            let x = 100.0 * (blossom(5, &off) + least * blossom(1, &off));
            [0.0, 10.0].map(|y| DVec3::new(x, y, 0.0))
        })
        .collect();
    grid([5, 1], &rows, [knots, clamped(1, &[])])
}

#[test]
fn a_patch_that_stands_still_along_a_line_is_folded_and_one_that_slows_down_is_held() {
    let mut random = Random::seeded(1406);
    let mut held = [0; 2];
    for (rank, away) in [0.0, 3e3].into_iter().enumerate() {
        for which in 0..200 {
            let still = if which % 4 == 0 {
                f64::from(which / 4 + 1) / 64.0
            } else {
                random.between(0.05, 0.95)
            };
            let turned = anyhow_turned(&mut random);
            let answer = |least: f64| {
                let written = stood(slowed(still, least), turned, away);
                let written = begun_elsewhere(written, which as usize);
                SplineSurface::try_from(written).map(|_| ())
            };
            assert_eq!(answer(1e-6), Ok(()), "slowed at {still}, {away} away");
            held[rank] += usize::from(answer(0.0) != Err(Broken::Folded));
        }
    }
    assert_eq!(
        held, [0; 2],
        "of 200 patches standing still along a line, those not refused as folded, beside the \
         origin and 3 m from it"
    );
}
