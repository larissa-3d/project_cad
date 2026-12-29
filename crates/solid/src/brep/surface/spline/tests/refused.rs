//! What a patch has to be for the rest to rest on it: each rule with a patch
//! just inside it, which is held, and one just outside, refused by its name.
//!
//! Closes #1406 — its third criterion's refusals only; a patch written to JSON
//! is answered in `larissa_part`'s `a_free_form_comes_back_from_json.rs`.
//! - Each broken invariant is refused by its name — counts, degrees, knots,
//!   numbers and weights `a_patch_whose_writing_does_not_hold_together_is_malformed`,
//!   no area `a_patch_with_no_area_is_empty_and_a_sliver_is_held`, a fold
//!   `a_patch_that_folds_over_is_refused_however_narrow_the_fold`, a closed side
//!   `a_patch_whose_opposite_sides_are_one_is_closed_and_one_open_by_a_micron_is_held`,
//!   a side gone to a point
//!   `a_patch_one_side_of_which_is_a_point_is_pointed_and_one_a_micron_long_is_held`
//! - a knot line turned by 1e-7 is held and one turned by 1e-5 refused —
//!   `a_knot_line_turned_by_less_than_a_millionth_is_held_and_by_more_is_creased`

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};

use super::{Arcs, UPRIGHT, crossed, cylinder, held, sphere, torus};
use crate::brep::knots::Broken;
use crate::brep::knots::tests::{blossom, clamped, windows};
use crate::brep::surface::spline::{SplineSurface, WrittenSurface};

/// What spoils a patch.
type Spoil = fn(&mut WrittenSurface);

const FAR: DVec3 = DVec3::new(3000.0, -3000.0, 3000.0);

/// Holds that the patch, and the patch read across, near the origin and 3 m
/// from it, is each time held, or refused as `expected`.
fn answers(what: &str, written: &WrittenSurface, expected: Result<(), Broken>) {
    for origin in [DVec3::ZERO, FAR] {
        let mut moved = written.clone();
        moved.poles.iter_mut().for_each(|pole| *pole += origin);
        for (read, patch) in [("", moved.clone()), (", read across", crossed(&moved))] {
            let answer = SplineSurface::try_from(patch).map(|_| ());
            assert_eq!(answer, expected, "{what}{read}, about {origin}");
        }
    }
}

/// A patch over a grid of poles, row by row, not rational.
pub(super) fn grid<const N: usize>(
    degrees: [usize; 2],
    rows: &[[DVec3; N]],
    knots: [Vec<(f64, usize)>; 2],
) -> WrittenSurface {
    WrittenSurface {
        degrees,
        counts: [rows.len(), N],
        poles: rows.concat(),
        weights: None,
        knots,
    }
}

/// The flat or bent patch through four corners.
fn corners(rows: [[DVec3; 2]; 2]) -> WrittenSurface {
    grid([1, 1], &rows, [clamped(1, &[]), clamped(1, &[])])
}

/// A rational patch over three knots each way, its middle raised.
pub(super) fn bulge() -> WrittenSurface {
    let rows: Vec<[DVec3; 4]> = (0..4)
        .map(|row| {
            [0, 1, 2, 3].map(|column| {
                let inner = (1..3).contains(&row) && (1..3).contains(&column);
                DVec3::new(
                    10.0 * f64::from(row),
                    7.0 * f64::from(column),
                    if inner { 3.0 } else { 0.0 },
                )
            })
        })
        .collect();
    let mut written = grid(
        [2, 2],
        &rows,
        [clamped(2, &[(0.5, 1)]), clamped(2, &[(0.5, 1)])],
    );
    written.weights = Some(vec![1.0; 16]);
    written
}

