//! What a B-spline is worth at a parameter, read off curves whose every point
//! is known without one: a circle written as a rational curve, and a
//! polynomial, whose poles over any knots are its blossoms. The poles made here
//! are what the tests of the free-form surface are written with too.
//!
//! Closes #1406 — its first criterion only. The surface's are answered in
//! `brep/surface/spline/tests.rs` and the files under it, what a body holding
//! one declines in `body/exact/tests/free_form.rs` and
//! `brep/relation/tests/free_form.rs`, and what is written to JSON in
//! `larissa_part`'s `a_free_form_comes_back_from_json.rs`, each file with its own
//! criteria.
//! - A quarter circle written as a rational curve is one to 1e-14 —
//!   `a_quarter_circle_written_as_a_rational_curve_is_one`
//! - inserting a knot changes no point —
//!   `inserting_a_knot_changes_no_point_of_a_curve`
//! - and the derivative of a piece 1e-8 wide is right —
//!   `the_derivative_of_a_piece_a_hundred_millionth_wide_is_as_right_as_beside_it`

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, FRAC_PI_8};

use glam::{DVec3, DVec4};

use crate::brep::curve::{Curve, SplineCurve, WrittenCurve};

/// Each knot as many times as it counts.
pub(crate) fn laid_out(knots: &[(f64, usize)]) -> Vec<f64> {
    (knots.iter())
        .flat_map(|&(value, times)| std::iter::repeat_n(value, times))
        .collect()
}

/// What the monomial `t^power`, taken as one of `degree`, has for its pole over
/// the knots of `window`, as many as the degree: their elementary symmetric
/// function of that power, over how many products it sums.
pub(crate) fn blossom(power: usize, window: &[f64]) -> f64 {
    let mut sums = vec![0.0; window.len() + 1];
    sums[0] = 1.0;
    for &knot in window {
        for at in (1..sums.len()).rev() {
            sums[at] += knot * sums[at - 1];
        }
    }
    let products = (0..power).fold(1.0, |held, at| {
        held * (window.len() - at) as f64 / (at + 1) as f64
    });
    sums[power] / products
}

/// The knots each pole of a spline of `degree` answers for.
pub(crate) fn windows(degree: usize, knots: &[(f64, usize)]) -> Vec<Vec<f64>> {
    let laid = laid_out(knots);
    (1..laid.len() - degree)
        .map(|first| laid[first..first + degree].to_vec())
        .collect()
}

/// Knots over `[0, 1]`, held at both ends, with `inner` between them.
pub(crate) fn clamped(degree: usize, inner: &[(f64, usize)]) -> Vec<(f64, usize)> {
    [&[(0.0, degree + 1)], inner, &[(1.0, degree + 1)]].concat()
}

/// Knots over `[0, 1]` that run on past both ends, each once, unevenly.
pub(crate) fn running_on(degree: usize) -> Vec<(f64, usize)> {
    let before = (1..=degree).rev().map(|at| -0.13 * at as f64);
    let after = (1..=degree).map(|at| 1.0 + 0.21 * at as f64);
    before
        .chain([0.0, 0.37, 0.6, 1.0])
        .chain(after)
        .map(|value| (value, 1))
        .collect()
}

/// The poles, weighted, and the knots once `at` is written once more among
/// them, by Boehm's rule: the same curve, one pole longer.
pub(crate) fn inserted(
    poles: &[DVec4],
    degree: usize,
    knots: &[(f64, usize)],
    at: f64,
) -> (Vec<DVec4>, Vec<(f64, usize)>) {
    let laid = laid_out(knots);
    let span = laid.partition_point(|&knot| knot <= at) - 1;
    let longer = (0..=poles.len())
        .map(|rank| {
            if rank + degree <= span {
                poles[rank]
            } else if rank > span {
                poles[rank - 1]
            } else {
                let share = (at - laid[rank]) / (laid[rank + degree] - laid[rank]);
                poles[rank - 1] * (1.0 - share) + poles[rank] * share
            }
        })
        .collect();
    let mut written = knots.to_vec();
    match written.iter().position(|&(value, _)| value >= at) {
        Some(rank) if written[rank].0 == at => written[rank].1 += 1,
        Some(rank) => written.insert(rank, (at, 1)),
        None => unreachable!("a knot is inserted within the knots"),
    }
    (longer, written)
}

