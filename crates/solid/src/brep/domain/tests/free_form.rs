//! A face on a free form seen in its patch's parameters, whose units mean
//! nothing: what is near is told by lengths in space.
//!
//! Closes #1415 — its first criterion only, and what an edge is read by; the
//! rest is in `brep/volume/tests/free_form.rs`,
//! `brep/topology/tests/free_form.rs` and `brep/assembly/tests/free_form.rs`.
//! - Inside, outside and border are told on a bulging face, on one trimmed by a
//!   slanted line, on a chart 0 to 1 wide laid over 30 mm, with uneven knots,
//!   and with knots spanning more than a turn —
//!   `a_place_is_told_from_the_border_of_a_free_form_face_by_its_distance_in_space`
//!   and
//!   `every_place_of_a_free_form_face_is_told_inside_or_outside_whatever_its_chart`
//! - an edge is read on a patch by its shadow, wherever it stands on it, and
//!   either way along —
//!   `an_edge_is_seen_on_a_patch_where_each_of_its_points_stands`
//! - reading an edge declines where it leaves the patch, were it for a stretch
//!   no even sampling meets —
//!   `an_edge_leaving_its_patch_is_declined_however_short_the_stretch`

use glam::{DVec2, DVec3};

use super::super::*;
use crate::brep::curve::{Curve, Line, SplineCurve, WrittenCurve};
use crate::brep::knots::tests::{blossom, clamped, windows};
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, Part, TOP, covering, face_of, laid, on_the_cut, read_at, rounded, slab, wavy,
};

/// Which way the cut leaves what stands past it, square to it.
fn past_the_cut() -> DVec2 {
    DVec2::new(20.0, -10.0).normalize()
}

/// How far `at` stands inside the part, seen from above: nought on its border.
fn depth(part: Part, at: DVec2) -> f64 {
    let past = (at - on_the_cut(0.0)).dot(past_the_cut());
    let whole = at.x.min(30.0 - at.x).min(at.y).min(20.0 - at.y);
    match part {
        Part::Whole => whole,
        Part::Short => whole.min(-past),
        Part::Past => whole.min(past),
    }
}

fn faces() -> Vec<(String, Cover, Part, Chart, Body)> {
    let mut all = Vec::new();
    for cover in [Cover::Bulging, Cover::Flat] {
        for part in [Part::Whole, Part::Short, Part::Past] {
            for chart in Chart::every() {
                let what = format!("{cover:?}, {part:?}, {chart:?}");
                let body = laid(&what, &slab(cover, part, &chart, DVec3::ZERO));
                all.push((what, cover, part, chart, body));
            }
        }
    }
    all
}

