//! Steps the exact kernel declined because what it reads beside a curve crossed
//! at a shallow angle, beside a wall standing within the tolerance or where a
//! curve turns back was read too far off, or read once where it stands twice:
//! the line two planes 1e-5° apart share, a region's point standing on a third
//! surface, a point of the curve two walls meet along at a slant, a line of a
//! band a bore crosses twice, a rim and a curve touching it to the fourth
//! order, a rim no flat face carries against a plane through its cone's apex,
//! and the end of a curve read along a cone's rulings, where the turn stands on
//! the cone's foot.
//!
//! The cases are seeds the campaigns named, shrunk, all but the last by the
//! walls campaigns (#577). Two are a bar joined to another whose sides lean
//! 1e-5° off its own; one is a block bored a thousandth of a degree off square,
//! then joined by a post lying along it a ten thousandth off; five are walls
//! crossed by others at 15°, or a hair off square or off parallel, a corner
//! standing within the tolerance of the curve they meet along. The last,
//! 122431270514586, comes from a slanted campaign and is turned half a turn
//! about Y: a disc joined by a pin beside it, of an axis parallel to its own,
//! whose cone's foot is its rim. One more of the first cause, 93075255850138,
//! runs as drawn in `random_walls_at_any_angle.rs`, and the fourth, fifth and
//! sixth causes run there and in `random_turned_solids.rs`. Each cause is held
//! on its own in the tests of the module it is in: `combine/tests/shallow.rs`,
//! `selection/tests/beside.rs`, `meet/tests/slanted.rs`,
//! `combine/tests/banded.rs`, `overlay/tests/osculating.rs`,
//! `relation/tests/crossing/lying.rs` and `meet/tests/foot.rs`.
//!
//! Closes #707.
//! - Each red above is green, or its family is set aside by a decision recorded
//!   here — the steps the kernel declined are built:
//!   `a_step_with_two_planes_a_hair_apart_in_angle_is_built`,
//!   `a_step_with_a_region_read_beside_another_wall_is_built`,
//!   `a_step_with_two_walls_meeting_at_a_slant_is_built`,
//!   `a_step_with_a_curve_turning_back_on_a_cone_s_foot_is_built`.
//!   The curve of the last, 122431270514586 shrunk and turned half a turn about
//!   Y, is held by itself too:
//!   `a_curve_turning_back_on_a_cone_s_foot_stands_on_both_walls_there`,
//!   `a_curve_turning_back_on_a_cone_s_foot_runs_there_at_the_speed_of_its_point`,
//!   `a_corner_where_a_curve_turns_back_on_a_cone_s_foot_is_read_back_where_it_stands`.
//!   The reds the issue and its comments name are green, none of them ignored,
//!   in `random_walls_at_any_angle.rs`:
//!   `seed_86751972219231_an_elliptic_shaft_with_a_skew_bore_and_a_skew_post_keeps_every_rule`,
//!   `seed_86751972224624_a_post_cut_by_an_elliptic_bore_and_a_turned_one_at_skew_angles_keeps_every_rule`,
//!   `seed_86751972230062_a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees_keeps_every_rule`,
//!   `seed_86751972230147_a_post_bored_square_then_by_its_radius_at_45_degrees_keeps_every_rule`,
//!   `seed_86751972229989_two_posts_of_one_radius_crossing_at_45_degrees_keep_every_rule`,
//!   `seed_106731298824406_a_bore_at_75_degrees_through_a_pocket_s_wall_keeps_every_rule`,
//!   `seed_86751972222643_a_post_bored_square_by_a_hair_wider_bore_then_at_12_degrees_keeps_every_rule`,
//!   a tie the owner had set aside too, built since #853,
//!   `seed_93075255850420_a_cone_face_is_drawn_closed_on_the_exact_kernel`,
//!   `seed_25875769010357_is_answered_through_the_application_s_body` and
//!   `seed_93075255850138_a_floor_against_a_cap_leaning_a_hair_keeps_every_rule`;
//!   and in `random_turned_solids.rs`:
//!   `seed_122431270514586_a_slanted_case_is_drawn_closed`,
//!   `seed_122431270514532_a_floor_against_a_cap_leaning_a_hair_keeps_every_rule`,
//!   `seed_28743870519278_a_tilted_case_is_drawn_closed`,
//!   `seed_28743870520828_a_tilted_case_is_drawn_closed` and
//!   `seed_28743870518015_a_tilted_case_is_answered`.
//!   Set aside: 86751972220241, a tie the owner keeps a decline, decided on
//!   2026-11-06, its test ignored,
//!   `seed_86751972220241_a_post_a_square_bar_a_hair_from_its_touch_and_a_bar_at_15_degrees_keep_every_rule`;
//!   the cap of 122431270514532 leaning a little more, built at the leans tried
//!   up to 0.0015° and from 0.0045° to 1°, refused at every lean tried from
//!   0.0016° to 0.004°, carried by #1273;
//!   20261306 and 20261581, their triangles left open here, cured by cutting
//!   again (#786); 20261498, its triangles crossing, carried by #1274.
//!   Still red, on `main` as here, carried by #1279, their tests ignored below:
//!   three of the five seeds named on 2026-11-05, each breaking the rule it was
//!   named for. The other two, 78885331429875 and 5622792629473, hold on both
//!   kernels replayed as drawn, and are not pinned: the second alone takes
//!   minutes.
//! - The walls-at-any-angle draw is under one failure in a thousand on fresh
//!   seeds, and no draw regresses against `main` — no test: a campaign is run
//!   by hand, on the branch and on `main`, and its seeds compared. The issue's
//!   `Unverified` family, about ten cases in thirty thousand declined
//!   `Unverified` where `main` said `Unsupported`, is counted by the campaigns
//!   as `NoAnswer`: on the draws compared, 39 on `main` and 25 here

