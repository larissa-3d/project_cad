//! Lines cast at bodies holding a free form, listed by hand in
//! `topology/tests/free_form/bodies.rs`, each patch written every way of
//! `Chart::every`. Where a line crosses one is a closed form, or where the
//! closed form telling inside from outside changes sign along it (`told.rs`).
//!
//! Closes #1432 — the two criteria about lines; those about the drawing are
//! answered in `brep/tessellation/tests/free_form.rs`, and what it must not
//! break in the two `unmoved.rs`.
//! - Lines through a box with two bulging faces, one with a rational dome and
//!   one with a long edge rounded meet them where closed forms say; a wavy
//!   ruled face is crossed nine times —
//!   `lines_through_a_bulging_box_meet_both_bulges_where_the_polynomial_says`,
//!   `lines_through_a_rational_dome_meet_it_at_the_places_they_are_drawn_through`,
//!   `lines_across_a_long_edge_rounded_by_a_patch_meet_it_where_the_circle_says`,
//!   `hundreds_of_slanted_lines_meet_the_three_bodies_where_their_closed_forms_change_sign`,
//!   `a_line_along_a_wavy_ruled_face_crosses_it_nine_times_where_chebyshev_says`,
//!   `a_line_crosses_a_wavy_ruled_face_at_every_knot_of_it_once_however_many_there_are`
//! - and every crossing is found or the line told doubtful, never one missed —
//!   `a_line_touching_a_free_form_is_doubtful_and_one_a_hair_off_is_never_told_short_of_a_crossing`,
//!   `a_line_lying_in_a_free_form_is_doubtful_along_a_knot_or_between_two`
//! - Inside and outside of the bulging box are told right at a thousand
//!   places, those level with a knot included —
//!   `inside_and_outside_of_a_bulging_box_are_told_right_at_a_thousand_places`,
//!   `a_place_whose_first_ray_leaves_through_a_corner_of_the_knots_is_told_right`,
//!   `a_place_whose_first_ray_touches_a_free_form_is_told_right_by_another`

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::super::DIRECTIONS;
use crate::brep::Declined;
use crate::brep::topology::Body;
use crate::brep::topology::tests::free_form::bodies::comb::{MIDDLE, chebyshev, combed, parabolas};
use crate::brep::topology::tests::free_form::bodies::told::{self, Told};
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, Part, domed, laid, rise, rounded, slab,
};
use crate::soundness::Random;

const AWAY: [DVec3; 2] = [DVec3::ZERO, DVec3::new(1700.0, -900.0, 3000.0)];

/// The bodies of a listing written every way, near the origin and 3 m from it.
fn each(
    what: &str,
    listing: impl Fn(&Chart, DVec3) -> crate::brep::listing::Listing,
    mut ask: impl FnMut(&Body, &Chart, DVec3, &str),
) {
    for chart in Chart::every() {
        for origin in AWAY {
            let what = format!("{what}, {chart:?}, at {origin}");
            ask(
                &laid(&what, &listing(&chart, origin)),
                &chart,
                origin,
                &what,
            );
        }
    }
}

/// Holds a line to the places it crosses the body at, in turn into the matter
/// and out of it.
fn crossed(body: &Body, [origin, direction]: [DVec3; 2], expected: &[f64], what: &str) {
    let eps = body.scale().eps();
    let found = body
        .crossings_along(origin, direction, eps)
        .unwrap_or_else(|why| panic!("{what}: the line from {origin} is declined {why:?}"));
    let steps: Vec<i32> = found.iter().map(|crossing| crossing.1).collect();
    let turns: Vec<i32> = (0..expected.len())
        .map(|rank| if rank % 2 == 0 { 1 } else { -1 })
        .collect();
    assert_eq!(steps, turns, "{what}: {found:?} against {expected:?}");
    for ((at, _), expected) in found.iter().zip(expected) {
        assert!(
            (at - expected).abs() * direction.length() <= 10.0 * eps,
            "{what}: crossed at {at}, expected at {expected}"
        );
    }
}

pub(super) fn bulging(chart: &Chart, origin: DVec3) -> crate::brep::listing::Listing {
    slab(Cover::Bulging, Part::Whole, chart, origin)
}

