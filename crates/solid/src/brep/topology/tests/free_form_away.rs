//! What a trimmed patch reaches and costs to lay far from the origin, where a
//! billionth of a millimetre is no tolerance to read its edges at.
//!
//! Closes #1415 — found in review of its third criterion, whose transcription
//! is in `brep/topology/tests/free_form.rs`.
//! - A body with a trimmed patch is laid as fast 3 m and 500 m from the origin
//!   as beside it —
//!   `a_trimmed_patch_is_laid_as_fast_far_from_the_origin_as_beside_it`
//! - the tolerance follows the trimmed face and not the patch it was cut from,
//!   far away and where the edges stand off the patch within that tolerance —
//!   `the_scale_of_a_trimmed_patch_far_away_is_taken_against_what_is_left_of_it`
//!   and
//!   `the_scale_of_a_patch_its_edges_stand_a_hair_off_is_taken_against_what_is_left_of_it`

use std::time::{Duration, Instant};

use glam::{DVec2, DVec3};

use super::free_form::bodies::{
    Chart, Cover, FLOOR, Part, TOP, covering, laid, on_the_cut, rise, slab,
};
use super::free_form::summit;

/// How much longer a body may take to lay far away than at the origin: they
/// are to take the same, and one took a hundred times the other.
const TIMES: u32 = 20;

fn took(origin: DVec3) -> Duration {
    let listing = slab(Cover::Bulging, Part::Short, &Chart::plain(), origin);
    let start = Instant::now();
    laid(&format!("about {origin}"), &listing);
    start.elapsed()
}

#[test]
fn a_trimmed_patch_is_laid_as_fast_far_from_the_origin_as_beside_it() {
    let near = (0..5).map(|_| took(DVec3::ZERO)).min().expect("it is laid");
    let mut slow = Vec::new();
    for far in [3e3, 5e5] {
        for way in [DVec3::X, DVec3::Z, DVec3::new(1.0, -1.0, 1.0)] {
            let quickest = (0..3).map(|_| took(way * far)).min().expect("it is laid");
            if quickest > near * TIMES {
                slow.push(format!("{far} along {way}: {quickest:?}, {near:?} at it"));
            }
        }
    }
    assert!(slow.is_empty(), "{}", slow.join("\n"));
}

/// What is left short of the cut climbs to it, and the summit of the patch is
/// past it: the one as high as the cut, the other 1.25.
fn high() -> f64 {
    let high = summit(|t| rise(on_the_cut(t)));
    assert!(high < 1.249, "{high}");
    high
}

#[test]
fn the_scale_of_a_trimmed_patch_far_away_is_taken_against_what_is_left_of_it() {
    let mut wide = Vec::new();
    for (up, end) in [(1.0, 10.0 + high()), (-1.0, high())] {
        for far in [3e3, 5e5] {
            for beside in [[1.0, 0.0], [0.0, 1.0], [-1.0, 1.0]] {
                // Higher than it is wide of the origin, to reach as far as it
                // bulges.
                let height = far + 100.0;
                let origin = (DVec2::from(beside) * far).extend(up * height);
                let what = format!("about {origin}");
                let listing = slab(Cover::Bulging, Part::Short, &Chart::plain(), origin);
                let body = laid(&what, &listing);
                for (read, found) in [("reach", body.reach()), ("scale", body.scale().reach())] {
                    let over = found - (height + end);
                    if over.abs() > body.scale().eps() {
                        wide.push(format!("{what}: its {read} is {over} over"));
                    }
                }
            }
        }
    }
    assert!(wide.is_empty(), "{}", wide.join("\n"));
}

/// The two patches are lifted ten billionths of a millimetre off their edges:
/// a tenth of the tolerance of a body reaching 100, and ten times that of one
/// not measured yet.
#[test]
fn the_scale_of_a_patch_its_edges_stand_a_hair_off_is_taken_against_what_is_left_of_it() {
    let origin = DVec3::Z * 100.0;
    let chart = Chart::plain();
    let mut listing = slab(Cover::Bulging, Part::Short, &chart, origin);
    listing.faces[TOP].surface = covering(Cover::Bulging, 10.0 + 1e-8, 1.0, &chart, origin);
    listing.faces[FLOOR].surface = covering(Cover::Bulging, 1e-8, -1.0, &chart, origin);
    let body = laid("lifted", &listing);
    let reach = 110.0 + high();
    let found = [body.reach(), body.scale().reach()];
    assert!(
        found
            .iter()
            .all(|found| (found - reach).abs() <= body.scale().eps()),
        "its reach and its scale's are {found:?}, not {reach}"
    );
}
