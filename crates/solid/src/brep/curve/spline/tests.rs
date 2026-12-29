//! What a free-form curve is held as, and what is refused by name; its points
//! and its derivative are held in `brep/knots/tests.rs`.

use std::sync::Arc;

use glam::DVec3;

use super::*;
use crate::brep::curve::Curve;
use crate::brep::knots::Broken;
use crate::brep::knots::tests::quarter;

/// A cubic of five poles with one uneven knot, 3 m from the origin, its middle
/// pole twice as heavy.
fn far_bend() -> WrittenCurve {
    WrittenCurve {
        degree: 3,
        poles: [
            [0.0, 0.0, 0.0],
            [10.0, 5.0, 1.0],
            [20.0, 6.0, 4.0],
            [30.0, 2.0, 3.0],
            [40.0, 0.0, 0.0],
        ]
        .map(|pole| DVec3::from(pole) + DVec3::new(3000.0, -3000.0, 3000.0))
        .to_vec(),
        weights: Some(vec![1.0, 1.0, 2.0, 1.0, 1.0]),
        knots: vec![(-1.0, 4), (0.2, 1), (6.0, 4)],
    }
}

/// A curve, spoilt.
type Spoil = fn(&mut WrittenCurve);

fn held(written: WrittenCurve) -> SplineCurve {
    SplineCurve::try_from(written).expect("the curve is held")
}

#[test]
fn a_curve_is_held_as_it_was_written_and_a_clone_of_it_copies_no_pole() {
    let written = far_bend();
    let curve = held(written.clone());
    assert_eq!(*curve.written(), written);

    let cloned = curve.clone();
    assert!(
        Arc::ptr_eq(&cloned.0, &curve.0),
        "the clone copied its poles"
    );
    assert_eq!(cloned, curve);
    assert_eq!(held(written), curve, "written again, it is the same curve");
}

#[test]
fn two_curves_apart_in_one_pole_weight_or_knot_are_two() {
    let curve = held(far_bend());
    let changes: [fn(&mut WrittenCurve); 4] = [
        |written| written.poles[2].z += 1e-9,
        |written| written.weights.as_mut().expect("it is rational")[2] = 2.000_000_1,
        |written| written.weights = None,
        |written| written.knots[1].0 = 0.200_000_1,
    ];
    for (rank, change) in changes.into_iter().enumerate() {
        let mut written = far_bend();
        change(&mut written);
        assert_ne!(held(written), curve, "change {rank}");
    }
}

#[test]
fn a_point_of_a_curve_gives_its_parameter_back_and_an_open_curve_has_no_period() {
    for (written, from, to) in [(quarter(), 0.0, 1.0), (far_bend(), -1.0, 6.0)] {
        let curve = Curve::Spline(held(written));
        assert_eq!(curve.period(), None);
        for step in 0..=40 {
            let t = from + (to - from) * f64::from(step) / 40.0;
            let back = curve.parameter(curve.point(t));
            assert!((back - t).abs() < 1e-9, "{t} came back as {back}");
        }
    }
}

#[test]
fn a_curve_whose_writing_does_not_hold_together_is_malformed() {
    let broken: [(&str, Spoil); 16] = [
        ("a pole missing", |written| {
            written.poles.pop();
        }),
        ("a weight missing", |written| {
            written.weights.as_mut().expect("it is rational").pop();
        }),
        ("a knot counted once too often", |written| {
            written.knots[1].1 = 2
        }),
        ("no degree", |written| written.degree = 0),
        ("a degree past any count", |written| {
            written.degree = usize::MAX
        }),
        ("a knot counted past any count", |written| {
            written.knots[1].1 = usize::MAX
        }),
        ("nothing at all", |written| {
            written.poles.clear();
            written.weights = None;
            written.knots.clear();
        }),
        ("a knot no larger than the one before", |written| {
            written.knots[1].0 = -1.0
        }),
        ("a knot smaller than the one before", |written| {
            written.knots[1].0 = -1.5
        }),
        ("a knot counted nought times", |written| {
            written.knots.insert(1, (0.1, 0))
        }),
        ("a knot that is no number", |written| {
            written.knots[1].0 = f64::NAN
        }),
        ("a knot without an end", |written| {
            written.knots[2].0 = f64::INFINITY
        }),
        ("a pole that is no number", |written| {
            written.poles[1].y = f64::NAN
        }),
        ("a weight of nought", |written| {
            written.weights.as_mut().expect("it is rational")[2] = 0.0
        }),
        ("a weight under nought", |written| {
            written.weights.as_mut().expect("it is rational")[2] = -1e-9
        }),
        ("a weight that is no number", |written| {
            written.weights.as_mut().expect("it is rational")[2] = f64::NAN
        }),
    ];
    for (what, break_it) in broken {
        let mut written = far_bend();
        break_it(&mut written);
        let answer = SplineCurve::try_from(written);
        assert_eq!(answer, Err(Broken::Malformed), "{what}");
    }
}

#[test]
fn a_curve_broken_apart_at_a_knot_or_with_no_range_is_malformed() {
    let line = |degree: usize, count: usize, knots: &[(f64, usize)]| WrittenCurve {
        degree,
        poles: (0..count).map(|rank| DVec3::X * rank as f64).collect(),
        weights: None,
        knots: knots.to_vec(),
    };
    let held = [
        (
            "as often as the degree",
            line(2, 5, &[(0.0, 3), (0.5, 2), (1.0, 3)]),
        ),
        (
            "a range between two of them",
            line(2, 3, &[(0.0, 2), (1.0, 1), (2.0, 1), (3.0, 2)]),
        ),
    ];
    for (what, written) in held {
        assert!(
            SplineCurve::try_from(written).is_ok(),
            "an inner knot {what}"
        );
    }
    let refused = [
        (
            "once more than the degree",
            line(2, 6, &[(0.0, 3), (0.5, 3), (1.0, 3)]),
        ),
        ("once more at the end", line(2, 4, &[(0.0, 4), (1.0, 3)])),
        (
            "with no range",
            line(2, 3, &[(0.0, 1), (1.0, 1), (2.0, 2), (3.0, 2)]),
        ),
    ];
    for (what, written) in refused {
        assert_eq!(
            SplineCurve::try_from(written),
            Err(Broken::Malformed),
            "{what}"
        );
    }
}

#[test]
fn a_very_light_pole_and_two_knots_a_hair_apart_are_held() {
    let mut light = far_bend();
    light.weights.as_mut().expect("it is rational")[2] = 1e-9;
    let mut near = far_bend();
    near.knots = vec![(-1.0, 4), (-1.0 + 1e-8, 1), (6.0, 4)];
    for written in [light, near] {
        assert_eq!(*held(written.clone()).written(), written);
    }
}
