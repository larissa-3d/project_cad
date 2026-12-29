//! How far a body goes whose faces lie on free forms, past its corners.
//!
//! Closes #1415 — its third criterion only; where a place stands against such
//! a face is answered in `brep/domain/tests/free_form.rs`, what it weighs in
//! `brep/volume/tests/free_form.rs`, and how it is put together in
//! `brep/assembly/tests/free_form.rs`.
//! - The top of a bulge is within the body's bounds; one that is trimmed off
//!   does not widen them —
//!   `the_box_of_a_bulging_body_reaches_the_top_of_its_bulge_and_no_further`,
//!   `a_hump_trimmed_off_does_not_widen_the_box_and_one_left_does` and, along
//!   any direction,
//!   `the_furthest_point_of_a_bulge_along_a_slant_is_found_where_its_face_holds_it`
//! - an edge that bulges past its two corners is within them too —
//!   `the_box_of_a_body_cut_short_of_its_bulge_reaches_as_high_as_the_cut_does`
//! - found on the way: the bodies these tests rest on hold together, each edge
//!   on its faces to rounding —
//!   `every_edge_of_the_bodies_listed_by_hand_lies_on_its_faces`
//! - and the tolerance is taken against that reach —
//!   `a_body_reaches_from_the_origin_as_far_as_its_bulge`

use glam::{DVec2, DVec3};

use super::super::Body;
use bodies::{
    Chart, Cover, Part, TOP, domed, face_of, humped, humps, laid, on_the_cut, parted_on_top,
    read_at, rise, rounded, slab, wavy,
};

pub(crate) mod bodies;

/// How near a box is asked to stand to what it holds, either side of it.
const CLOSE: f64 = 1e-9;

fn assert_boxed(what: &str, body: &Body, low: DVec3, high: DVec3) {
    let (found_low, found_high) = body.bounds().expect("a body has a box");
    assert!(
        (found_low - low).abs().max_element() <= CLOSE
            && (found_high - high).abs().max_element() <= CLOSE,
        "{what}: the box runs from {found_low} to {found_high}, not from {low} to {high}"
    );
}

/// The largest value of `f` over `[0, 1]`, which has one summit near each of
/// the places that stand higher than their neighbours.
pub(crate) fn summit(f: impl Fn(f64) -> f64) -> f64 {
    const PLACES: usize = 4000;
    let at = |rank: usize| rank as f64 / PLACES as f64;
    let best = (0..=PLACES)
        .max_by(|&one, &other| f(at(one)).total_cmp(&f(at(other))))
        .expect("there are places");
    let [mut low, mut high] = [at(best.max(1) - 1), at((best + 1).min(PLACES))];
    for _ in 0..100 {
        let third = (high - low) / 3.0;
        if f(low + third) < f(high - third) {
            low += third;
        } else {
            high -= third;
        }
    }
    f((low + high) / 2.0).max(f(at(best)))
}

#[test]
fn every_edge_of_the_bodies_listed_by_hand_lies_on_its_faces() {
    let mut all = vec![
        ("a round wall".to_string(), rounded(None, true, DVec3::ZERO)),
        ("humps".to_string(), humped([0.0, 1.0])),
        ("a hump".to_string(), humped([0.5, 1.0])),
    ];
    for chart in Chart::every() {
        let origin = DVec3::new(1000.0, -1000.0, 1000.0);
        for (what, listing) in [
            ("bulging", slab(Cover::Bulging, Part::Whole, &chart, origin)),
            (
                "cut short",
                slab(Cover::Bulging, Part::Short, &chart, origin),
            ),
            ("cut past", slab(Cover::Bulging, Part::Past, &chart, origin)),
            ("flat", slab(Cover::Flat, Part::Short, &chart, origin)),
            ("parted", parted_on_top(&chart)),
            ("domed", domed(&chart, origin)),
            ("rounded", rounded(Some(&chart), false, origin)),
            ("rounded, written", rounded(Some(&chart), true, origin)),
            ("wavy", wavy(&chart, origin)),
        ] {
            all.push((format!("{what}, {chart:?}"), listing));
        }
        for cover in [Cover::Bulging, Cover::Flat] {
            let patch = bodies::covering(cover, 10.0, 1.0, &chart, DVec3::ZERO);
            let at = DVec2::new(7.0, 13.0);
            let high = if cover == Cover::Flat { 0.0 } else { rise(at) };
            let off = (patch.point(read_at(cover, at, &chart))).distance(at.extend(10.0 + high));
            assert!(off < 1e-10, "{cover:?}, {chart:?}: {off} off");
        }
    }
    for (what, listing) in all {
        for (rank, edge) in listing.edges.iter().enumerate() {
            let [one, other] = edge.sides[..] else {
                panic!("{what}: edge {rank} has the sides {:?}", edge.sides);
            };
            assert_ne!(one.1, other.1, "{what}: edge {rank}");
            let ends = edge.ends.expect("the edge has corners");
            for (at, corner) in [edge.from, edge.to].into_iter().zip(ends) {
                let off = edge.curve.point(at).distance(listing.vertices[corner]);
                assert!(off < 1e-10, "{what}: edge {rank} ends {off} off its corner");
            }
            for step in 0..=20 {
                let t = edge.from + (edge.to - edge.from) * f64::from(step) / 20.0;
                for (face, _) in [one, other] {
                    let off = listing.faces[face].surface.distance(edge.curve.point(t));
                    assert!(off.abs() < 1e-10, "{what}: edge {rank} is {off} off {face}");
                }
            }
        }
    }
}