/// Ten tolerances off the border is off it and half of one is on it, both
/// ways: on a chart 1 wide over 30 mm lengths read as they are written would
/// take the first for the border, and on one 100 wide would miss the second.
/// The bulge leans by a sixth at most, which moves neither.
#[test]
fn a_place_is_told_from_the_border_of_a_free_form_face_by_its_distance_in_space() {
    for (what, cover, part, chart, body) in faces() {
        let top = face_of(&body, TOP);
        let cut = |t: f64| (on_the_cut(t), past_the_cut());
        let border: Vec<(DVec2, DVec2)> = [
            (DVec2::new(3.0, 0.0), DVec2::NEG_Y),
            (DVec2::new(2.0, 20.0), DVec2::Y),
            (DVec2::new(0.0, 13.0), DVec2::NEG_X),
            (DVec2::new(30.0, 7.0), DVec2::X),
            (DVec2::new(25.0, 0.0), DVec2::NEG_Y),
            cut(0.02),
            cut(0.35),
            cut(0.5),
            cut(0.81),
        ]
        .into_iter()
        .filter(|&(at, _)| depth(part, at).abs() < 1e-9)
        .collect();
        assert!(border.len() >= 3, "{what}: {border:?}");
        for eps in [body.scale().eps(), 1e-6, 1e-3] {
            for &(at, out) in &border {
                for (off, expected) in [
                    (10.0, None),
                    (0.5, Some(Location::Boundary)),
                    (0.0, Some(Location::Boundary)),
                    (-0.5, Some(Location::Boundary)),
                    (-10.0, None),
                ] {
                    let place = at + out * (off * eps);
                    if depth(Part::Whole, place) < 0.0 {
                        continue;
                    }
                    let expected = expected.unwrap_or(if depth(part, place) > 0.0 {
                        Location::Inside
                    } else {
                        Location::Outside
                    });
                    assert_eq!(
                        body.locate(top, read_at(cover, place, &chart), eps),
                        Ok(expected),
                        "{what}: {off} tolerances of {eps} out of the border at {at}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_place_of_a_free_form_face_is_told_inside_or_outside_whatever_its_chart() {
    for (what, cover, part, chart, body) in faces() {
        let top = face_of(&body, TOP);
        for across in 0..11 {
            for up in 0..9 {
                let at = DVec2::new(
                    30.0 * (f64::from(across) + 0.41) / 11.0,
                    20.0 * (f64::from(up) + 0.37) / 9.0,
                );
                let expected = if depth(part, at) > 0.0 {
                    Location::Inside
                } else {
                    Location::Outside
                };
                assert_eq!(
                    body.locate(top, read_at(cover, at, &chart), 1e-6),
                    Ok(expected),
                    "{what}: {at}"
                );
            }
        }
        let within = body.point_inside(top).expect("the face is read");
        let within = within.expect("the face has an inside");
        assert_eq!(
            body.locate(top, within, 1e-3),
            Ok(Location::Inside),
            "{what}"
        );
    }
}

/// How each edge of the face is seen: from one of its ends to the other, on
/// the edge and on along it all the way, running as it does, and the other way
/// once turned round. How fast it goes is the trace's own.
fn assert_seen(what: &str, body: &Body, face: FaceId) {
    let lying = body.face(face);
    let surface = body.surface(lying.surface);
    for coedge in lying.loops.iter().flatten() {
        let edge = body.edge(coedge.edge);
        let curve = body.curve(edge.curve);
        let trace = (body.trace(coedge.edge, lying.surface))
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));
        for (at, end) in [(trace.start(), edge.from), (trace.end(), edge.to)] {
            let off = surface.point(at).distance(curve.point(end));
            assert!(off <= 1e-8, "{what}: it ends {off} off the edge's end");
        }
        let back = trace.reversed();
        let mut before = edge.from - 1e-8;
        for step in 0..=40 {
            let share = f64::from(step) / 40.0;
            let [at, pace, _] = trace.at(share);
            let same = trace.place(share).distance(at) + back.place(1.0 - share).distance(at);
            assert!(same <= 1e-9, "{what}: {share} along is seen at two places");

            let point = surface.point(at);
            let t = body.parameter_on(coedge.edge, point);
            let off = curve.point(t).distance(point);
            assert!(off <= 1e-8, "{what}: {share} along is seen {off} off");
            assert!(
                t > before && t <= edge.to + 1e-8,
                "{what}: {t} after {before}"
            );
            before = if step == 0 { edge.from } else { t };

            let [first, second] = surface.tangents(at);
            let run = (first * pace.x + second * pace.y).normalize();
            let turned = run.distance(curve.derivative(t).normalize());
            assert!(
                turned <= 1e-6,
                "{what}: {share} along it runs {turned} askew"
            );
        }
    }
}

#[test]
fn an_edge_is_seen_on_a_patch_where_each_of_its_points_stands() {
    for (what, _, _, _, body) in faces() {
        assert_seen(&what, &body, face_of(&body, TOP));
    }
    for chart in Chart::every() {
        for (what, listing) in [
            ("a round", rounded(Some(&chart), false, DVec3::ZERO)),
            (
                "a round, its arcs written",
                rounded(Some(&chart), true, DVec3::ZERO),
            ),
            ("a wave", wavy(&chart, DVec3::ZERO)),
        ] {
            let what = format!("{what}, {chart:?}");
            let body = laid(&what, &listing);
            assert_seen(&what, &body, face_of(&body, 0));
        }
    }
}

/// The line the slab is cut along, one stretch of it a thousandth long lifted
/// off the patch by `high` at most.
fn lifted(high: f64) -> Curve {
    let knots = clamped(2, &[0.413, 0.4133, 0.4136, 0.414].map(|knot| (knot, 1)));
    let poles = (windows(2, &knots).iter().enumerate())
        .map(|(rank, window)| {
            let up = if rank == 3 { high / 0.75 } else { 0.0 };
            on_the_cut(blossom(1, window)).extend(10.0 + up)
        })
        .collect();
    let written = WrittenCurve {
        degree: 2,
        poles,
        weights: None,
        knots,
    };
    Curve::Spline(SplineCurve::try_from(written).expect("the curve is held"))
}

#[test]
fn an_edge_leaving_its_patch_is_declined_however_short_the_stretch() {
    let [start, end] = [0.0, 1.0].map(|t| on_the_cut(t).extend(10.0));
    let line = |up: f64| {
        let line = Line::through(start + DVec3::Z * up, end - start);
        let [from, to] = [start, end].map(|point| line.parameter(point));
        (Curve::Line(line), from, to)
    };
    let long = {
        let (line, from, to) = line(0.0);
        (line, from, to + 1.0)
    };
    for chart in Chart::every() {
        let flat = covering(Cover::Flat, 10.0, 1.0, &chart, DVec3::ZERO);
        let seen = |curve: &(Curve, f64, f64)| traced(&curve.0, &flat, curve.1, curve.2, 1e-6);
        for (what, on) in [
            ("on the patch", line(0.0)),
            ("a tenth of a tolerance over it", line(1e-7)),
            ("on it, lifted by nothing", (lifted(0.0), 0.0, 1.0)),
        ] {
            let trace = seen(&on);
            assert!(trace.is_ok(), "{what}, {chart:?}: {trace:?}");
        }
        for (what, off) in [
            ("a micron over it", line(1e-3)),
            ("lifted by a micron for a stretch", (lifted(1e-3), 0.0, 1.0)),
            ("running a millimetre past its side", long.clone()),
        ] {
            let trace = seen(&off);
            assert!(trace.is_err(), "{what}, {chart:?}: {trace:?}");
        }
    }
}
