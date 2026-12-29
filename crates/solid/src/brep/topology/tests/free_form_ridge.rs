//! Where a face goes furthest at a ridge along a knot line, each side of which
//! only climbs to it.
//!
//! Closes #1415 — found in review of its third criterion, whose transcription
//! is in `brep/topology/tests/free_form.rs`.
//! - The box, the reach and the furthest point of a face whose top is a ridge
//!   along a knot, too blunt to be a crease, are those of the ridge —
//!   `a_blunt_ridge_along_a_knot_is_as_high_as_it_stands_whichever_way_it_is_read`

use glam::DVec3;

use super::free_form::bodies::{CREST, LONG, TOP, face_of, laid, ridged};

/// How short of what it bounds a box may be: a hair, and what rounding adds
/// two metres up.
const CLOSE: f64 = 2e-9;

/// The body stands 2 m up, so that its reach is that of its ridge.
#[test]
fn a_blunt_ridge_along_a_knot_is_as_high_as_it_stands_whichever_way_it_is_read() {
    let origin = DVec3::Z * 2000.0;
    let mut short = Vec::new();
    for across in [false, true] {
        for slope in [4.5e-7, 5e-8, 1e-8] {
            let what = format!("climbing by {slope}, across: {across}");
            let body = laid(&what, &ridged(slope, across, origin));
            let high = origin.z + CREST + slope * LONG / 2.0;
            let (_, top) = body.bounds().expect("a body has a box");
            let furthest = (body.bulges(face_of(&body, TOP), DVec3::Z).iter())
                .fold(f64::NEG_INFINITY, |most, point| most.max(point.z));
            for (read, found) in [
                ("box", top.z),
                ("reach", body.reach()),
                ("scale", body.scale().reach()),
                ("bulge", furthest),
            ] {
                if (found - high).abs() > CLOSE {
                    short.push(format!("{what}: its {read} is {} off", found - high));
                }
            }
        }
    }
    assert!(short.is_empty(), "{}", short.join("\n"));
}
