//! A curve passing a hair through a surface crosses it twice, unless a surface
//! the curve lies on was decided to touch the other there: its two crossings
//! can stand thousands of tolerances apart, and taken for one touch they merge
//! two corners into one (#853, part of #755).
//!
//! In 352000000002599 the curve a post and a bore meet along passes 1.4e-8
//! through a face's plane of the box the post is added to, its two crossings
//! 2.4e-4 either side: taken for a touch, the conics that plane cuts the two
//! walls along lost their corners there, and the step was declined. In
//! 86751972222643, pinned in `random_walls_at_any_angle.rs`, the curve a post
//! and a bore a hair wider meet along passes 3.7e-9 inside a third bore, its
//! crossings 1.6e-4 apart. In 352000000000339's shrunk case the curve two bars
//! meet along passes 7e-8 inside a bore, its crossings 8.5e-3 apart, and two
//! triangles crossed at the merged corner.
//!
//! A circle against a cylinder or a cone of parallel axis is held to the same
//! rule. In 354000000000088's shrunk case the rim two cones of a turned solid
//! share passes 3e-7 into a bore of radius 45, its crossings 3.7e-3 either
//! side: taken for one touch, it stood 8e-7 and 8e-6 off the curves the bore
//! meets the two cones along, faces were left open and the step was declined.
//!
//! Two seeds hold on `main` and were declined by the first half of the fix
//! alone, the two crossings kept apart. The stretch of a curve between two
//! such crossings stands within the tolerance of a third wall and is read on
//! it as an arc of its own (decision 6), and it bends off its chord by more
//! than the tolerance. In 352000000004120, as drawn, it is a stretch of the
//! curve two walls meet along, one of them an elliptic post and the third
//! wall a bore of its half-width leaning 1e-4° beside it. In 533310728's
//! shrunk case it is a stretch of a rim, read on a cylinder whose axis leans
//! 1.7e-9 off square to the rim's, just past what is taken for square.
//!
//! A rim passing into a post of parallel axis by less than the tolerance,
//! 1.6e-8 there, crosses it twice too, and the body that makes has to be
//! drawn. A frustum's rim passing 1e-9 to 1e-8 inside the post and the curve
//! the frustum and the post meet along bound a hole of two edges in the
//! post's wall, no more than 2.7e-4 long and 2.2e-7 wide. With a sample in
//! the middle of the one and none on the other, the hole touches itself and
//! the wall is left uncut. The rim touching the post, 1e-10 inside it and
//! more than the tolerance inside it are held beside that. That the two edges
//! are sampled alike is held in
//! `crates/solid/src/brep/tessellation/tests/cones.rs`.
//!
//! The crossings themselves are held beside their code, in
//! `crates/solid/src/brep/relation/tests/crossing/scan.rs` and, for a circle,
//! `crates/solid/src/brep/relation/tests/crossing/circle.rs`; how a third wall
//! sees the stretch between them, in
//! `crates/solid/src/brep/domain/tests/beside.rs`; and how the arcs leaving
//! such a corner a hair apart are ordered, in
//! `crates/solid/src/brep/overlay/tests/graph.rs`.
//!
//! Closes #853.
//! - The shrunk case of 352000000000339 holds on the exact kernel; its ignore
//!   is lifted — no test: in this file; held by
//!   `seed_352000000000339_shrunk_an_elliptic_bar_joined_to_a_round_one_leaning_80_degrees_then_cut_by_a_round_one_at_30_degrees_keeps_every_rule`,
//!   in `crates/solid/tests/no_two_faces_fold_through_each_other_at_a_vertex_where_three_walls_meet.rs`
//! - No draw regresses against `main`, seed by seed, in the walls sets 352,
//!   353, 354 and the turned set; the measurement is recorded in
//!   `docs/archive/exact-kernel-failures.md` — no test: a campaign
//!   measurement, the walls sets 352000000000000, 353000000000000 and
//!   354000000000000 and the turned set run on `main` and on the branch and
//!   compared seed by seed, recorded in a document