#[test]
fn the_box_of_a_bulging_body_reaches_the_top_of_its_bulge_and_no_further() {
    for chart in Chart::every() {
        for origin in [DVec3::ZERO, DVec3::new(1000.0, -1000.0, 1000.0)] {
            for (part, from, to) in [(Part::Whole, 0.0, 30.0), (Part::Past, 6.0, 30.0)] {
                let what = format!("{part:?} about {origin}, {chart:?}");
                let body = laid(&what, &slab(Cover::Bulging, part, &chart, origin));
                assert_boxed(
                    &what,
                    &body,
                    origin + DVec3::new(from, 0.0, -1.25),
                    origin + DVec3::new(to, 20.0, 11.25),
                );
            }
        }
    }
}

/// The summit is past the cut, so what is left climbs all the way to it and is
/// highest somewhere along it: higher than its corners, and lower than the
/// summit gone.
#[test]
fn the_box_of_a_body_cut_short_of_its_bulge_reaches_as_high_as_the_cut_does() {
    let high = summit(|t| rise(on_the_cut(t)));
    assert!(high > 1.0 && high < 1.249, "{high}");
    for chart in Chart::every() {
        let what = format!("{chart:?}");
        let body = laid(
            &what,
            &slab(Cover::Bulging, Part::Short, &chart, DVec3::ZERO),
        );
        assert_boxed(
            &what,
            &body,
            DVec3::new(0.0, 0.0, -high),
            DVec3::new(16.0, 20.0, 10.0 + high),
        );
    }
}

#[test]
fn a_hump_trimmed_off_does_not_widen_the_box_and_one_left_does() {
    let patch = humps();
    let highest = |from: f64, to: f64| {
        summit(|share| patch.point(DVec2::new(from + (to - from) * share, 0.5)).z)
    };
    let [tall, small] = [highest(0.0, 0.5), highest(0.5, 1.0)];
    assert!(tall > small + 2.0 && small > 11.0, "{tall} and {small}");
    for (what, kept, high) in [
        ("both humps", [0.0, 1.0], tall),
        ("the tall one alone", [0.0, 0.5], tall),
        ("the small one alone", [0.5, 1.0], small),
        ("neither", [0.0, 0.05], highest(0.0, 0.05)),
    ] {
        let body = laid(what, &humped(kept));
        assert_boxed(
            what,
            &body,
            DVec3::new(30.0 * kept[0], 0.0, 0.0),
            DVec3::new(30.0 * kept[1], 20.0, high),
        );
    }
}

/// Where the bulge `z = 10 + rise(x, y)` runs level across `way`: the summit of
/// `way · (x, y, z)`, by Newton's method from its top.
fn furthest_along(way: DVec3) -> DVec3 {
    let mut at = DVec2::splat(0.5);
    for _ in 0..40 {
        let [u, v] = at.to_array();
        let slope = DVec2::new(
            20.0 * (1.0 - 2.0 * u) * v * (1.0 - v) * way.z + 30.0 * way.x,
            20.0 * u * (1.0 - u) * (1.0 - 2.0 * v) * way.z + 20.0 * way.y,
        );
        let bend = [
            -40.0 * v * (1.0 - v) * way.z,
            20.0 * (1.0 - 2.0 * u) * (1.0 - 2.0 * v) * way.z,
            -40.0 * u * (1.0 - u) * way.z,
        ];
        let whole = bend[0] * bend[2] - bend[1] * bend[1];
        at -= DVec2::new(
            bend[2] * slope.x - bend[1] * slope.y,
            bend[0] * slope.y - bend[1] * slope.x,
        ) / whole;
    }
    let at = DVec2::new(30.0 * at.x, 20.0 * at.y);
    at.extend(10.0 + rise(at))
}

#[test]
fn the_furthest_point_of_a_bulge_along_a_slant_is_found_where_its_face_holds_it() {
    for chart in Chart::every() {
        for [x, y] in [[0.0, 0.0], [0.05, 0.03], [-0.08, 0.02], [0.03, -0.1]] {
            let way = DVec3::new(x, y, 1.0).normalize();
            let top = furthest_along(way);
            let cut = (top.x - 6.0) / 10.0 - top.y / 20.0;
            for (part, holds) in [
                (Part::Whole, true),
                (Part::Short, cut < 0.0),
                (Part::Past, cut > 0.0),
            ] {
                let what = format!("{part:?} along {way}, {chart:?}");
                let body = laid(&what, &slab(Cover::Bulging, part, &chart, DVec3::ZERO));
                let found = body.bulges(face_of(&body, TOP), way);
                let near = |point: &DVec3| (*point - top).dot(way).abs() <= CLOSE;
                assert_eq!(found.iter().any(near), holds, "{what}: {found:?}, {top}");
            }
        }
    }
}

#[test]
fn a_body_reaches_from_the_origin_as_far_as_its_bulge() {
    let above = DVec3::Z * 100.0;
    for (part, reach) in [
        (Part::Whole, 111.25),
        (Part::Past, 111.25),
        (Part::Short, 110.0 + summit(|t| rise(on_the_cut(t)))),
    ] {
        let what = format!("{part:?}");
        let body = laid(&what, &slab(Cover::Bulging, part, &Chart::plain(), above));
        let found = body.reach();
        assert!(
            (found - reach).abs() <= CLOSE,
            "{what}: {found}, not {reach}"
        );
        assert!(body.scale().reach() >= reach - CLOSE, "{what}");
    }
}