#[allow(dead_code, unused_imports)]
mod random_solids;

use std::f64::consts::FRAC_1_SQRT_2;

use random_solids::{Axis, Case, Leaf, Outline, Plane, Section, Step};

fn holds_on_both_kernels(cases: &[(u64, Case)]) {
    let broken: Vec<String> = cases
        .iter()
        .flat_map(|(seed, case)| {
            [
                (
                    "the exact kernel",
                    random_solids::held_to_arithmetic(case, &random_solids::Exact).err(),
                ),
                (
                    "the application's body",
                    random_solids::held_to_arithmetic(case, &random_solids::Application).err(),
                ),
            ]
            .into_iter()
            .filter_map(move |(kernel, flaw)| {
                flaw.map(|flaw| format!("seed {seed} on {kernel}: {flaw:?}\n{case}"))
            })
        })
        .collect();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn a_step_with_two_planes_a_hair_apart_in_angle_is_built() {
    holds_on_both_kernels(&[
        (
            352000000003714,
            Case::new(
                Leaf::prism(
                    Plane::tilted(
                        [1.7499999782562756, 10.458236433584458, -2.0000000000000027],
                        [90.0, 0.0, 0.0],
                    ),
                    Outline::rectangle([-3.0, -3.0], [3.0, 3.0]),
                    25.0,
                ),
                vec![Step::add(Leaf::prism(
                    Plane::tilted(
                        [1.7499978256275524, 10.45823643358427, -2.0000000000000013],
                        [90.0, 1e-5, 0.0],
                    ),
                    Outline::rectangle([-2.0, -2.0], [2.0, 1.0]),
                    25.0,
                ))],
            ),
        ),
        (
            353000000004533,
            Case::new(
                Leaf::prism(
                    Plane::tilted(
                        [0.4999966963730247, 20.928388277183835, 1.9999999999999978],
                        [90.0, 1e-5, 0.0],
                    ),
                    Outline::rectangle([-1.0, 4.0], [1.0, 5.0]),
                    38.0,
                ),
                vec![Step::add(Leaf::prism(
                    Plane::tilted(
                        [-0.6630548056964215, 20.92838827718412, 1.9999999999999958],
                        [90.0, 0.0, 0.0],
                    ),
                    Outline::rectangle([-4.0, -0.0], [4.0, 8.0]),
                    38.0,
                ))],
            ),
        ),
    ]);
}

#[test]
fn a_slot_beside_a_face_leaning_a_hair_is_still_built() {
    let slot = |step: fn(Leaf) -> Step| {
        Case::new(
            Leaf::prism(
                Plane::xy(4.0),
                Outline::slot([8.0, 3.0], [8.0, 4.0], 0.5),
                8.0,
            ),
            vec![step(Leaf::prism(
                Plane::tilted([8.5, 3.0, 4.0], [0.0, 90.0 - 1e-5, 0.0]),
                Outline::rectangle([-9.0, -5.0], [1.0, 6.0]),
                1.5,
            ))],
        )
    };
    let cases = [(1, slot(Step::cut)), (2, slot(Step::add))];
    for (_, case) in &cases {
        let built = random_solids::held_to_arithmetic(case, &random_solids::Exact);
        assert!(built.is_ok_and(|held| held.declined == 0), "{case}");
    }
    holds_on_both_kernels(&cases);
}

#[test]
fn a_step_with_a_region_read_beside_another_wall_is_built() {
    holds_on_both_kernels(&[(
        354000000004266,
        Case::new(
            Leaf::prism(
                Plane::xy(-10.0),
                Outline::rectangle([-15.0, -30.0], [35.0, 20.0]),
                50.0,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [9.99796490175431, -5.0, -101.60254036068427],
                        [0.0, 0.001, 0.0],
                    ),
                    Outline::circle([-0.0, -14.0], 5.0),
                    233.0,
                )),
                Step::add(Leaf::prism(
                    Plane::tilted(
                        [10.0, 111.60254037826624, 14.999796490175406],
                        [89.9999, 0.0, 0.0],
                    ),
                    Outline::circle([15.0, 0.0], 10.0),
                    233.0,
                )),
            ],
        ),
    )]);
}