#[allow(dead_code, unused_imports)]
mod random_solids;

use random_solids::{
    Application, Axis, Case, Exact, Leaf, Outline, Plane, Section, Step, held_to_arithmetic,
};

/// A box 8 long along X, a post of radius 2 along it standing 3.4e-6 under
/// its top and its bottom, and a bore of radius 1 at 75° about Y through both
/// (seed 352000000002599, shrunk).
fn a_box_with_a_post_added_then_bored_at_75_degrees() -> Case {
    Case::new(
        Leaf::prism(
            Plane::yz(-4.0),
            Outline::rectangle([-5.0, -4.0], [5.0, 0.0]),
            8.0,
        ),
        vec![
            Step::add(Leaf::prism(
                Plane::tilted(
                    [-19.41640786499844, 0.0, -2.000003388802464],
                    [0.0, 89.99999, 0.0],
                ),
                Outline::circle([0.0, 0.0], 2.0),
                39.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-22.273322027533823, 0.0, -7.025336142940047],
                    [0.0, 75.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 1.0),
                39.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000002599_shrunk_a_box_with_a_post_added_then_bored_at_75_degrees_keeps_every_rule() {
    random_solids::holds_exactly(&a_box_with_a_post_added_then_bored_at_75_degrees());
}

#[test]
fn seed_352000000002599_shrunk_a_box_with_a_post_added_then_bored_at_75_degrees_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &a_box_with_a_post_added_then_bored_at_75_degrees(),
    );
}

/// A solid turned from two cones sharing the rim at x = 15, cut by a round
/// bar of radius 45.00001 across its axis whose lowest ruling passes 3e-7
/// under that rim (seed 354000000000088, shrunk).
fn a_turn_of_two_cones_bored_a_hair_under_the_rim_they_share() -> Case {
    Case::new(
        Leaf::turned(
            Plane::xz(-60.0),
            Axis::first(30.0),
            Section::bands(-90.0, &[[210.0, 0.0, 90.0]]).sloping_to(&[[0.0, 0.0]]),
            360.0,
        ),
        vec![
            Step::cut(Leaf::turned(
                Plane::xz(-60.0),
                Axis::first(30.0),
                Section::bands(-390.0, &[[810.0, 0.0, 60.0]]).sloping_to(&[[0.0, 30.0]]),
                360.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-390.0, -60.0, 30.0], [0.0, 90.0, 0.0]),
                Outline::circle([0.0, 90.0000097], 45.00001),
                810.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000000088_shrunk_a_turn_of_two_cones_bored_a_hair_under_the_rim_they_share_keeps_every_rule()
 {
    random_solids::holds_exactly(&a_turn_of_two_cones_bored_a_hair_under_the_rim_they_share());
}

#[test]
fn seed_354000000000088_shrunk_a_turn_of_two_cones_bored_a_hair_under_the_rim_they_share_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &a_turn_of_two_cones_bored_a_hair_under_the_rim_they_share(),
    );
}

/// A round bar turned about an axis leaning 1e-7, joined to a block and to a
/// turn about the axis square to it (seed 533310728, shrunk).
fn a_bar_leaning_a_hair_joined_to_a_block_and_to_a_turn_across_it() -> Case {
    Case::new(
        Leaf::turned(
            Plane::xy(0.0),
            Axis::first(0.0).leaning(1e-7),
            Section::bands(150.0, &[[90.0, 0.0, 75.0]]),
            360.0,
        ),
        vec![
            Step::add(Leaf::prism(
                Plane::xy(-60.0),
                Outline::rectangle([-30.0, 150.0], [225.0, 300.0]),
                105.0,
            )),
            Step::add(Leaf::turned(
                Plane::xy(0.0),
                Axis::second(0.0),
                Section::bands(30.0, &[[120.0, -240.0, 0.0]]),
                360.0,
            )),
        ],
    )
}

#[test]
fn seed_533310728_shrunk_a_bar_leaning_a_hair_joined_to_a_block_and_to_a_turn_across_it_keeps_every_rule()
 {
    random_solids::holds_exactly(&a_bar_leaning_a_hair_joined_to_a_block_and_to_a_turn_across_it());
}

#[test]
fn seed_533310728_shrunk_a_bar_leaning_a_hair_joined_to_a_block_and_to_a_turn_across_it_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &a_bar_leaning_a_hair_joined_to_a_block_and_to_a_turn_across_it(),
    );
}

/// An elliptic post joined to an elliptic bar at 57°, cut by a bore of the
/// post's half-width leaning 1e-4° off its axis, then by a small one at 19°.
fn an_elliptic_post_with_a_bar_bored_along_itself_then_at_19_degrees() -> Case {
    Case::drawn_walls_at_any_angle(352000000004120)
}

#[test]
fn seed_352000000004120_an_elliptic_post_with_a_bar_bored_along_itself_then_at_19_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &an_elliptic_post_with_a_bar_bored_along_itself_then_at_19_degrees(),
    );
}

