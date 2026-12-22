//! The samples of two edges passing within twice the kernel's tolerance of
//! each other, with no vertex between them, are made one place when a body is
//! cut again with its touches joined (#872), and samples holding no such pair
//! are left as they were: held on two holes of a block, their walls a hair
//! apart along the ray from the one axis to the other, so that the rims of
//! each end of the block pass that hair apart at one sample of each.

use glam::DVec3;

use super::super::super::tests::fixtures::{self, HEIGHT, HOLE_RADIUS};
use super::super::Samples;
use crate::brep::curve::Curve;
use crate::brep::topology::{Body, EdgeId};

const TOLERANCES: [f64; 3] = [1e-3, 0.02, 0.5];

/// The block with two holes whose walls stand `share` of the kernel's
/// tolerance apart.
fn holes_apart_by(share: f64) -> Body {
    let eps = fixtures::block().scale().eps();
    let way = DVec3::X * (HOLE_RADIUS + share * eps / 2.0);
    let body = fixtures::block_with_holes_at(&[-way, way]);
    assert_eq!(
        body.scale().eps(),
        eps,
        "the holes change the block's tolerance, so they do not stand that far apart"
    );
    body
}

/// The rims the two holes have at `height`.
fn rims_at(body: &Body, height: f64) -> [EdgeId; 2] {
    let rims: Vec<EdgeId> = body
        .edge_ids()
        .filter(|&edge| match body.curve(body.edge(edge).curve) {
            Curve::Circle(circle) => circle.center.z == height,
            _ => false,
        })
        .collect();
    rims.try_into().expect("each hole has one rim at a height")
}

/// The samples of `one` and of `other` standing within `near` of each other.
fn pairs_within(samples: &Samples, [one, other]: [EdgeId; 2], near: f64) -> Vec<[usize; 2]> {
    let mut pairs = Vec::new();
    for &here in samples.edge(one) {
        for &there in samples.edge(other) {
            if samples.point(here).distance(samples.point(there)) <= near {
                pairs.push([here, there]);
            }
        }
    }
    pairs
}

#[test]
fn two_rims_passing_a_tolerance_or_so_apart_are_given_one_sample_where_they_pass_and_keep_every_other()
 {
    for share in [1.2, 1.9] {
        let body = holes_apart_by(share);
        let eps = body.scale().eps();
        for tolerance in TOLERANCES {
            let what = format!("rims {share} tolerances apart, cut within {tolerance}");
            let apart = Samples::of(&body, tolerance);
            let mut samples = apart.clone();

            assert!(samples.join_touches(eps), "{what}: none is joined");

            for height in [0.0, HEIGHT] {
                let rims = rims_at(&body, height);
                let [[here, there]] = pairs_within(&apart, rims, 2.0 * eps)[..] else {
                    panic!("{what}: the rims at {height} do not pass each other at one sample");
                };
                assert_ne!(here, there, "{what}: one sample before any is joined");
                let [[kept, same]] = pairs_within(&samples, rims, 2.0 * eps)[..] else {
                    panic!("{what}: the rims at {height} no longer pass at one sample");
                };
                assert_eq!(kept, same, "{what}: two samples still, at {height}");
                assert!(
                    [here, there].contains(&kept),
                    "{what}: the place shared at {height} is neither of the two"
                );
                for (rim, own) in rims.into_iter().zip([here, there]) {
                    let expected: Vec<usize> = apart
                        .edge(rim)
                        .iter()
                        .map(|&id| if id == own { kept } else { id })
                        .collect();
                    assert_eq!(
                        samples.edge(rim),
                        expected,
                        "{what}: the samples of a rim at {height}"
                    );
                }
            }
            assert_eq!(samples.points, apart.points, "{what}: a sample is moved");
            assert!(
                !samples.join_touches(eps),
                "{what}: some are joined a second time"
            );
        }
    }
}

#[test]
fn samples_no_two_of_which_stand_within_twice_the_tolerance_are_left_as_they_were() {
    for (what, body) in [
        ("the block", fixtures::block()),
        ("the stock", fixtures::stock()),
        ("the block bored through", fixtures::block_with_a_hole()),
        ("two holes 2.1 tolerances apart", holes_apart_by(2.1)),
    ] {
        for tolerance in TOLERANCES {
            let apart = Samples::of(&body, tolerance);
            let mut samples = apart.clone();

            assert!(
                !samples.join_touches(body.scale().eps()),
                "{what}, cut within {tolerance}: some are joined"
            );

            assert_eq!(
                samples.points, apart.points,
                "{what}, cut within {tolerance}: the samples"
            );
            assert_eq!(
                samples.edges, apart.edges,
                "{what}, cut within {tolerance}: the edges' runs"
            );
        }
    }
}
