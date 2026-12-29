//! A body holding free forms, put together from its listing.
//!
//! Closes #1415 — its last criterion only; the others are answered in
//! `brep/domain/tests/free_form.rs`, `brep/volume/tests/free_form.rs` and
//! `brep/topology/tests/free_form.rs`.
//! - A listed box with bulging faces is verified and keeps its six faces —
//!   `a_listed_body_with_free_form_faces_is_verified_and_keeps_every_face`
//! - two faces on one surface stay two —
//!   `two_faces_listed_on_one_patch_stay_two`
//! - a face none of whose edges lies on its patch is refused —
//!   `a_listed_body_whose_patch_stands_off_its_edges_is_refused`

use glam::DVec3;

use super::super::*;
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, Part, TOP, covering, domed, laid, parted_on_top, rounded, slab, wavy,
};

fn assert_whole(what: &str, listing: &crate::brep::Listing) {
    let body = laid(what, listing);
    assert_eq!(verified(&body), Ok(()), "{what}");
    let numbers: Vec<&[u32]> = body.face_ids().map(|face| body.numbers(face)).collect();
    let expected: Vec<Vec<u32>> = (0..listing.faces.len() as u32)
        .map(|rank| vec![rank])
        .collect();
    assert_eq!(numbers, expected, "{what}: its faces");
    assert_eq!(
        body.edge_ids().count(),
        listing.edges.len(),
        "{what}: its edges"
    );
    for (face, listed) in body.face_ids().zip(&listing.faces) {
        let lying = body.surface(body.face(face).surface);
        if matches!(listed.surface, Surface::Spline(_)) {
            assert_eq!(*lying, listed.surface, "{what}: the patch it was listed on");
        }
    }
    let again = laid(what, &body.listing());
    assert_eq!(
        again.face_ids().count(),
        listing.faces.len(),
        "{what}, again"
    );
}

#[test]
fn a_listed_body_with_free_form_faces_is_verified_and_keeps_every_face() {
    for chart in Chart::every() {
        let bulging = slab(Cover::Bulging, Part::Whole, &chart, DVec3::ZERO);
        assert_eq!(bulging.faces.len(), 6);
        for (what, listing) in [
            ("bulging", bulging),
            (
                "cut short",
                slab(Cover::Bulging, Part::Short, &chart, DVec3::ZERO),
            ),
            (
                "cut past",
                slab(Cover::Flat, Part::Past, &chart, DVec3::ZERO),
            ),
            ("domed", domed(&chart, DVec3::ZERO)),
            ("rounded", rounded(Some(&chart), false, DVec3::ZERO)),
            (
                "rounded, its arcs written",
                rounded(Some(&chart), true, DVec3::ZERO),
            ),
            ("wavy", wavy(&chart, DVec3::ZERO)),
        ] {
            assert_whole(&format!("{what}, {chart:?}"), &listing);
        }
    }
    assert_whole(
        "a round wall whose arcs are written",
        &rounded(None, true, DVec3::ZERO),
    );
}

/// They face the same way across one edge, as the two halves of a wall a seam
/// parts do, which are made one: these are two in the file.
#[test]
fn two_faces_listed_on_one_patch_stay_two() {
    for chart in Chart::every() {
        let listing = parted_on_top(&chart);
        assert_eq!(listing.faces.len(), 7);
        assert_eq!(listing.faces[0].surface, listing.faces[1].surface);
        assert_whole(&format!("{chart:?}"), &listing);
    }
}

#[test]
fn a_listed_body_whose_patch_stands_off_its_edges_is_refused() {
    let chart = Chart::plain();
    let mut listing = slab(Cover::Bulging, Part::Whole, &chart, DVec3::ZERO);
    listing.faces[TOP].surface = covering(Cover::Bulging, 10.01, 1.0, &chart, DVec3::ZERO);
    let laid = crate::brep::Body::listed(&listing, 0.0);
    assert!(laid.is_err(), "it is laid all the same");
}