/// The quarter of the circle of radius one from +X to +Y.
pub(crate) fn quarter() -> WrittenCurve {
    WrittenCurve {
        degree: 2,
        poles: vec![DVec3::X, DVec3::new(1.0, 1.0, 0.0), DVec3::Y],
        weights: Some(vec![1.0, FRAC_1_SQRT_2, 1.0]),
        knots: vec![(0.0, 3), (1.0, 3)],
    }
}

fn held(written: WrittenCurve) -> Curve {
    Curve::Spline(SplineCurve::try_from(written).expect("the curve is held"))
}

/// A curve from its weighted poles.
fn weighted(degree: usize, poles: &[DVec4], knots: Vec<(f64, usize)>) -> WrittenCurve {
    WrittenCurve {
        degree,
        poles: poles.iter().map(|pole| pole.truncate() / pole.w).collect(),
        weights: Some(poles.iter().map(|pole| pole.w).collect()),
        knots,
    }
}

/// `(10t, 6t^p - 3t, 4t^2 or 4t)` over `1 + t/2` when rational: its weighted
/// point at `t`, and how fast that runs.
fn along(degree: usize, rational: bool, t: f64) -> [DVec4; 2] {
    let bent = degree.min(2) as i32;
    let high = degree as i32;
    let slope = if rational { 0.5 } else { 0.0 };
    [
        DVec4::new(
            10.0 * t,
            6.0 * t.powi(high) - 3.0 * t,
            4.0 * t.powi(bent),
            1.0 + slope * t,
        ),
        DVec4::new(
            10.0,
            6.0 * f64::from(high) * t.powi(high - 1) - 3.0,
            4.0 * f64::from(bent) * t.powi(bent - 1),
            slope,
        ),
    ]
}

/// The same curve written over `knots`.
fn polynomial(degree: usize, rational: bool, knots: Vec<(f64, usize)>) -> WrittenCurve {
    let slope = if rational { 0.5 } else { 0.0 };
    let poles: Vec<DVec4> = windows(degree, &knots)
        .iter()
        .map(|window| {
            let of = |power| blossom(power, window);
            DVec4::new(
                10.0 * of(1),
                6.0 * of(degree) - 3.0 * of(1),
                4.0 * of(degree.min(2)),
                1.0 + slope * of(1),
            )
        })
        .collect();
    let written = weighted(degree, &poles, knots);
    WrittenCurve {
        weights: written.weights.filter(|_| rational),
        ..written
    }
}

/// The point at `t` and the derivative there.
fn expected(degree: usize, rational: bool, t: f64) -> [DVec3; 2] {
    let [at, run] = along(degree, rational, t);
    let point = at.truncate() / at.w;
    [point, (run.truncate() - point * run.w) / at.w]
}

#[test]
fn a_quarter_circle_written_as_a_rational_curve_is_one() {
    let circle = held(quarter());
    for step in 0..=1000 {
        let t = f64::from(step) / 1000.0;
        let point = circle.point(t);
        assert!(
            (point.length() - 1.0).abs() < 1e-14 && point.z == 0.0,
            "at {t} the curve stands {} from the centre, at the height {}",
            point.length(),
            point.z,
        );

        let across = FRAC_PI_8.tan();
        let along = (2.0 * t - 1.0) * across;
        let angle = FRAC_PI_4 + 2.0 * along.atan();
        let expected = DVec3::new(angle.cos(), angle.sin(), 0.0);
        assert!(
            (point - expected).length() < 1e-14,
            "at {t} the curve stands at {point}, where the circle does at {expected}",
        );
        let speed = 4.0 * across / (1.0 + along * along);
        let run = DVec3::new(-angle.sin(), angle.cos(), 0.0) * speed;
        assert!(
            (circle.derivative(t) - run).length() < 1e-13,
            "at {t} the curve runs by {}, the circle by {run}",
            circle.derivative(t),
        );
    }
    let turned = circle.point(1.0);
    assert!((turned.y.atan2(turned.x) - FRAC_PI_2).abs() < 1e-14);
}