#[test]
fn seed_352000000004120_an_elliptic_post_with_a_bar_bored_along_itself_then_at_19_degrees_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &an_elliptic_post_with_a_bar_bored_along_itself_then_at_19_degrees(),
    );
}

/// A frustum of radius 2 at its cap z = -6 narrowing to 1 at z = 16, joined
/// by a post of radius 1.5 of parallel axis whose wall the cap's rim passes
/// `inside` into.
fn a_frustum_joined_by_a_post_its_rim_passes_into(inside: f64) -> Case {
    Case::new(
        Leaf::turned(
            Plane::yz(-2.0),
            Axis::second(0.0),
            Section::bands(-6.0, &[[22.0, 0.0, 2.0]]).sloping_to(&[[0.0, 1.0]]),
            360.0,
        ),
        vec![Step::add(Leaf::prism(
            Plane::tilted([-2.0, 0.0, -8.0], [0.0, 0.0, 0.0]),
            Outline::circle([0.0, -3.5 + inside], 1.5),
            22.0,
        ))],
    )
}

/// What each kernel breaks or declines with the rim passing each of `inside`
/// into the post, a line for each.
fn broken_or_declined(inside: &[f64]) -> Vec<String> {
    let mut told = Vec::new();
    for inside in inside {
        let case = a_frustum_joined_by_a_post_its_rim_passes_into(*inside);
        for (kernel, answer) in [
            ("the exact kernel", held_to_arithmetic(&case, &Exact)),
            (
                "the application's body",
                held_to_arithmetic(&case, &Application),
            ),
        ] {
            match answer {
                Ok(measured)
                    if measured.held > 0
                        && (measured.declined, measured.thin, measured.bowed) == (0, 0, 0) => {}
                Ok(measured) => told.push(format!(
                    "{inside:e} inside, {kernel}: no answer, {measured:?}"
                )),
                Err(flaw) => told.push(format!("{inside:e} inside, {kernel}: {flaw:?}")),
            }
        }
    }
    told
}

#[test]
fn a_frustum_s_rim_passing_into_a_post_by_less_than_the_tolerance_keeps_every_rule_on_both_kernels()
{
    let told = broken_or_declined(&[1e-9, 3e-9, 1e-8]);
    assert!(told.is_empty(), "{}", told.join("\n"));
}

#[test]
fn a_frustum_s_rim_touching_a_post_or_passing_into_it_by_a_hundredth_of_the_tolerance_or_by_more_than_all_of_it_keeps_every_rule_on_both_kernels()
 {
    let told = broken_or_declined(&[0.0, 1e-10, 2e-8, 1e-7, 1e-6]);
    assert!(told.is_empty(), "{}", told.join("\n"));
}