#[test]
fn a_patch_whose_writing_does_not_hold_together_is_malformed() {
    answers("the bulge", &bulge(), Ok(()));
    let mut lighter = bulge();
    lighter.weights = Some(vec![1e-6; 16]);
    answers("the bulge, every weight a millionth", &lighter, Ok(()));
    let mut uneven = bulge();
    uneven.weights.as_mut().expect("it is rational")[5] = 0.1;
    answers("the bulge, one weight a tenth", &uneven, Ok(()));

    let broken: [(&str, Spoil); 19] = [
        ("a pole missing", |written| {
            written.poles.pop();
        }),
        ("a pole too many", |written| written.poles.push(DVec3::ZERO)),
        ("a weight missing", |written| {
            written.weights.as_mut().expect("it is rational").pop();
        }),
        ("a row counted that is not there", |written| {
            written.counts = [5, 4]
        }),
        ("rows and columns counted past any count", |written| {
            written.counts = [usize::MAX, 4]
        }),
        ("nothing at all", |written| {
            written.counts = [0, 0];
            written.poles.clear();
            written.weights = None;
        }),
        ("no degree", |written| written.degrees[1] = 0),
        ("a degree the poles do not answer for", |written| {
            written.degrees[0] = 3
        }),
        ("a degree past any count", |written| {
            written.degrees[1] = usize::MAX
        }),
        ("a knot counted once too often", |written| {
            written.knots[0][1].1 = 2
        }),
        ("a knot counted past any count", |written| {
            written.knots[1][1].1 = usize::MAX
        }),
        ("a knot no larger than the one before", |written| {
            written.knots[1][1].0 = 0.0
        }),
        ("a knot smaller than the one before", |written| {
            written.knots[0][2].0 = 0.25
        }),
        ("a knot that is no number", |written| {
            written.knots[0][1].0 = f64::NAN
        }),
        ("a pole that is no number", |written| {
            written.poles[7].x = f64::NAN
        }),
        ("a pole without an end", |written| {
            written.poles[7].x = f64::INFINITY
        }),
        ("a weight of nought", |written| {
            written.weights.as_mut().expect("it is rational")[5] = 0.0
        }),
        ("a weight under nought", |written| {
            written.weights.as_mut().expect("it is rational")[5] = -0.1
        }),
        ("a weight that is no number", |written| {
            written.weights.as_mut().expect("it is rational")[5] = f64::NAN
        }),
    ];
    for (what, break_it) in broken {
        let mut written = bulge();
        break_it(&mut written);
        let answer = SplineSurface::try_from(written).map(|_| ());
        assert_eq!(answer, Err(Broken::Malformed), "{what}");
    }
}

/// A knot counted once more than the degree would let the patch jump there, and
/// a patch whose knots leave no range has no point at all.
#[test]
fn a_patch_broken_apart_at_a_knot_or_with_no_range_is_malformed() {
    let flat = |knots: Vec<(f64, usize)>, count: usize| {
        let rows: Vec<[DVec3; 2]> = (0..count)
            .map(|row| [0.0, 10.0].map(|y| DVec3::new(5.0 * row as f64, y, 0.0)))
            .collect();
        grid([2, 1], &rows, [knots, clamped(1, &[])])
    };
    for (what, written, expected) in [
        (
            "as often as the degree",
            flat(clamped(2, &[(0.5, 2)]), 5),
            Ok(()),
        ),
        (
            "once more than the degree",
            flat(clamped(2, &[(0.5, 3)]), 6),
            Err(Broken::Malformed),
        ),
        (
            "once more at the end",
            flat(vec![(0.0, 4), (1.0, 3)], 4),
            Err(Broken::Malformed),
        ),
        (
            "with no range",
            flat(vec![(0.0, 1), (1.0, 1), (2.0, 2), (3.0, 2)], 3),
            Err(Broken::Malformed),
        ),
    ] {
        answers(&format!("a knot {what}"), &written, expected);
    }
}

#[test]
fn a_patch_with_no_area_is_empty_and_a_sliver_is_held() {
    let at = |x: f64, y: f64| DVec3::new(x, y, 1.0);
    answers(
        "a sliver a micron wide",
        &corners([
            [at(0.0, 0.0), at(0.0, 1e-3)],
            [at(10.0, 0.0), at(10.0, 1e-3)],
        ]),
        Ok(()),
    );
    let point = at(3.0, 4.0);
    answers(
        "four poles at one point",
        &corners([[point; 2]; 2]),
        Err(Broken::Empty),
    );
    answers(
        "four poles along one line",
        &corners([[at(0.0, 0.0), at(3.0, 0.0)], [at(5.0, 0.0), at(9.0, 0.0)]]),
        Err(Broken::Empty),
    );
    answers(
        "a line written twice",
        &corners([[at(0.0, 0.0), at(10.0, 5.0)], [at(0.0, 0.0), at(10.0, 5.0)]]),
        Err(Broken::Empty),
    );
}

