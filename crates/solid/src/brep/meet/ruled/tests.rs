//! Which form a ruling's root is read by (#707): each of the three is right
//! where the other two are rounding.

use glam::{DVec2, DVec3};

use super::*;

/// The terms of a ruling crossing the other wall at the lengths `near` and
/// `far`, their square term `a`, the greatest size of `D`'s terms round the
/// cone being `size`.
fn crossing_at(size: f64, a: f64, near: f64, far: f64) -> (Ruled, Terms) {
    let cone = Cone::through(DVec3::ZERO, DVec3::Z, [DVec2::ZERO, DVec2::ONE]);
    let read = Ruled {
        size,
        ..Ruled::declined(&cone)
    };
    let terms = Terms {
        a: [a, 0.0],
        b: [-a * (near + far), 0.0],
        c: [a * near * far, 0.0],
    };
    (read, terms)
}

/// `√D` of a ruling crossing at `near` and `far`, signed as the length `at`
/// is read by it.
fn signed(a: f64, at: f64, other: f64) -> f64 {
    a * (at - other)
}

#[test]
fn both_lengths_a_ruling_crosses_a_wall_at_are_read_to_the_last_digits_whichever_side_of_the_foot_they_stand_on()
 {
    for (one, other) in [(2.0, 0.5), (-2.0, -0.5), (2.0, -0.5), (0.5, -2.0)] {
        let (read, terms) = crossing_at(1.0, 0.25, one, other);
        for (at, across) in [(one, other), (other, one)] {
            let found = read.solved(&terms, signed(0.25, at, across));
            assert!((found - at).abs() < 1e-14, "{found} instead of {at}");
        }
    }
}

#[test]
fn the_length_within_reach_of_a_ruling_nearly_parallel_to_a_wall_is_read_without_the_far_one() {
    for (at, far) in [(2.0, 1e12), (-2.0, -1e12), (2.0, -1e12), (-2.0, 1e12)] {
        let a = 0.25 / 1e12;
        let (read, terms) = crossing_at(1.0, a, at, far);
        let found = read.solved(&terms, signed(a, at, far));
        assert!((found - at).abs() < 1e-11, "{found} instead of {at}");
    }
}

#[test]
fn a_ruling_parallel_to_a_wall_crosses_it_at_the_one_length_left() {
    let (read, _) = crossing_at(1.0, 1.0, 0.0, 0.0);
    let terms = Terms {
        a: [0.0, 0.0],
        b: [0.5, 0.0],
        c: [-1.5, 0.0],
    };
    let found = read.solved(&terms, 0.5);
    assert!((found - 3.0).abs() < 1e-14, "{found} instead of 3");
}

#[test]
fn a_length_beside_the_foot_is_read_free_of_the_rounding_of_what_is_left_at_the_foot() {
    for (at, other) in [(3e-7, 1e-7), (-3e-7, -1e-7), (1e-7, 3e-7), (-1e-7, -3e-7)] {
        let (read, mut terms) = crossing_at(1e6, 0.25, at, other);
        terms.c[0] += 1e-16;
        let found = read.solved(&terms, signed(0.25, at, other));
        assert!((found - at).abs() < 1e-14, "{found} instead of {at}");
    }
}

#[test]
fn a_ruling_touching_a_wall_at_the_foot_itself_is_read_there() {
    let (read, terms) = crossing_at(1.0, 0.25, 0.0, 0.0);
    assert_eq!(read.solved(&terms, 0.0).abs(), 0.0);
}
