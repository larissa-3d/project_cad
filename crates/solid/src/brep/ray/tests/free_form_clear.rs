//! How far a line from a place of a body holding a free form is said to be
//! clear, held to where it first meets the body: sooner, or nothing said,
//! where the kernel is in doubt, and never later. The criteria of #1432 are
//! transcribed in `free_form.rs`.

use glam::DVec3;

use super::free_form::{bulging, crossed_by_parabolas};
use crate::brep::topology::Body;
use crate::brep::topology::tests::free_form::bodies::comb::{MIDDLE, combed, parabolas};
use crate::brep::topology::tests::free_form::bodies::told;
use crate::brep::topology::tests::free_form::bodies::{Chart, face_of, laid};
use crate::soundness::Random;

const ROOM: f64 = 1e-3;

/// The rank in the post's listing of the side the wave runs from.
const NEAR_SIDE: usize = 3;

fn clear(body: &Body, rank: usize, [from, along]: [DVec3; 2]) -> Option<f64> {
    let rays = body.rays(body.scale().eps());
    rays.clear_from(face_of(body, rank), from, along, ROOM)
}

/// The line stays on one side of the wall, touching crests of it or passing a
/// hair from them, before it goes through.
#[test]
fn a_line_touching_a_wavy_wall_is_never_said_clear_past_the_first_crest_it_touches() {
    for chart in Chart::every() {
        let post = laid("the post", &combed(&parabolas(10), &chart, DVec3::ZERO));
        for hair in [
            0.0, 1e-12, -1e-12, 1e-9, -1e-9, 1e-7, -1e-7, 1e-5, -1e-5, 1e-3, -1e-3,
        ] {
            let off = hair - 1.0;
            let first = if hair == 0.0 {
                // The crest of the second piece, which runs from 2 to 4.
                3.0
            } else {
                crossed_by_parabolas(10, off)[1] - 5.0
            };
            let from = DVec3::new(MIDDLE + off, 0.0, 4.0);
            let found = clear(&post, NEAR_SIDE, [from, DVec3::Y]);
            assert!(
                found.is_none_or(|clear| clear <= first + 1e-6),
                "{chart:?}, {hair} past the crests: clear for {found:?}, not past {first}"
            );
            if hair.abs() > 1e-4 {
                let found = found.expect("a line that touches nothing is told");
                assert!((found - first).abs() < 1e-6, "{chart:?}, {hair}: {found}");
            }
        }
    }
}

#[test]
fn a_line_across_a_bulging_box_is_said_clear_up_to_the_place_it_leaves_by_or_not_that_far() {
    let mut random = Random::seeded(1432);
    for chart in Chart::every() {
        let slab = laid("the bulging box", &bulging(&chart, DVec3::ZERO));
        let mut told_so = 0;
        for _ in 0..200 {
            // From the side at `y = 0`, the first flat one, across the matter.
            let from = DVec3::new(random.between(1.0, 29.0), 0.0, random.between(0.5, 9.5));
            let to = DVec3::new(random.between(-9.0, 39.0), 20.0, random.between(-4.0, 14.0));
            let along = (to - from).normalize();
            let (mut inside, mut past) = (0.01, 80.0);
            // The box is convex along a line but for its bulges, no steeper
            // than a quarter, which such a line leaves once.
            for _ in 0..60 {
                let middle = (inside + past) / 2.0;
                if told::bulging(from + along * middle) < 0.0 {
                    inside = middle;
                } else {
                    past = middle;
                }
            }
            let found = clear(&slab, 2, [from, along]);
            assert!(
                found.is_none_or(|clear| clear <= inside + 1e-6),
                "{chart:?}, from {from} along {along}: clear for {found:?}, not past {inside}"
            );
            told_so += usize::from(found.is_some_and(|clear| (clear - inside).abs() < 1e-6));
        }
        assert!(told_so >= 190, "{chart:?}: {told_so} lines told to the end");
    }
}