#[test]
fn lines_through_a_bulging_box_meet_both_bulges_where_the_polynomial_says() {
    each("the bulging box", bulging, |body, _, origin, what| {
        // Upright, at the middle, elsewhere and over two knots of a chart.
        for at in [[15.0, 10.0], [4.0, 17.0], [3.0, 8.0], [24.0, 9.0]].map(DVec2::from) {
            let line = [at.extend(-7.0) + origin, DVec3::Z * 2.0];
            let rise = rise(at);
            crossed(body, line, &[(7.0 - rise) / 2.0, (17.0 + rise) / 2.0], what);
        }
        // Across the middle, where a bulge is `5 v (1 − v)` high: in by the
        // wall at `y = 0`, half a millimetre from an edge of it, and out
        // through the bulge beside that edge.
        for slope in [0.15, 0.55, -0.4] {
            let start = if slope > 0.0 { 9.5 } else { 0.5 };
            let line = [
                DVec3::new(15.0, -2.0, start - 2.0 * slope) + origin,
                DVec3::new(0.0, 1.0, slope),
            ];
            // start + s y = 10 + 5 (y/20)(1 − y/20), or its like upside down.
            let gap = 0.5f64;
            let (square, linear) = (1.0 / 80.0, slope.abs() - 0.25);
            let root = (-linear + (linear * linear + 4.0 * square * gap).sqrt()) / (2.0 * square);
            crossed(body, line, &[2.0, 2.0 + root], what);
        }
    });
}

#[test]
fn lines_through_a_rational_dome_meet_it_at_the_places_they_are_drawn_through() {
    each("the domed cube", domed, |body, _, origin, what| {
        for [u, v] in [[0.5, 0.5], [0.1, 0.4], [0.8, 0.45], [0.13, 0.9], [0.3, 0.7]] {
            let b = u * (1.0 - u) * v * (1.0 - v);
            let on = DVec3::new(40.0 * u + 80.0 * b, 40.0 * v + 80.0 * b, 40.0 + 240.0 * b)
                / (1.0 + 4.0 * b);
            for lean in [
                DVec2::ZERO,
                DVec2::new(0.02, -0.01),
                DVec2::new(-0.05, 0.03),
            ] {
                let foot = on - lean.extend(1.0) * (on.z + 3.0);
                let line = [foot + origin, lean.extend(1.0)];
                crossed(body, line, &[3.0, on.z + 3.0], what);
            }
        }
    });
}

#[test]
fn lines_across_a_long_edge_rounded_by_a_patch_meet_it_where_the_circle_says() {
    let rounded = |chart: &Chart, origin: DVec3| rounded(Some(chart), false, origin);
    each("the rounded box", rounded, |body, _, origin, what| {
        for x in [0.7, 15.0, 28.0] {
            for turn in [0.05, 0.4, PI / 4.0, 1.2, 1.5] {
                // Through the round where it stands at `turn`, leaning
                // otherwise than the radius there.
                let on = DVec2::new(16.0, 6.0) + DVec2::from_angle(turn) * 4.0;
                for lean in [0.6, PI / 4.0, 1.0] {
                    let way = DVec2::from_angle(lean);
                    let enters = (on.x / way.x).min(on.y / way.y);
                    let start = on - way * (enters + 2.0);
                    let line = [
                        DVec3::new(x, start.x, start.y) + origin,
                        DVec3::new(0.0, way.x, way.y),
                    ];
                    crossed(body, line, &[2.0, enters + 2.0], what);
                }
            }
        }
    });
}