#[test]
fn a_step_with_two_walls_meeting_at_a_slant_is_built() {
    holds_on_both_kernels(&[
        (
            352000000000003,
            Case::new(
                Leaf::turned(
                    Plane::xy(0.0),
                    Axis::second(0.0),
                    Section::bands(-4.0, &[[9.0, 0.0, 3.0]]),
                    360.0,
                ),
                vec![
                    Step::cut(Leaf::prism(
                        Plane::tilted(
                            [-14.510412149464313, -2.0, 0.7499999746745505],
                            [0.0, 90.0, 0.0],
                        ),
                        Outline::circle([-0.0, -6e-8], 1.5),
                        29.0,
                    )),
                    Step::cut(Leaf::prism(
                        Plane::tilted(
                            [14.510412149442208, -2.0, 0.7499746745532152],
                            [0.0, -89.9999, 0.0],
                        ),
                        Outline::ellipse([0.0, 2.2204460492503128e-16], [0.0, -1.5], 1.0),
                        29.0,
                    )),
                ],
            ),
        ),
        (
            352000000005562,
            Case::new(
                Leaf::prism(Plane::xz(-2.0), Outline::circle([-1.0, -1.0], 4.0), -4.0),
                vec![
                    Step::cut(Leaf::prism(
                        Plane::tilted([-1.0, 4.0, -17.0], [15.0, 0.0, 0.0]),
                        Outline::circle([-0.0, -0.0], 4.0),
                        34.0,
                    )),
                    Step::cut(Leaf::prism(
                        Plane::tilted([-1.0, 17.0, -1.0], [89.9999, 0.0, 0.0]),
                        Outline::circle([3.0000099999999996, 0.0], 1.0),
                        34.0,
                    )),
                ],
            ),
        ),
        (
            353000000001642,
            Case::new(
                Leaf::prism(Plane::xz(-4.0), Outline::circle([1.0, 0.0], 2.0), -8.0),
                vec![
                    Step::cut(Leaf::turned(
                        Plane::yz(1.0),
                        Axis::first(0.0).leaning(15.0),
                        Section::bands(-13.0, &[[26.0, 0.0, 0.0]]).sloping_to(&[[0.0, 2.0]]),
                        360.0,
                    )),
                    Step::add(Leaf::prism(
                        Plane::tilted([1.0, 13.0, -0.0], [90.0, 0.0001, 0.0]),
                        Outline::ellipse([0.0, 2e-8], [0.0, 2.0], 1.0),
                        26.0,
                    )),
                ],
            ),
        ),
        (
            354000000003077,
            Case::new(
                Leaf::prism(Plane::yz(0.0), Outline::circle([-5.0, 5.0], 17.5), 35.0),
                vec![
                    Step::add(Leaf::prism(
                        Plane::xy(-60.0),
                        Outline::circle([-0.0, -0.0], 18.0),
                        166.0,
                    )),
                    Step::cut(Leaf::prism(
                        Plane::tilted([-66.0, -5.0, 5.0], [90.0, 89.999, 0.0]),
                        Outline::circle([-0.0, -27.499999699999996], 10.0),
                        166.0,
                    )),
                ],
            ),
        ),
        (
            354000000004136,
            Case::new(
                Leaf::prism(
                    Plane::xz(-90.0),
                    Outline::circle([30.0, -30.0], 105.0),
                    -180.0,
                ),
                vec![
                    Step::cut(Leaf::prism(
                        Plane::tilted([30.0, 0.0, -573.0], [0.0001, 0.0, 0.0]),
                        Outline::circle([0.0, 0.0], 105.0),
                        1086.0,
                    )),
                    Step::add(Leaf::prism(
                        Plane::tilted([30.0, 0.0, -573.0], [0.0, 0.0, 0.0]),
                        Outline::circle([-164.99999, -0.0], 60.0),
                        1086.0,
                    )),
                ],
            ),
        ),
    ]);
}

