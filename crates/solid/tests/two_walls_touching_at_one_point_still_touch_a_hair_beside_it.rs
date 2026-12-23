//! Two walls decided to touch at one point touch nowhere else, and a curve on
//! one of them that comes within the tolerance of the other touches it, wherever
//! that is; and a stretch of the curve a cone meets a wall along is read on a
//! third wall as the stretches of the other pairs are (#1301, part of #1261).
//!
//! Since #853 a curve that passes a hair through a surface crosses it twice,
//! unless the two surfaces it lies on were decided to touch there. Two draws
//! the kernel built before it were refused since.
//!
//! In 353000000015059, shrunk, a post of radius 3.5 is cut by a cone and then
//! bored by a hole of the same radius leaning 45 degrees, the two cylinders
//! overlapping by 1e-8. They are decided to touch at one point. The curve one
//! of them meets the cone along passes 6.6e-7 from that point and 1e-8 inside
//! the other cylinder: further than the tolerance from the point, it was read
//! as crossing twice a loop that was decided not to exist, and the body did
//! not verify. The same two cylinders overlapping by 1e-5 cross for real in a
//! small loop, and are built today: that is held beside it, so that a touch is
//! not widened into a crossing that is missed.
//!
//! In 366000000006298, shrunk, an elliptic post is cut by a cone, then joined to
//! a post of radius 4 leaning 0.01 degrees. The two crossings of the curve the
//! cone and a wall meet along are real; the stretch between them runs within the
//! tolerance of the third wall and bends 3.6e-8 off its chord, for a tolerance of
//! 2.05e-8. Every other pair of walls reads such a stretch on a third wall as an
//! arc of its own; a cone's did not, and the step was refused. How a third wall
//! sees that stretch is held in
//! `crates/solid/src/brep/domain/tests/beside.rs`, and what two walls
//! decided to touch at one point say of a curve beside the point, and of two
//! walls crossing in an X, in `crates/solid/src/brep/combine/crossed/tests.rs`.
//!
//! 366000000014343 is a post bored a hair narrower than itself, then cut by a
//! cone: refused on every version, and built by the same fix.
//!
//! Closes #1301.
//! - The two draws are built on both kernels, exact, closed, uncrossed and at
//!   the right volume, and so are their shrunk cases —
//!   `seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_touching_it_at_one_point_keeps_every_rule`,
//!   `seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_touching_it_at_one_point_keeps_every_rule_through_the_application_s_body`,
//!   `seed_366000000006298_shrunk_an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair_keeps_every_rule`,
//!   `seed_366000000006298_shrunk_an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair_keeps_every_rule_through_the_application_s_body`,
//!   `seed_353000000015059_a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point_keeps_every_rule`,
//!   `seed_353000000015059_a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point_keeps_every_rule_through_the_application_s_body`,
//!   `seed_366000000006298_an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored_keeps_every_rule`,
//!   `seed_366000000006298_an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored_keeps_every_rule_through_the_application_s_body`
//! - No draw regresses against `main`, seed by seed, in the walls sets 352, 353
//!   and 354 and the turned set, on both kernels — no test: a campaign
//!   measurement, the walls sets 352000000000000, 353000000000000 and
//!   354000000000000 and the turned set run on `main` and on the branch and
//!   compared seed by seed, recorded in `docs/archive/exact-kernel-failures.md`,
//!   section `#1301`

#[allow(dead_code, unused_imports)]
mod random_solids;

use random_solids::{
    Application, Axis, Case, Exact, Kernel, Leaf, Outline, Plane, Section, Step, held_to_arithmetic,
};

/// Every rule holds, and no step was declined: a decline of a curve beyond the
/// conics is excused by the campaigns, and would pass here unseen.
fn keeps_every_rule_with_no_step_declined(kernel: &impl Kernel, case: &Case) {
    match held_to_arithmetic(case, kernel) {
        Ok(measured) => assert_eq!(measured.declined, 0, "a step is declined\n{case}"),
        Err(flaw) => panic!("{:?} broke the rule: {flaw:?}\n{case}", flaw.rule()),
    }
}

