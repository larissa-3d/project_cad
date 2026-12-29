//! What is made of a body one face of which has no area anybody can tell.
//!
//! Closes #1415 — found in review of its second criterion, whose transcription
//! is in `brep/volume/tests/free_form.rs`.
//! - A body is not listed as sound where the area of a face, which says which
//!   way round it its loops run, cannot be told —
//!   `a_body_the_area_of_whose_face_cannot_be_told_is_declined_as_unproven`

use glam::{DVec2, DVec3};

use crate::brep::listing::Listing;
use crate::brep::topology::tests::free_form::bodies::{Chart, Draft, Weighted, face_of, laid};
use crate::brep::{Declined, Unlaid};

/// A post of 10 whose first face is a wall bulging from one corner to the next,
/// its last pole weighing `weight`: at a hundred million all but the very start
/// of it stands at that pole, and no quadrature settles over it.
fn post(weight: f64, outward: bool) -> Listing {
    let wave = |z: f64| Weighted {
        degree: 3,
        poles: [
            (30.0, 0.0, 1.0),
            (36.0, 6.0, 1.0),
            (36.0, 14.0, 1.0),
            (30.0, 20.0, weight),
        ]
        .map(|(x, y, weight)| (DVec3::new(x, y, z) * weight).extend(weight))
        .to_vec(),
        knots: vec![(0.0, 4), (1.0, 4)],
    };
    let ring = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]].map(DVec2::from);
    let corners: Vec<DVec3> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at.extend(z)))
        .collect();
    let mut draft = Draft::of(&corners);
    draft.curve([1, 2], wave(0.0).curve(DVec3::ZERO), [0.0, 1.0]);
    draft.curve([5, 6], wave(10.0).curve(DVec3::ZERO), [0.0, 1.0]);
    let wall = Chart::plain().swept(&wave(0.0), DVec3::Z * 10.0, DVec3::ZERO);
    draft.face(wall, outward, &[1, 2, 6, 5]);
    draft.flat(&[3, 2, 1, 0]);
    draft.flat(&[4, 5, 6, 7]);
    draft.flat(&[0, 1, 5, 4]);
    draft.flat(&[2, 3, 7, 6]);
    draft.flat(&[3, 0, 4, 7]);
    draft.listing()
}

/// Turned over or not, a face of no area told is no reason to name it, and none
/// to let the body through; one whose area is told is named where it is turned.
#[test]
fn a_body_the_area_of_whose_face_cannot_be_told_is_declined_as_unproven() {
    for weight in [1.0, 1e4, 1e8] {
        for outward in [true, false] {
            let listing = post(weight, outward);
            let body = laid("a post", &listing);
            let area = body.area(face_of(&body, 0));
            let listed = crate::Body::listed(&listing, 0.0).map(|_| ());
            let what = format!("its last pole weighing {weight}, outward: {outward}, {area} mm²");
            if area.is_nan() {
                let unproven = Err(Unlaid::Declined(Declined::Unproven));
                assert_eq!(listed, unproven, "{what}");
            } else {
                let turned = matches!(listed, Err(Unlaid::TurnedOver { .. }));
                assert_eq!(turned, !outward, "{what}: {listed:?}");
            }
        }
    }
}