/// Two flat strips 10 long sharing the knot line across their middle, the
/// second turned up by `turn`, run through twenty times as fast.
pub(super) fn bent(turn: f64) -> WrittenSurface {
    let across = [0.0, 20.0];
    let end = DVec2::new(10.0 + 10.0 * turn.cos(), 10.0 * turn.sin());
    let rows = [DVec2::ZERO, DVec2::new(10.0, 0.0), end]
        .map(|place| across.map(|y| DVec3::new(place.x, y, place.y)));
    grid([1, 1], &rows, [clamped(1, &[(0.95, 1)]), clamped(1, &[])])
}

/// The two strips in one plane but for a rise of the far side's middle, which
/// turns the knot line by `turn` at most, halfway along it, and by nothing at
/// its two ends.
fn bent_in_its_middle(turn: f64) -> WrittenSurface {
    let rows = [0.0, 10.0, 20.0].map(|x| {
        let rise = if x > 15.0 { 20.0 * turn } else { 0.0 };
        [0.0, rise, 0.0].map({
            let mut y = -10.0;
            move |z| {
                y += 10.0;
                DVec3::new(x, y, z)
            }
        })
    });
    grid([1, 2], &rows, [clamped(1, &[(0.5, 1)]), clamped(2, &[])])
}

/// The two strips again, the far side rising along three hundredths of the
/// knot line alone, which it turns by `turn` at most.
fn bent_along_a_short_stretch(turn: f64) -> WrittenSurface {
    let knots = clamped(2, &[0.41, 0.42, 0.43, 0.44].map(|knot| (knot, 1)));
    let along: Vec<f64> = (windows(2, &knots).iter())
        .map(|window| 20.0 * blossom(1, window))
        .collect();
    let rows = [0.0, 10.0, 20.0].map(|x| {
        [0, 1, 2, 3, 4, 5, 6].map(|column| {
            let rise = if x > 15.0 && column == 3 {
                10.0 * turn / 0.75
            } else {
                0.0
            };
            DVec3::new(x, along[column], rise)
        })
    });
    grid([1, 2], &rows, [clamped(1, &[(0.5, 1)]), knots])
}

#[test]
fn a_knot_line_turned_by_less_than_a_millionth_is_held_and_by_more_is_creased() {
    for (what, bend) in [
        ("all along", bent as fn(f64) -> WrittenSurface),
        ("in its middle", bent_in_its_middle),
        ("along a short stretch", bent_along_a_short_stretch),
    ] {
        for turn in [0.0, 1e-7, 9e-7, -9e-7] {
            answers(&format!("turned by {turn} {what}"), &bend(turn), Ok(()));
        }
        for turn in [1.1e-6, -1.1e-6, 1e-5, 0.3] {
            answers(
                &format!("turned by {turn} {what}"),
                &bend(turn),
                Err(Broken::Creased),
            );
        }
    }
    for turn in [FRAC_PI_2, 3.0] {
        answers(
            &format!("turned by {turn} all along"),
            &bent(turn),
            Err(Broken::Creased),
        );
    }
    let mut back = bent(PI);
    back.poles[4] = DVec3::new(2.0, 0.0, 0.0);
    back.poles[5] = DVec3::new(2.0, 20.0, 0.0);
    answers("laid back flat on itself", &back, Err(Broken::Creased));
}

/// Three corners of a square 10 wide and a fourth at `(at, at)`: past the
/// middle of the square the two sides ending there cross over.
pub(super) fn dart(at: f64) -> WrittenSurface {
    corners([
        [DVec3::ZERO, DVec3::Y * 10.0],
        [DVec3::X * 10.0, DVec3::new(at, at, 0.0)],
    ])
}