#[test]
fn inserting_a_knot_changes_no_point_of_a_curve() {
    let bent = polynomial(3, true, clamped(3, &[(0.1, 1), (0.13, 1), (0.8, 2)]));
    for (what, written, size) in [
        ("the quarter circle", quarter(), 1.0),
        ("an uneven rational cubic", bent, 10.0),
    ] {
        let whole = held(written.clone());
        let weights = written.weights.clone().expect("both are rational");
        let mut poles: Vec<DVec4> = (written.poles.iter().zip(weights))
            .map(|(pole, weight)| (*pole * weight).extend(weight))
            .collect();
        let mut knots = written.knots.clone();
        for knot in [0.3, 0.3, 0.7, 0.55] {
            (poles, knots) = inserted(&poles, written.degree, &knots, knot);
            let longer = held(weighted(written.degree, &poles, knots.clone()));
            for step in 0..=300 {
                let t = f64::from(step) / 300.0;
                let moved = longer.point(t).distance(whole.point(t));
                assert!(
                    moved < 1e-14 * size,
                    "{what}, {knot} inserted: its point at {t} moved by {moved}",
                );
                let sped = (longer.derivative(t) - whole.derivative(t)).length();
                assert!(
                    sped < 1e-11 * size,
                    "{what}, {knot} inserted: its derivative at {t} changed by {sped}",
                );
            }
        }
    }
}

/// Differences of the poles a narrow piece is cut down to, over its width, keep
/// eight figures out of sixteen; differences of the poles as they were written
/// keep them all.
#[test]
fn the_derivative_of_a_piece_a_hundred_millionth_wide_is_as_right_as_beside_it() {
    let narrow = [0.5, 0.5 + 1e-8];
    for degree in 2..=5 {
        for rational in [false, true] {
            let knots = clamped(degree, &narrow.map(|knot| (knot, 1)));
            let curve = held(polynomial(degree, rational, knots));
            for t in [0.25, narrow[0], 0.5 + 0.3e-8, 0.5 + 0.9e-8, narrow[1], 0.75] {
                let [point, run] = expected(degree, rational, t);
                assert!(
                    curve.point(t).distance(point) < 1e-13,
                    "degree {degree}, rational {rational}: the point at {t} is {}, not {point}",
                    curve.point(t),
                );
                assert!(
                    (curve.derivative(t) - run).length() < 1e-12 * 40.0,
                    "degree {degree}, rational {rational}: the derivative at {t} is {}, not {run}",
                    curve.derivative(t),
                );
            }
        }
    }
}

#[test]
fn a_polynomial_written_over_any_knots_is_itself_with_its_derivative() {
    for degree in 1..=5 {
        for rational in [false, true] {
            for (what, knots) in [
                ("one piece", clamped(degree, &[])),
                (
                    "uneven knots",
                    clamped(degree, &[(0.1, 1), (0.13, 1), (0.8, 1)]),
                ),
                (
                    "a knot of full multiplicity",
                    clamped(degree, &[(0.4, degree)]),
                ),
                ("knots running on past both ends", running_on(degree)),
            ] {
                let curve = held(polynomial(degree, rational, knots));
                for t in [
                    0.0, 0.05, 0.1, 0.12, 0.13, 0.37, 0.4, 0.55, 0.6, 0.8, 0.97, 1.0,
                ] {
                    let [point, run] = expected(degree, rational, t);
                    let (at, by) = (curve.point(t), curve.derivative(t));
                    assert!(
                        at.distance(point) < 1e-13 && (by - run).length() < 1e-11,
                        "degree {degree}, rational {rational}, {what}: at {t} it stands at {at} \
                         and runs by {by}, not {point} and {run}",
                    );
                }
            }
        }
    }
}
