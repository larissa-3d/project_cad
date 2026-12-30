//! A patch bounded by arcs, bent both ways or one, beside a cylinder and
//! planes, beside a ball, beside a ring, and beside another patch: drawn
//! closed, each face within the tolerance of the round it is. The criteria of
//! #1432 are transcribed in `free_form.rs`.

use glam::{DVec2, DVec3};

use super::free_form::{first_cut, on, viewed};
use crate::brep::topology::tests::free_form::bodies::post::{
    BALL, FILLET, Patched, SHAFT, post, volume,
};
use crate::brep::topology::tests::free_form::bodies::{Chart, laid};
use crate::soundness::enclosed;

/// How far a place stands off the fillet, the shaft or the ball.
fn off(rank: usize, at: DVec3) -> f64 {
    let around = at.truncate().length();
    match rank {
        FILLET => (DVec2::new(around - 10.0, at.z - 7.0).length() - 4.0).abs(),
        SHAFT => (around - 6.0).abs(),
        _ => ((at - DVec3::Z * 15.0).length() - 6.0).abs(),
    }
}

fn is_drawn(patched: Patched) {
    for chart in Chart::every() {
        for origin in [DVec3::ZERO, DVec3::new(2000.0, -1000.0, 2700.0)] {
            let what = format!("{patched:?}, {chart:?}, at {origin}");
            let body = laid(&what, &post(patched, &chart, origin));
            for share in [25.0, 1.0] {
                let tolerance = share * viewed(&body);
                let what = format!("{what}, within {tolerance}");
                let cut = first_cut(&body, tolerance, &what);
                for rank in [FILLET, SHAFT, BALL] {
                    let mut furthest = 0.0f64;
                    for [a, b, c] in on(&body, &cut, rank) {
                        for one in 0..=6 {
                            for other in 0..=6 - one {
                                let [s, t] = [one, other].map(|part| f64::from(part) / 6.0);
                                let at = a * (1.0 - s - t) + b * s + c * t;
                                furthest = furthest.max(off(rank, at - origin));
                            }
                        }
                    }
                    assert!(
                        furthest > 0.0 && furthest <= tolerance * 1.000_001,
                        "{what}: face {rank} is drawn {furthest} off"
                    );
                }
                // The three rounds cover under 500 square millimetres, and the
                // plate's under 70.
                let gap = enclosed(&cut.triangles) - volume();
                assert!(
                    gap.abs() <= 570.0 * tolerance,
                    "{what}: {gap} of volume off"
                );
            }
        }
    }
}

#[test]
fn a_fillet_patch_bounded_by_arcs_is_drawn_beside_a_cylinder_and_planes() {
    is_drawn(Patched {
        fillet: true,
        shaft: false,
    });
}

#[test]
fn a_patch_is_drawn_between_a_ball_and_a_ring_it_meets_along_arcs() {
    is_drawn(Patched {
        fillet: false,
        shaft: true,
    });
}

#[test]
fn two_patches_sharing_an_arc_are_drawn_closed_along_it() {
    is_drawn(Patched {
        fillet: true,
        shaft: true,
    });
}