/// A flat patch whose first parameter runs along X as the cubic of the poles
/// `0, by, 10 - by, 10` does from 0.07 on: it turns back halfway once `by` is
/// past 10, off the middle of what is left of it.
fn stretched(by: f64) -> WrittenSurface {
    let terms = [0.0, 3.0 * by, 30.0 - 9.0 * by, 6.0 * by - 20.0];
    let knots = vec![(0.07, 4), (1.0, 4)];
    let rows: Vec<[DVec3; 2]> = (windows(3, &knots).iter())
        .map(|window| {
            let x = (terms.iter().enumerate())
                .map(|(power, factor)| factor * blossom(power, window))
                .sum();
            [0.0, 10.0].map(|y| DVec3::new(x, y, 0.0))
        })
        .collect();
    grid([3, 1], &rows, [knots, clamped(1, &[])])
}

#[test]
fn a_patch_that_folds_over_is_refused_however_narrow_the_fold() {
    answers("a dart short of folding", &dart(5.01), Ok(()));
    answers("a dart folded", &dart(4.99), Err(Broken::Folded));
    answers("a dart folded right over", &dart(2.0), Err(Broken::Folded));
    answers("a stretch short of turning back", &stretched(9.99), Ok(()));
    answers(
        "a stretch turned back for a few hundredths",
        &stretched(10.01),
        Err(Broken::Folded),
    );
    answers(
        "a stretch turned back for a few thousandths",
        &stretched(10.000_1),
        Err(Broken::Folded),
    );
    answers(
        "a stretch turned back for most of it",
        &stretched(20.0),
        Err(Broken::Folded),
    );
}

/// A cylinder turned by all but `gap` of a turn's arc, or by all of it.
pub(super) fn nearly_round(gap: f64) -> WrittenSurface {
    let mut wall = cylinder();
    wall.round = Arcs {
        from: 0.3,
        step: (TAU - gap / 10.0) / 4.0,
        knots: vec![0.0, 1.0, 2.0, 3.0, 4.0],
    };
    wall.written(&UPRIGHT)
}

#[test]
fn a_patch_whose_opposite_sides_are_one_is_closed_and_one_open_by_a_micron_is_held() {
    answers("open by a hundredth", &nearly_round(1e-2), Ok(()));
    answers("open by a thousandth", &nearly_round(1e-3), Ok(()));
    answers("closed", &nearly_round(0.0), Err(Broken::Closed));
    answers(
        "closed to a hair",
        &nearly_round(1e-12),
        Err(Broken::Closed),
    );

    let mut tube = torus();
    tube.round = Arcs {
        from: 0.0,
        step: FRAC_PI_2,
        knots: vec![0.0, 1.0, 2.0, 3.0, 4.0],
    };
    answers(
        "a ring open along its tube",
        &tube.written(&UPRIGHT),
        Err(Broken::Closed),
    );
}

/// Four corners, two of them `wide` apart.
pub(super) fn narrowing(wide: f64) -> WrittenSurface {
    corners([
        [DVec3::ZERO, DVec3::Y * 10.0],
        [
            DVec3::new(10.0, 5.0 - wide / 2.0, 0.0),
            DVec3::new(10.0, 5.0 + wide / 2.0, 0.0),
        ],
    ])
}

#[test]
fn a_patch_one_side_of_which_is_a_point_is_pointed_and_one_a_micron_long_is_held() {
    let turned_round = |written: WrittenSurface| {
        let mut back = written;
        back.poles.rotate_left(2);
        back
    };
    for (what, wide, expected) in [
        ("a micron", 1e-3, Ok(())),
        ("nothing", 0.0, Err(Broken::Pointed)),
        ("less than a hair", 1e-12, Err(Broken::Pointed)),
    ] {
        let written = narrowing(wide);
        answers(&format!("its last side {what} long"), &written, expected);
        answers(
            &format!("its first side {what} long"),
            &turned_round(written),
            expected,
        );
    }

    let mut cap = sphere();
    if let super::Meridian::Round { arcs, .. } = &mut cap.meridian {
        *arcs = Arcs {
            from: 0.0,
            step: FRAC_PI_2,
            knots: vec![0.0, 1.0],
        };
    }
    answers(
        "a ball up to its pole",
        &cap.written(&UPRIGHT),
        Err(Broken::Pointed),
    );
    assert!(
        SplineSurface::try_from(sphere().written(&UPRIGHT)).is_ok(),
        "a ball short of its poles"
    );
    held(bulge());
}