/// A post of radius 3.5 along Y, cut by a cone, then bored by a hole of radius
/// 3.5 leaning 45 degrees, its centre `across` along its plane's second
/// direction: -7 would touch the post, a hair short of it overlaps it (seed
/// 353000000015059, shrunk).
fn a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius(across: f64) -> Case {
    Case::new(
        Leaf::prism(Plane::xz(0.0), Outline::circle([1.0, -1.0], 3.5), -6.0),
        vec![
            Step::cut(Leaf::turned(
                Plane::xy(-5.24999999),
                Axis::second(1.0),
                Section::bands(-13.0, &[[31.5, 0.0, 0.5]]).sloping_to(&[[0.0, 1.0]]),
                360.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-10.189789204362947, 13.939789204362947, -1.0000000000000016],
                    [90.0, 45.0, 0.0],
                ),
                Outline::circle([-0.0, across], 3.5),
                32.0,
            )),
        ],
    )
}

#[test]
fn seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_touching_it_at_one_point_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius(-6.99999999),
    );
}

#[test]
fn seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_touching_it_at_one_point_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius(-6.99999999),
    );
}

#[test]
fn seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_crossing_it_in_a_small_loop_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius(-6.99999),
    );
}

#[test]
fn seed_353000000015059_shrunk_a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius_crossing_it_in_a_small_loop_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &a_post_cut_by_a_cone_then_bored_by_a_hole_of_its_own_radius(-6.99999),
    );
}

/// An elliptic post along Y, cut by a cone, then joined to a post of radius 4
/// leaning 0.01 degrees (seed 366000000006298, shrunk).
fn an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(-3.0),
            Outline::ellipse([1.0, 2.0], [0.0, -4.0], 3.0),
            -10.0,
        ),
        vec![
            Step::cut(Leaf::turned(
                Plane::yz(1.9596853906347138),
                Axis::second(0.0),
                Section::bands(-16.0, &[[36.0, 0.0, 1.0]]).sloping_to(&[[0.0, 2.0]]),
                360.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted(
                    [0.9967199828175074, 20.543113937898227, 1.9999999999999973],
                    [90.0, 0.01, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.0),
                38.0,
            )),
        ],
    )
}

#[test]
fn seed_366000000006298_shrunk_an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair(),
    );
}

#[test]
fn seed_366000000006298_shrunk_an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &an_elliptic_post_cut_by_a_cone_then_joined_to_a_post_leaning_a_hair(),
    );
}

/// A tube of radius 3.5 about Y, cut by two cones, then bored by a hole of its
/// own outer radius leaning 45 degrees, as drawn.
fn a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point() -> Case {
    Case::drawn_walls_at_any_angle(353000000015059)
}

#[test]
fn seed_353000000015059_a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point(),
    );
}

#[test]
fn seed_353000000015059_a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &a_tube_cut_by_two_cones_then_bored_by_a_hole_touching_it_at_one_point(),
    );
}

/// An elliptic post cut by a cone, joined to a post of radius 4 leaning 0.01
/// degrees, then cut by an elliptic bore, as drawn.
fn an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored() -> Case {
    Case::drawn_walls_at_any_angle(366000000006298)
}

#[test]
fn seed_366000000006298_an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored(),
    );
}

#[test]
fn seed_366000000006298_an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &an_elliptic_post_cut_by_a_cone_joined_to_a_post_then_bored(),
    );
}

/// A round post of radius 75 bored a hair narrower than itself, then cut by a
/// cone, as drawn: refused on every version before the fix.
fn a_post_bored_a_hair_narrower_than_itself_then_cut_by_a_cone() -> Case {
    Case::drawn_walls_at_any_angle(366000000014343)
}

#[test]
fn seed_366000000014343_a_post_bored_a_hair_narrower_than_itself_then_cut_by_a_cone_keeps_every_rule()
 {
    keeps_every_rule_with_no_step_declined(
        &Exact,
        &a_post_bored_a_hair_narrower_than_itself_then_cut_by_a_cone(),
    );
}

#[test]
fn seed_366000000014343_a_post_bored_a_hair_narrower_than_itself_then_cut_by_a_cone_keeps_every_rule_through_the_application_s_body()
 {
    keeps_every_rule_with_no_step_declined(
        &Application,
        &a_post_bored_a_hair_narrower_than_itself_then_cut_by_a_cone(),
    );
}