#[test]
fn a_step_with_a_curve_turning_back_on_a_cone_s_foot_is_built() {
    holds_on_both_kernels(&[(
        122431270514586,
        Case::new(
            Leaf::prism(Plane::xz(0.0), Outline::circle([-8.0, 0.0], 6.5), -7.0),
            vec![Step::add(Leaf::turned(
                Plane::xy(2.0),
                Axis::second(-14.5).backwards(),
                Section::bands(-9.0, &[[6.5, 0.0, 1.5], [0.5, 0.0, 1.5]])
                    .sloping_to(&[[0.0, 1.5], [0.0, 2.0]]),
                360.0,
            ))],
        ),
    )]);
}

#[test]
#[ignore = "left open beside the touch of an ellipse on a side (#1279)"]
fn seed_81295817222352_a_pocket_touching_a_side_then_a_bore_at_60_degrees_is_drawn_closed() {
    holds_on_both_kernels(&[(
        81295817222352,
        Case::new(
            Leaf::prism(
                Plane::xy(4.0),
                Outline::rectangle([-1.0, -2.0], [3.5, 6.0]),
                6.0,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::xy(11.0),
                    Outline::ellipse([1.25, 2.0], [2.25, 0.0], 4.0),
                    -6.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted([-4.0, 2.0, 5.0], [0.0, 60.0, 0.0]),
                    Outline::ellipse([-1.0, -1.0], [FRAC_1_SQRT_2, -0.7071067811865475], 2.0),
                    12.0,
                )),
            ],
        ),
    )]);
}

#[test]
#[ignore = "a face listed backwards where a side leans a hundredth of a degree off another (#1279)"]
fn seed_81295817224067_a_cut_leaning_a_hair_off_a_bored_side_lists_its_faces_forwards() {
    holds_on_both_kernels(&[(
        81295817224067,
        Case::new(
            Leaf::prism(
                Plane::xy(3.0),
                Outline::rectangle([3.0, 8.0], [6.0, 11.5]),
                4.5,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [3.2831850749642983, 9.5, 7.50879644088187],
                        [0.0, 45.0, 0.0],
                    ),
                    Outline::circle([1.0, 0.0], 2.0),
                    4.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [6.0, 11.499999990000001, 7.499999999998255],
                        [-89.99, 0.0, 0.0],
                    ),
                    Outline::rectangle([-4.0, -1.0], [1.0, 5.0]),
                    -5.0,
                )),
            ],
        ),
    )]);
}

#[test]
#[ignore = "two faces' triangles cross where the skin between them thins out (#1279)"]
fn seed_81295817223557_a_skin_thinning_out_between_two_cuts_is_drawn_uncrossed() {
    holds_on_both_kernels(&[(
        81295817223557,
        Case::new(
            Leaf::prism(
                Plane::xz(7.0),
                Outline::ellipse([6.0, 7.0], [-3.4641016151377544, -2.0000000000000004], 3.5),
                -3.0,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::yz(2.118966265934994),
                    Outline::rectangle([7.0, 3.0], [11.0, 12.0]),
                    9.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [2.1189563259349944, 7.0, 6.5816079981405995],
                        [90.0, 89.99, 0.0],
                    ),
                    Outline::rectangle([-1.0, -4.0], [4.0, 5.0]),
                    9.0,
                )),
            ],
        ),
    )]);
}