/// Where the closed form of a body changes sign along a line, for one that
/// nowhere comes near its border without crossing it clearly.
fn told_along(told: Told, [from, along]: [DVec3; 2]) -> Option<Vec<f64>> {
    const STEPS: usize = 2000;
    let read = |at: f64| told(from + along * at);
    let places: Vec<f64> = (0..=STEPS).map(|step| step as f64 / STEPS as f64).collect();
    let values: Vec<f64> = places.iter().map(|&at| read(at)).collect();
    let near = 3.0 * along.length() / STEPS as f64;
    let grazed = values.windows(3).any(|three| {
        let [one, two, other] = [three[0], three[1], three[2]];
        two.abs() < near
            && (one > 0.0) == (two > 0.0)
            && (two > 0.0) == (other > 0.0)
            && two.abs() <= one.abs().min(other.abs())
    });
    if grazed {
        return None;
    }
    let roots = (0..STEPS)
        .filter(|&step| (values[step] > 0.0) != (values[step + 1] > 0.0))
        .map(|step| {
            let (mut low, mut high) = (places[step], places[step + 1]);
            for _ in 0..60 {
                let middle = (low + high) / 2.0;
                if (read(middle) > 0.0) == (read(low) > 0.0) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            (low + high) / 2.0
        })
        .collect();
    Some(roots)
}

#[test]
fn hundreds_of_slanted_lines_meet_the_three_bodies_where_their_closed_forms_change_sign() {
    type Listed = fn(&Chart, DVec3) -> crate::brep::listing::Listing;
    let bodies: [(&str, Listed, Told, DVec3); 3] = [
        (
            "the bulging box",
            bulging,
            told::bulging,
            DVec3::new(30.0, 20.0, 10.0),
        ),
        (
            "the domed cube",
            domed,
            told::domed,
            DVec3::new(40.0, 40.0, 42.0),
        ),
        (
            "the rounded box",
            |chart, origin| rounded(Some(chart), false, origin),
            told::rounded,
            DVec3::new(30.0, 20.0, 10.0),
        ),
    ];
    for (what, listing, told, size) in bodies {
        let mut random = Random::seeded(1432);
        let lines: Vec<([DVec3; 2], Vec<f64>)> = (0..400)
            .filter_map(|_| {
                let [one, other] =
                    [0, 1].map(|_| DVec3::from([0, 1, 2].map(|_| random.between(-0.6, 0.6))));
                let along = (other - one).normalize() * 160.0;
                let line = [size * (one + 0.5) - along / 2.0, along];
                Some((line, told_along(told, line)?))
            })
            .collect();
        let through = lines.iter().filter(|(_, places)| !places.is_empty());
        assert!(through.count() >= 150, "{what}: lines through it");
        for chart in Chart::every() {
            let body = laid(what, &listing(&chart, DVec3::ZERO));
            let eps = body.scale().eps();
            let mut doubtful = 0;
            for (line, expected) in &lines {
                if body.crossings_along(line[0], line[1], eps) == Err(Declined::Tie) {
                    doubtful += 1;
                } else {
                    crossed(&body, *line, expected, &format!("{what}, {chart:?}"));
                }
            }
            assert!(
                doubtful <= 4,
                "{what}, {chart:?}: {doubtful} lines doubtful"
            );
        }
    }
}

/// The line along a wavy wall, `off` beside its middle and rising as it goes,
/// from 5 before the post: it stands at `y` at `y + 5`.
fn along_the_wave(off: f64, origin: DVec3) -> [DVec3; 2] {
    [
        DVec3::new(MIDDLE + off, -5.0, 3.0) + origin,
        DVec3::new(0.0, 1.0, 0.1),
    ]
}

#[test]
fn a_line_along_a_wavy_ruled_face_crosses_it_nine_times_where_chebyshev_says() {
    let listing = |chart: &Chart, origin| combed(&chebyshev(), chart, origin);
    each("the wavy post", listing, |body, _, origin, what| {
        let nine = (1..=9).map(|k| 10.0 * (1.0 - (f64::from(2 * k - 1) * PI / 18.0).cos()));
        // The wall ends a millimetre past the line, which leaves by the side.
        let expected: Vec<f64> = nine.chain([20.0]).map(|y| y + 5.0).collect();
        crossed(body, along_the_wave(0.0, origin), &expected, what);
    });
}

/// Where the line `off` beside the middle of the wave of `parabolas` crosses
/// it, and the sides before it and past it.
pub(super) fn crossed_by_parabolas(pieces: usize, off: f64) -> Vec<f64> {
    let width = 20.0 / pieces as f64;
    let mut places = Vec::new();
    // The wall starts 2 past its middle, so the line starts in the matter.
    places.push(0.0);
    for piece in 0..pieces {
        let from = width * piece as f64;
        let side = if piece % 2 == 0 { 1.0 } else { -1.0 };
        let depth = side * off;
        if depth <= 0.0 {
            // Its joint with the next one is told once, by the one after it.
            if off == 0.0 && piece > 0 {
                places.push(from);
            }
            continue;
        }
        if piece == 0 {
            places.push(((2.0 - depth) / 2.0).sqrt() * width);
        } else if piece + 1 == pieces {
            places.push(from + (1.0 - ((2.0 - depth) / 2.0).sqrt()) * width);
        } else if depth < 1.0 {
            let apart = (1.0 - depth).sqrt() / 2.0;
            places.extend([0.5 - apart, 0.5 + apart].map(|share| from + share * width));
        }
    }
    if places.len() % 2 == 1 {
        places.push(20.0);
    }
    places.into_iter().map(|y| y + 5.0).collect()
}

#[test]
fn a_line_crosses_a_wavy_ruled_face_at_every_knot_of_it_once_however_many_there_are() {
    for (pieces, count) in [(10, 9), (25, 24)] {
        let listing = |chart: &Chart, origin| combed(&parabolas(pieces), chart, origin);
        each("the post of parabolas", listing, |body, _, origin, what| {
            let through = crossed_by_parabolas(pieces, 0.0);
            let on_the_wall = (through.iter()).filter(|&&at| at > 5.0 && at < 25.0);
            assert_eq!(on_the_wall.count(), count, "the closed form itself");
            crossed(body, along_the_wave(0.0, origin), &through, what);
            // Beside the knots, and close under the crests of the wave.
            for off in [0.37, -0.8, 0.999, -0.999, 1.001] {
                let expected = crossed_by_parabolas(pieces, off);
                crossed(body, along_the_wave(off, origin), &expected, what);
            }
        });
    }
}

#[test]
fn a_line_touching_a_free_form_is_doubtful_and_one_a_hair_off_is_never_told_short_of_a_crossing() {
    let tie = Err(Declined::Tie);
    for chart in Chart::every() {
        let post = laid("the post", &combed(&parabolas(10), &chart, DVec3::ZERO));
        let eps = post.scale().eps();
        for off in [1.0, -1.0, 1.0 - 1e-7] {
            let [from, along] = along_the_wave(off, DVec3::ZERO);
            let found = post.crossings_along(from, along, eps);
            assert_eq!(found, tie, "{chart:?}, {off} beside the middle");
        }
        for hair in [1e-12, 1e-10, 1e-9, 1e-8, 1e-6, 1e-5] {
            for off in [1.0 - hair, 1.0 + hair] {
                let [from, along] = along_the_wave(off, DVec3::ZERO);
                let Ok(found) = post.crossings_along(from, along, eps) else {
                    continue;
                };
                let expected = crossed_by_parabolas(10, off);
                assert_eq!(found.len(), expected.len(), "{chart:?}, {off}: {found:?}");
            }
        }
        // Level with the top of the bulge, both ways.
        let slab = laid("the bulging box", &bulging(&chart, DVec3::ZERO));
        for along in [DVec3::X, DVec3::Y, DVec3::new(0.6, -0.8, 0.0)] {
            let summit = DVec3::new(15.0, 10.0, 11.25);
            let found = slab.crossings_along(summit - along * 40.0, along, slab.scale().eps());
            assert_eq!(found, tie, "{chart:?}, along {along} by the summit");
        }
    }
}

#[test]
fn a_line_lying_in_a_free_form_is_doubtful_along_a_knot_or_between_two() {
    for chart in Chart::every() {
        let post = laid("the post", &combed(&parabolas(10), &chart, DVec3::ZERO));
        // Up the wall, at a knot of the wave and at the crest of a piece.
        for foot in [DVec2::new(30.0, 8.0), DVec2::new(31.0, 9.0)] {
            let found = post.crossings_along(foot.extend(-4.0), DVec3::Z, post.scale().eps());
            assert_eq!(found, Err(Declined::Tie), "{chart:?}, up from {foot}");
        }
        // Along a flat patch, and on a line of it no knot runs along.
        let flat = slab(Cover::Flat, Part::Whole, &chart, DVec3::ZERO);
        let flat = laid("the slab under a flat patch", &flat);
        for along in [DVec3::X, DVec3::Y, DVec3::new(0.6, 0.8, 0.0)] {
            let from = DVec3::new(15.0, 10.0, 10.0) - along * 40.0;
            let found = flat.crossings_along(from, along, flat.scale().eps());
            assert_eq!(found, Err(Declined::Tie), "{chart:?}, {along} on it");
        }
        crossed(
            &flat,
            [DVec3::new(9.0, 8.0, 14.0), DVec3::new(0.1, 0.0, -1.0)],
            &[4.0, 14.0],
            "down through the flat patch",
        );
    }
}

fn wound(body: &Body, at: DVec3, expected: i32, what: &str) {
    let found = body.winding(at, body.scale().eps());
    assert_eq!(found, Ok(expected), "{what}: the winding at {at}");
}

#[test]
fn inside_and_outside_of_a_bulging_box_are_told_right_at_a_thousand_places() {
    for (rank, chart) in Chart::every().iter().enumerate() {
        let what = format!("{chart:?}");
        let body = laid(&what, &bulging(chart, DVec3::ZERO));
        let mut random = Random::seeded(1432 + rank as u64);
        let knots = chart
            .inner
            .each_ref()
            .map(|knots| knots.iter().map(|knot| knot.0).collect::<Vec<_>>());
        let [across, along] = [(0, 30.0), (1, 20.0)].map(|(way, size)| {
            let mut lines = vec![size / 2.0];
            lines.extend(knots[way].iter().map(|knot| knot * size));
            lines
        });
        let mut sides = [0, 0];
        for turn in 0..1000 {
            let mut at = DVec2::new(random.between(-3.0, 33.0), random.between(-3.0, 23.0));
            // Three in four on a line of knots, or on two.
            if turn % 4 == 1 || turn % 4 == 3 {
                at.x = *random.pick(&across);
            }
            if turn % 4 >= 2 {
                at.y = *random.pick(&along);
            }
            let over = at.clamp(DVec2::ZERO, DVec2::new(30.0, 20.0));
            // Anywhere, within the reach of a bulge, or a hair off one.
            let z = match turn % 3 {
                0 => random.between(-4.0, 14.0),
                1 => 10.0 + random.between(-0.1, 1.4),
                _ => 10.0 + rise(over) + if turn % 2 == 0 { 1e-6 } else { -1e-6 },
            };
            let at = at.extend(if turn % 5 == 0 { 10.0 - z } else { z });
            let told = told::bulging(at);
            if told.abs() < 5e-7 {
                continue;
            }
            let inside = i32::from(told < 0.0);
            sides[inside as usize] += 1;
            wound(&body, at, inside, &what);
        }
        assert!(
            sides[0] >= 200 && sides[1] >= 200 && sides[0] + sides[1] >= 990,
            "{sides:?} outside and inside"
        );
    }
}

#[test]
fn a_place_whose_first_ray_leaves_through_a_corner_of_the_knots_is_told_right() {
    let first = DVec3::from(DIRECTIONS[0]).normalize();
    for chart in Chart::every() {
        let what = format!("{chart:?}");
        let body = laid(&what, &bulging(&chart, DVec3::ZERO));
        for u in [0.1, 0.13, 0.5, 0.8] {
            for v in [0.4, 0.45, 0.5] {
                let at = DVec2::new(30.0 * u, 20.0 * v);
                let on = at.extend(10.0 + rise(at));
                wound(&body, on - first * 0.75, 1, &what);
                wound(&body, on + first * 0.75, 0, &what);
                let under = at.extend(-rise(at));
                wound(&body, under - first * 0.75, 0, &what);
                wound(&body, under + first * 0.75, 1, &what);
            }
        }
    }
}

#[test]
fn a_place_whose_first_ray_touches_a_free_form_is_told_right_by_another() {
    let first = DVec3::from(DIRECTIONS[0]);
    // A piece of the wave two long is `4t (1 − t)` over its middle or under it:
    // it runs along the ray where `2 − 4t`, or less it, is this slope.
    let slope = first.x / first.y;
    for chart in Chart::every() {
        let what = format!("{chart:?}");
        let post = laid(&what, &combed(&parabolas(10), &chart, DVec3::ZERO));
        for (piece, side, inside) in [(4.0, 1.0, 0), (5.0, -1.0, 1)] {
            let t = (2.0 - side * slope) / 4.0;
            let on = DVec3::new(MIDDLE + side * 4.0 * t * (1.0 - t), 2.0 * (piece + t), 5.0);
            let along = post.crossings_along(on - first, first, post.scale().eps());
            assert_eq!(along, Err(Declined::Tie), "{what}: the ray by {on}");
            wound(&post, on - first * 0.5, inside, &what);
        }
    }
}
