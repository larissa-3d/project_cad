//! A cone's wall two of whose edges pass within about a tolerance of each
//! other, where the kernel left no vertex, is cut into triangles (#872, part
//! of #497): one shrunk case, on both kernels. The sort it comes from is in
//! `a_cone_s_cap_beside_an_elliptic_shaft_or_a_leaning_hole_is_cut.rs`.
//!
//! Closes #872.
//! - 354000000013724's shrunk case holds on both kernels; its ignore is
//!   lifted —
//!   `seed_354000000013724_a_box_a_leaning_cone_and_a_post_whose_wall_runs_1e_8_inside_its_side_keep_every_rule`,
//!   `seed_354000000013724_the_same_box_cone_and_post_keep_every_rule_through_the_application_s_body`
//! - No draw regresses against `main`, seed by seed, in the walls sets 352,
//!   353, 354 and the turned set; recorded in
//!   `docs/archive/exact-kernel-failures.md`, with what the five unread seeds
//!   turned out to be — no test: a campaign measurement and a document; the
//!   walls sets 352000000000000, 353000000000000 and 354000000000000 on both
//!   kernels and the turned set, run on `main` and on the branch and compared
//!   seed by seed
//!
//! What leaves the wall uncut is a pair of samples: the conic the box's side
//! cuts on the cone and the cone's meet with the post touch on one angle of
//! the cone's grid, and their samples there stand 1.64e-8 apart, 1.17 of the
//! kernel's tolerance. As two places, the meet's stands past the conic's
//! along the cone, and the chords either side of that angle cross.

// The drawing, the promise and the checks are the campaigns'; this file
// only builds cases and holds them.
#[allow(dead_code, unused_imports)]
mod random_solids;

use random_solids::{Axis, Case, Leaf, Outline, Plane, Section, Step};

/// A box from x -4 to 0, y -2 to 2 and z -1 to 5, a cone added through it
/// whose axis, in the plane x -2, leans 35° off Z towards Y, and a round post
/// of radius 1.5 along Z added beside it, whose wall runs 1e-8 inside the
/// box's side at y -2 (seed 354000000013724, shrunk).
fn a_box_a_leaning_cone_and_a_post_whose_wall_runs_1e_8_inside_its_side() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xy(-1.0),
            Outline::rectangle([-4.0, -2.0], [0.0, 2.0]),
            6.0,
        ),
        vec![
            Step::add(Leaf::turned(
                Plane::yz(-2.0),
                Axis::second(0.0).leaning(-35.0),
                Section::bands(-6.0, &[[22.0, 0.0, 2.0]]).sloping_to(&[[0.0, 1.0]]),
                360.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-2.0, 0.0, -8.0], [0.0, 0.0, 0.0]),
                Outline::circle([-0.0, -3.49999999], 1.5),
                22.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000013724_a_box_a_leaning_cone_and_a_post_whose_wall_runs_1e_8_inside_its_side_keep_every_rule()
 {
    random_solids::holds_exactly(
        &a_box_a_leaning_cone_and_a_post_whose_wall_runs_1e_8_inside_its_side(),
    );
}

#[test]
fn seed_354000000013724_the_same_box_cone_and_post_keep_every_rule_through_the_application_s_body()
{
    random_solids::holds_through_the_application(
        &a_box_a_leaning_cone_and_a_post_whose_wall_runs_1e_8_inside_its_side(),
    );
}
