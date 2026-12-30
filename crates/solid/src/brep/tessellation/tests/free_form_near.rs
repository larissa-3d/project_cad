//! Every triangle of a free form lies within the tolerance of it, by the
//! nearest distance from places all over the triangle, on patches drawn from a
//! seed. The criteria of #1432 are transcribed in `free_form.rs`.

use super::free_form::{on, viewed};
use crate::brep::surface::Surface;
use crate::brep::topology::Body;
use crate::brep::topology::tests::free_form::bodies::block::{Bent, drawn};
use crate::brep::topology::tests::free_form::bodies::{face_of, laid};
use crate::soundness::closed;

/// How many parts a side of a triangle is measured in.
const PARTS: usize = 6;

/// How far off its patch the first face is drawn, in tolerances. Newton's
/// method from the middle of the triangle finds a place of the patch, so never
/// one nearer than the nearest: only past the tolerance is the nearest sought.
fn furthest_off(body: &Body, tolerance: f64, what: &str) -> f64 {
    let Surface::Spline(patch) = body.surface(body.face(face_of(body, 0)).surface) else {
        panic!("{what}: the first face is the patch");
    };
    let cut = body.cut_at(tolerance);
    assert!(cut.uncut.is_empty(), "{what}: left open");
    closed(&cut.triangles).unwrap_or_else(|flaw| panic!("{what}: not closed, {flaw:?}"));
    let mut furthest = 0.0f64;
    for [a, b, c] in on(body, &cut, 0) {
        let start = patch.parameters((a + b + c) / 3.0);
        for one in 0..=PARTS {
            for other in 0..=PARTS - one {
                let [s, t] = [one, other].map(|part| part as f64 / PARTS as f64);
                let at = a * (1.0 - s - t) + b * s + c * t;
                let mut off = patch.point(patch.near(at, start)).distance(at);
                if off > tolerance.max(furthest) {
                    let nearest = patch.nearest(at, f64::INFINITY);
                    let foot = nearest.expect("the nearest place is proven");
                    off = foot.expect("there is a nearest place").distance;
                }
                furthest = furthest.max(off);
            }
        }
    }
    furthest / tolerance
}

/// Those of the bodies drawn past the tolerance, at so many times the view's.
fn past(bodies: impl IntoIterator<Item = (Bent, u64, f64)>) -> Vec<String> {
    let bodies: Vec<_> = bodies.into_iter().collect();
    let lanes = bodies.len().div_ceil(4);
    std::thread::scope(|scope| {
        let lanes: Vec<_> = (bodies.chunks(lanes))
            .map(|lane| {
                scope.spawn(|| {
                    (lane.iter())
                        .filter_map(|&(bent, seed, share)| {
                            let what = format!("{bent:?} {seed}, {share} times the view's");
                            let body = laid(&what, &drawn(bent, seed)?);
                            let off = furthest_off(&body, share * viewed(&body), &what);
                            (off > 1.000_001).then(|| format!("{what}: {off:.3}"))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        (lanes.into_iter())
            .flat_map(|lane| lane.join().expect("every body is measured"))
            .collect()
    })
}

/// Each was drawn further off than the tolerance, up to a third more, its
/// furthest triangle leaning up to 75 degrees from the patch.
#[test]
fn the_bodies_once_drawn_past_the_tolerance_are_drawn_within_it() {
    let failed = [
        (Bent::Smooth, 101, 50.0),
        (Bent::Steep, 80, 50.0),
        (Bent::Steep, 98, 50.0),
        (Bent::Steep, 98, 12.5),
        (Bent::Steep, 101, 50.0),
        (Bent::Steep, 101, 12.5),
        (Bent::Uneven, 44, 50.0),
        (Bent::Uneven, 63, 50.0),
        (Bent::Uneven, 73, 50.0),
        (Bent::Uneven, 101, 200.0),
        (Bent::Uneven, 101, 12.5),
        (Bent::Uneven, 139, 50.0),
        (Bent::Uneven, 149, 50.0),
        (Bent::Uneven, 206, 200.0),
        (Bent::Weighted, 300, 50.0),
        (Bent::Weighted, 327, 50.0),
    ];
    let past = past(failed);
    assert!(past.is_empty(), "in tolerances: {past:#?}");
}

/// Six seeds in a row of each kind, one of which at least was once drawn past
/// it: 101 of the first three, 98 of the steep ones too, 327 of the weighted.
#[test]
fn no_triangle_of_a_patch_drawn_from_a_seed_stands_past_the_tolerance_off_it() {
    let bodies = [
        (Bent::Smooth, 98),
        (Bent::Steep, 98),
        (Bent::Uneven, 98),
        (Bent::Weighted, 324),
    ]
    .into_iter()
    .flat_map(|(bent, first)| (first..first + 6).map(move |seed| (bent, seed)))
    .flat_map(|(bent, seed)| [200.0, 50.0].map(|share| (bent, seed, share)));
    let past = past(bodies);
    assert!(past.is_empty(), "in tolerances: {past:#?}");
}
