//! Walls at any angle to each other, drawn at random and held to the rules
//! every result must keep (#577): #448's harness, drawing them before the
//! kernel builds them.
//!
//! The cases (`Case::drawn_walls_at_any_angle`, a seed space of its own)
//! start with a shaft, a tube, a cone or an elliptic shaft about a world
//! axis, and cross its wall with holes and pins, round or elliptic, raised on
//! leaning planes, and with cones turned about leaning lines: two cylinders
//! at a skew angle, a cylinder against a cone off its axis — a radial hole
//! through a cone, a pin through a taper — two cones of other axes, an
//! elliptic wall against a cone. The angle comes on the lattice, on a
//! degree's step, at a real angle, or a hair from square or from parallel;
//! the axes pass through each other, a hair off, where the walls touch
//! inside or outside, a hair from there, or anywhere between. Two walls at a
//! skew angle are built since #577; the scope rule excuses a decline as
//! unsupported where a cone meets a wall off its axis in a way the kernel may
//! decline, and where two walls lean in the band along a stretch, which it
//! declines unless their drawing holds (`Case::asks_beyond_the_conics`).
//!
//! Done when, the part of #577 this file holds (the whole list is at the
//! head of `two_walls_at_any_angle.rs`; the cones' criteria are lane 3's,
//! not answered here, though the draw already draws them): #448's harness
//! draws walls at any angle before the kernel code —
//! `the_draw_of_walls_at_any_angle_draws_every_pair_the_issue_names`,
//! `random_walls_at_any_angle_keep_every_rule_on_the_exact_kernel`;
//! campaigns end under one failure in a thousand on fresh seeds, with no
//! regression — the campaigns below, run by hand:
//!
//! ```text
//! CAO_FUZZ_SECONDS=3600 cargo test --release -p larissa_solid --features campaigns \
//!     --test random_walls_at_any_angle -- --ignored --nocapture \
//!     a_campaign_of_walls_at_any_angle_on_the_exact_kernel
//! ```
//!
//! `…_through_the_application_s_body_…` runs them as the application
//! computes them. `CAO_FUZZ_SEED`, `CAO_FUZZ_CASES` and `CAO_FUZZ_PATIENCE`
//! are read as in `random_exact_solids.rs`; the seeds a campaign names are
//! shrunk by `the_seeds_a_walls_campaign_named_are_shrunk_one_by_one`, given
//! in `CAO_TRIAGE_SEEDS`, with `CAO_TRIAGE_KERNEL=application` for the
//! campaign through the application's body.
//!
//! Two cylinders nearly parallel and closer than a chord's sag are built
//! where their drawing holds (#706). The boolean answers first as it did
//! before; where it declines a pair of cylinders for standing too near and
//! nothing else, it is asked again with that pair let through, and the body
//! is kept only if its drawing, at a thousandth and at two ten-thousandths
//! of its reach, is whole, closed and uncrossed. Otherwise the step stays
//! declined as unsupported, and the scope rule excuses it: a pin below
//! asserts its body is answered before holding it to the rules, so that none
//! passes by being excused. A body built so is checked again at every later
//! step, held beside the boolean in
//! `crates/solid/src/brep/combine/tests/doubt.rs`; the order the two walls
//! share in the tessellation is held in
//! `crates/solid/src/brep/tessellation/contact/facing/tests.rs`.
//!
//! The reds #707 names and that run here are listed, each with what became of
//! it, at the head of
//! `a_step_whose_curves_meet_at_a_shallow_angle_is_built.rs`. Three of them
//! are built by a crossing read twice, or a line laid where its corners are:
//! in 86751972222643 the curve a post and a hair wider bore meet along passes a
//! hair inside a small bore, and crosses it twice; in 106731298824406 a bore
//! touches the line a pocket touches a block's side along, and crosses a line
//! of their band beside it twice, a fortieth apart, a corner put at both
//! crossings; in 93075255850138 the caps of a shaft and of the cone bored down
//! it cross at a sine of 1.7e-7, which fixes their line to further than the
//! tolerance from the corners on both.
//!
//! What the pins of #706 are, each shrunk from the draw that named it:
//! 224442167739556, 318277455102885, 331906274213776 and 331906274218763 are
//! a shaft cut by one of its own radius and no other wall, the last two,
//! their axes crossing below the top cap, drawn crossed by the first attempt;
//! 224442167740434, 318277455101196, 318277455100734 and 352000000002028
//! add a third wall meeting the pair where the two stand closer than a sag;
//! in 318277455103234 a bar runs through the faces the bore it fills ends
//! on, and its twin ends flush on them. The narrower bore off the axis
//! crosses the shaft's wall along two lines sixty degrees either side of its
//! shift; the tube's own bore is no third wall meeting the pair, nor are the
//! caps the added post runs past a third leaf's. Three were found by the
//! draws of leaning planes and turned parts: 12099367023529, a bore inside a
//! rounded rectangle's corner; 252118752294648, a slot's end crossing the
//! groove a turned section's hole leaves; 3408641411362, a thin rounded
//! rectangle's corner crossing a ring's wall.
//!
//! What stays declined, and why:
//! `seed_175696479588841_two_posts_of_one_radius_crossing_at_1e_5_degrees_are_declined_as_unsupported`:
//! the pair let through, the body comes out unverified, so the first answer
//! stands. Two more were declined for that reason until #707, which makes the
//! body verify, and are built since:
//! `seed_12099367009951_a_bore_crossing_a_post_s_wall_at_1e_5_degrees_is_built_uncrossed_and_noted_unstable`
//! and
//! `two_shafts_crossing_at_1e_5_degrees_a_sliver_past_decision_11_are_built_uncrossed_and_noted_unstable`.
//! `seed_12099367018660_a_bore_drifting_across_its_line_of_touch_is_declined_and_excused`:
//! the gap between the two walls grows as the square of the height, and the
//! pair let through, a stretch of the curve they meet along is still read on
//! no curve of the other wall.
//!
//! #720 lets an elliptic wall and a cone through as #706 does two cylinders:
//! `seed_214398260937555_a_bar_touching_an_elliptic_shaft_inside_leaning_1e_5_degrees_is_built_uncrossed_and_noted_unstable`
//! and
//! `an_elliptic_shaft_bored_round_closer_than_a_sag_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable`
//! were declined before it, and so was the drawn seed 354000000003156, a
//! shaft and a cone grazing it:
//! `seed_354000000003156_a_shaft_cut_by_a_cone_grazing_it_1e_5_degrees_off_square_is_built_uncrossed_and_noted_unstable`.
//! The cone's axis stands 1e-5° off square to the shaft's, and a ruling of
//! it passes the shaft within a chord's sag without meeting it. The pin holds
//! the shaft and that cut alone, the second of the draw's three: the bores
//! before and after it lean off nothing, and the last, run through the sliver
//! the cone leaves, takes the better part of a minute. The criteria are
//! transcribed in `an_elliptic_wall_or_a_cone_closer_than_a_sag_to_a_wall.rs`.
//!
//! Closes #706.
//! - The B reds of #577 (the nearly coaxial posts at 1e-3°, seeds
//!   224442167739556 and 224442167740434) are built, uncrossed and noted
//!   unstable, not declined —
//!   `two_posts_of_one_radius_crossing_nearly_coaxially_at_1e_3_degrees_are_built_uncrossed_and_noted_unstable`,
//!   `seed_224442167739556_two_shafts_of_radius_150_crossing_at_1e_4_degrees_are_built_uncrossed_and_noted_unstable`,
//!   `seed_224442167740434_two_posts_of_radius_22_5_crossing_at_1e_4_degrees_are_built_uncrossed_and_noted_unstable`;
//!   the owner's later decisions, a third wall built right rather than
//!   declined —
//!   `seed_318277455101196_two_shafts_of_one_radius_at_1e_4_degrees_bored_at_30_degrees_are_built_uncrossed_and_noted_unstable`,
//!   its lean noted by the step that makes it, a body noting its last step
//!   alone; and the two seeds with no third wall the first attempts crossed —
//!   `seed_331906274213776_a_shaft_cut_by_a_bore_of_its_radius_at_0_01_degrees_is_built_uncrossed_and_noted_unstable`,
//!   `seed_331906274218763_a_shaft_cut_by_a_bore_of_its_radius_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable`
//! - The walls-at-any-angle draw keeps its rate or improves, with no
//!   regression against `main` — no test: a campaign fails on any finding,
//!   so the rate is measured by hand, the campaigns above run on `main` and
//!   on the branch over the same seeds and compared seed by seed, the counts
//!   on the pull request
//!
//! Closes #754.
//! - The case 352000000000597 above is pinned and holds on both kernels —
//!   `seed_352000000000597_a_shaft_bored_by_its_radius_two_thousandths_off_its_axis_then_twice_more_keeps_every_rule`,
//!   `seed_352000000000597_the_same_bores_keep_every_rule_through_the_application_s_body`;
//!   the case 352000000002028 holds with the decline lifted, on both kernels
//!   since #706 —
//!   `seed_352000000002028_a_shaft_bored_at_15_degrees_then_by_its_radius_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable`
//! - No draw regresses against `main`, seed by seed — the walls campaigns
//!   above, on both kernels, run on `main` and on the branch over the same
//!   seeds and compared seed by seed, reported on the pull request; the
//!   draws they found held on `main` and crossed on the branch are pinned:
//!   `seed_354000000008476_an_elliptic_shaft_bored_round_along_its_wall_a_thousandth_of_a_degree_off_is_drawn_uncrossed`,
//!   `seed_354000000008476_the_same_bore_is_drawn_uncrossed_through_the_application_s_body`;
//!   seed 352000000007085 is answered by #759 —
//!   `seed_352000000007085_a_tube_slotted_along_its_bore_banded_and_posted_is_drawn_uncrossed`,
//!   `seed_352000000007085_the_same_tube_is_drawn_uncrossed_through_the_application_s_body`;
//!   seed 354000000005870 is carried by #761, its test ignored until then:
//!   `seed_354000000005870_a_shaft_bored_at_80_degrees_then_by_a_cone_leaning_24_degrees_is_drawn_uncrossed`
//!
//! The second criterion, that one rule tells a wall from its snapped copy,
//! is held beside the tessellation, in
//! `crates/solid/src/brep/tessellation/contact/facing/tests/snapped_copies.rs`.
//!
//! Closes #719.
//! - `86751972230062` and `93075255850420` are built and hold, or each is
//!   declined by a reason recorded here — both are built and hold, on both
//!   kernels, their `#[ignore]` lifted with no production change here:
//!   `seed_86751972230062_a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees_keeps_every_rule`,
//!   `seed_86751972230062_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_93075255850420_a_cone_face_is_drawn_closed_on_the_exact_kernel`,
//!   `seed_93075255850420_the_same_cone_face_is_drawn_closed_through_the_application_s_body`
//! - No draw regresses against `main` — no test: nothing outside this test
//!   changes, so every draw is `main`'s and no campaign is needed
//!
//! Closes #759.
//! - `seed_352000000007085_a_tube_slotted_along_its_bore_banded_and_posted_is_drawn_uncrossed`
//!   and `seed_352000000007085_the_same_tube_is_drawn_uncrossed_through_the_application_s_body`
//!   in `crates/solid/tests/random_walls_at_any_angle.rs` lose their
//!   `#[ignore]` and pass — both, here
//! - 354000000005870's test too loses its `#[ignore]` and passes (the
//!   issue's comment) — no test: its crossing is another mechanism, the
//!   shaft's fan against a bore touching it inside at a point, carried by
//!   #761
//! - No draw regresses against `main`, seed by seed, on the three sets #754
//!   was measured on — the walls campaigns above run on `main` and on the
//!   branch over those seeds and compared seed by seed, reported on the
//!   pull request; the draw they found held on `main` and crossed on the
//!   branch, 353000000013767, is answered by #762:
//!   `seed_353000000013767_a_shaft_bored_three_times_one_bore_grazing_is_drawn_uncrossed`,
//!   `seed_353000000013767_the_same_bores_are_drawn_uncrossed_through_the_application_s_body`
//!
//! Closes #762.
//! - `seed_353000000013767_a_shaft_bored_three_times_one_bore_grazing_is_drawn_uncrossed`
//!   and `seed_353000000013767_the_same_bores_are_drawn_uncrossed_through_the_application_s_body`
//!   lose their `#[ignore]` and pass — both, here; the mechanism in
//!   miniature, a flip taken though a thin triangle stands two thirds of a
//!   tolerance above what it makes, is held beside the folds in
//!   `crates/solid/src/brep/tessellation/folds/tests.rs`
//! - 352000000007085's two tests and the hair-high unit test stay green —
//!   `seed_352000000007085_a_tube_slotted_along_its_bore_banded_and_posted_is_drawn_uncrossed`,
//!   `seed_352000000007085_the_same_tube_is_drawn_uncrossed_through_the_application_s_body`,
//!   and `a_triangle_a_hair_high_and_a_wide_one_lying_on_it_across_their_edge_are_folded_from_either`
//!   beside the folds
//! - No draw regresses against `main`, seed by seed, on sets
//!   352000000000000, 353000000000000 and 354000000000000, both kernels —
//!   no test: a campaign fails on any finding, so the walls campaigns above
//!   are run on `main` and on the branch over those seeds and compared seed
//!   by seed, the counts on the pull request. Not met strictly: every seed
//!   holds except the drawn 353000000010626 through the application's body,
//!   a regression the human accepted, carried by #765 and pinned ignored:
//!   `seed_353000000010626_the_same_shaft_as_drawn_is_drawn_uncrossed_through_the_application_s_body`;
//!   the draws found on the way, held on `main` and crossed on the branch,
//!   are pinned, shrunk, and pass:
//!   `seed_354000000005119_a_cone_bored_at_89_99_degrees_by_a_hole_of_radius_2_577_is_drawn_uncrossed`,
//!   `seed_353000000010626_an_elliptic_shaft_bored_along_its_wall_a_hair_inside_then_across_at_75_degrees_is_drawn_uncrossed_through_the_application_s_body`
//!
//! Closes #761.
//! - `seed_354000000005870_a_shaft_bored_at_80_degrees_then_by_a_cone_leaning_24_degrees_is_drawn_uncrossed`
//!   loses its `#[ignore]` and passes — it passes since #766's fold rule
//!   (#762, a fold flip refused only when it leaves no fewer crossings, by
//!   the predicate the soundness check reads), no production change here
//! - No draw regresses against `main`, seed by seed, on the three sets #754
//!   was measured on — no test: nothing outside this test changes, so every
//!   draw is `main`'s and no campaign is needed
//!
//! Closes #765.
//! - The drawn case of 353000000010626, pinned in
//!   `crates/solid/tests/random_walls_at_any_angle.rs`, loses its `#[ignore]`
//!   and passes —
//!   `seed_353000000010626_the_same_shaft_as_drawn_is_drawn_uncrossed_through_the_application_s_body`
//! - No draw regresses against #762's merge, seed by seed, on the three sets,
//!   both kernels — no test: a campaign fails on any finding, so the walls
//!   campaigns above are run on #762's merge and on the branch over sets
//!   352000000000000, 353000000000000 and 354000000000000 and compared seed
//!   by seed, the counts on the pull request; the draws found held on
//!   #762's merge and crossed on the branch, pinned:
//!   `seed_352000000014330_an_elliptic_shaft_bored_at_24_degrees_a_hair_wider_than_it_then_across_and_posted_is_drawn_uncrossed_through_the_application_s_body`
//!   as drawn, its shrunk form crossing on #762's merge too,
//!   `seed_352000000017007_a_shaft_bored_at_30_degrees_by_its_radius_then_posted_a_thousandth_of_a_degree_off_square_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_352000000017007_the_same_shaft_as_drawn_is_drawn_uncrossed_through_the_application_s_body`
//!
//! Closes #775.
//! - An edge along a `Meet` curve whose largest x lies between two samples
//!   gives that largest x, to rounding — no test: in this file; it is held
//!   beside `extremes`, in `crates/solid/src/brep/topology/tests/meet.rs`, by
//!   `an_edge_along_a_meet_curve_gives_its_largest_x_where_it_falls_between_two_samples`
//! - The three cases above hold on both kernels and are pinned —
//!   `seed_353000000011653_a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall_keeps_every_rule`,
//!   `seed_353000000011653_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000006300_a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall_keeps_every_rule`,
//!   `seed_354000000006300_the_same_shaft_and_square_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000017912_a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall_keeps_every_rule`,
//!   `seed_354000000017912_the_same_bores_keep_every_rule_through_the_application_s_body`
//! - No draw regresses against `main`, seed by seed, on the three sets, both
//!   kernels — no test: a campaign fails on any finding, so the walls
//!   campaigns above are run on `main` and on the branch over sets
//!   352000000000000, 353000000000000 and 354000000000000 and compared seed
//!   by seed, the counts on the pull request
//!
//! Two cylinders exactly parallel, a hair to a few tenths apart, and a third
//! touching one exactly and the other only within the tolerance where the
//! crescent's tip line crosses it: decision 2 cannot make the second touch
//! exact without breaking the first, and the curve built on a copy of the
//! third wall moved onto it missed the corners found on the walls as they
//! stand. Seeds 352000000012683, 352000000009612, 352000000014009,
//! 352000000005489, 352000000010441 and 354000000007504, shrunk, are that
//! family (#755).
//!
//! Closes #776.
//! - A corner exact on the shaft, the bore and the third wall, where the
//!   crescent's tip line crosses it, lies within the tolerance of the bore ×
//!   third curve `relation` gives — no test: in this file; held beside
//!   `relation`, in `crates/solid/src/brep/relation/tests/three_walls.rs`, by
//!   `a_corner_where_the_crescent_s_tip_line_crosses_a_third_wall_lies_on_the_curve_the_bore_meets_it_along`
//! - Two perpendicular cylinders half the tolerance apart outside are still
//!   moved onto their contact by decision 2 — no test: in this file; held
//!   beside decision 2, in `crates/solid/src/brep/canonical/tests/touches.rs`,
//!   by
//!   `two_perpendicular_cylinders_half_the_tolerance_apart_outside_are_moved_onto_their_contact`
//! - The minimal case and the six cases above hold on both kernels and are
//!   pinned —
//!   `a_shaft_bored_a_unit_off_its_axis_then_cut_by_a_wall_touching_it_where_the_crescent_ends_keeps_every_rule`,
//!   `the_same_shaft_bored_and_cut_where_the_crescent_ends_keeps_every_rule_through_the_application_s_body`,
//!   `seed_352000000012683_a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both_keeps_every_rule`,
//!   `seed_352000000012683_the_same_bore_and_post_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000009612_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees_keeps_every_rule`,
//!   `seed_352000000009612_the_same_bore_and_post_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000014009_a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius_keeps_every_rule`,
//!   `seed_352000000014009_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000005489_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees_keeps_every_rule`,
//!   `seed_352000000005489_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000010441_a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees_keeps_every_rule`,
//!   `seed_352000000010441_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000007504_a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees_keeps_every_rule`,
//!   `seed_354000000007504_the_same_bores_keep_every_rule_through_the_application_s_body`
//! - No draw regresses against `main`, seed by seed, on the three sets, both
//!   kernels — no test: a campaign fails on any finding, so the walls
//!   campaigns above are run on `main` and on the branch over sets
//!   352000000000000, 353000000000000 and 354000000000000 and compared seed
//!   by seed, the counts on the pull request
//!
//! An elliptic wall at an angle to another, a hair from touching it, is
//! read as it stands (`relation/at_any_angle.rs`). At the outer touch it
//! reads apart a hair short of it and one loop a hair past it, where two
//! round walls are moved onto their contact; at the inner touch, the node
//! the two loops they cross along meet at, it reads two loops a hair short
//! of it and one loop a hair past it, as two round walls do (#795). The
//! cases below stand ±1e-8 from the touch, against a tolerance of 3e-8.
//!
//! Closes #795.
//! - The four shrunk cases (elliptic × round and elliptic × elliptic, each a
//!   hair outside and a hair inside a touch) are pinned and hold on both
//!   kernels — "a hair inside" is taken both ways the touch can be. A hair
//!   short of and a hair past the outer touch:
//!   `a_block_bored_round_then_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_the_bore_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_short_of_the_round_bore_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_round_then_by_an_elliptic_hole_at_60_degrees_breaking_into_the_bore_by_a_hair_keeps_every_rule`,
//!   `the_same_elliptic_hole_breaking_into_the_round_bore_by_a_hair_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_elliptic_then_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_the_bore_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_short_of_the_elliptic_bore_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_elliptic_then_by_an_elliptic_hole_at_60_degrees_breaking_into_the_bore_by_a_hair_keeps_every_rule`,
//!   `the_same_elliptic_hole_breaking_into_the_elliptic_bore_by_a_hair_keeps_every_rule_through_the_application_s_body`;
//!   and a hair short of and a hair past the inner touch, two loops and one:
//!   `a_block_bored_round_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_touching_the_bore_inside_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_short_of_touching_the_round_bore_inside_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_round_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_past_touching_the_bore_inside_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_past_touching_the_round_bore_inside_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_elliptic_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_touching_the_bore_inside_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_short_of_touching_the_elliptic_bore_inside_keeps_every_rule_through_the_application_s_body`,
//!   `a_block_bored_elliptic_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_past_touching_the_bore_inside_keeps_every_rule`,
//!   `the_same_elliptic_hole_a_hair_past_touching_the_elliptic_bore_inside_keeps_every_rule_through_the_application_s_body`
//! - `at_any_angle.rs`'s module doc says what the code does — no test: a
//!   module doc is read, not run; checked in review against the code beside
//!   it
//! - No draw regresses against `main`, seed by seed, on the three sets, both
//!   kernels — no test: the production diff changes no executable code (doc
//!   comments only), so every draw is identical by construction; no campaign
//!   was run
//!
//! A cone and an elliptic wall drawn a hair off coaxial are laid coaxial by
//! decision 11 before the kernel reads them, and declined as such.
//!
//! Closes #857.
//! - A test of the scope rule holds a cone and an elliptic wall drawn as
//!   group A's are — a tilt the kernel aligns — as excused, and one drawn
//!   just past what the kernel aligns as not —
//!   `seed_353000000005017_an_elliptic_shaft_bored_by_a_cone_leaning_1e_7_degrees_is_declined_and_excused`,
//!   `the_same_bore_leaning_1_5e_6_degrees_past_what_decision_11_lays_is_built_and_not_excused`,
//!   and the seed as drawn, judged by the campaign's own check,
//!   `seed_353000000005017_as_drawn_is_counted_as_declined_on_both_kernels`;
//!   the axes read apart where the kernel turns the cone, the middle of the
//!   two leaves' overlap, not on the elliptic wall's sketch plane:
//!   `a_cone_whose_axis_crosses_the_elliptic_wall_s_on_its_sketch_plane_far_from_the_cone_is_built_and_not_excused`,
//!   `a_cone_whose_axis_crosses_the_elliptic_wall_s_at_the_cone_s_middle_is_declined_as_coaxial_and_excused`
//! - The walls sets 352, 353, 354 and the turned set, run against `main`:
//!   every seed that leaves the failures is one the kernel declines as
//!   coaxial cone and elliptic wall, and no seed joins them; recorded in
//!   `docs/archive/exact-kernel-failures.md` — no test: a campaign fails on any
//!   finding, so the campaigns are run on `main` and on the branch over
//!   those sets and compared seed by seed, the result recorded in the
//!   document
//!
//! A cone face away from its apex is cut in its `(θ, l)` map, where a
//! straight chord bows, and twenty-two seeds of lane 3's campaigns were drawn
//! with triangles crossing on one. Twenty hold by work landed since #577;
//! 93075255850400 holds since a body whose triangles cross is cut again finer
//! (#786). 93075255850694 is another fault: a post touches a cone's rim from
//! outside, and one triangle of the cone's wall there keeps its corners down
//! to a hundredth of the tolerance, so that no finer cut frees it; it holds
//! since the samples of two edges that all but touch are made one place when
//! a body is cut again (#872).
//!
//! Closes #710.
//! - Each seed above is green, its red un-ignored:
//!   `seed_93075255850034_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850115_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850150_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850326_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850400_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850402_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850476_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850694_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_93075255850884_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel`,
//!   `seed_25875769009446_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769009839_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769009854_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769009915_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010058_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010076_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010112_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010597_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010603_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010631_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010654_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010704_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`,
//!   `seed_25875769010757_a_cone_face_is_drawn_uncrossed_through_the_application_s_body`
//! - The walls-at-any-angle draw shows no `Uncrossed` on a cone face on fresh
//!   seeds, and no draw regresses against `main` — no test: a campaign fails
//!   on any finding, whatever its family, so the walls campaigns above are run
//!   by hand on fresh seeds, on `main` and on the branch, and compared seed by
//!   seed, the result recorded in `docs/archive/exact-kernel-failures.md`: none
//!   regresses, and three draws still cross on a cone face, each beside a
//!   cylinder a hair from it, on `main` as here: 352000000001075,
//!   354000000001980 and 354000000005188, which are #1281's
//!
//! Seed 353000000013233, shrunk, is refused rather than drawn wrong. The bore
//! leaning 0.001°, which the kernel reads at the other's radius of 22.5,
//! crosses the line the 45° bore touches a face along twice, 1.6e-3 apart, and
//! stands 7e-9 beyond the face between the two, several times under the part's
//! tolerance; the two bores meet at a node on that face too within the
//! tolerance, 8e-4 along the face from the middle of the two crossings. One
//! point of three walls is read as three corners joined by runs with no room
//! between their faces: the leaning bore's run between the two crossings
//! cannot be laid on the other bore (`brep/domain/traced/taken.rs`), and
//! `brep/assembly.rs` refuses the step. Making the three corners one is
//! #1272's.
//!
//! Closes #755.
//! - Each of the nineteen cases above is pinned and holds on both kernels, or
//!   is declined for a reason recorded here — eighteen hold, ten of them held
//!   in this file, by
//!   `seed_352000000000074_a_shaft_and_a_bore_of_its_radius_2e_5_apart_bored_again_at_30_degrees_keeps_every_rule`,
//!   `seed_352000000000074_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000005489_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees_keeps_every_rule`,
//!   `seed_352000000005489_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000009612_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees_keeps_every_rule`,
//!   `seed_352000000009612_the_same_bore_and_post_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000010441_a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees_keeps_every_rule`,
//!   `seed_352000000010441_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000012683_a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both_keeps_every_rule`,
//!   `seed_352000000012683_the_same_bore_and_post_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000014009_a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius_keeps_every_rule`,
//!   `seed_352000000014009_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000007504_a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees_keeps_every_rule`,
//!   `seed_354000000007504_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_353000000011653_a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall_keeps_every_rule`,
//!   `seed_353000000011653_the_same_bores_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000006300_a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall_keeps_every_rule`,
//!   `seed_354000000006300_the_same_shaft_and_square_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000017912_a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall_keeps_every_rule`,
//!   `seed_354000000017912_the_same_bores_keep_every_rule_through_the_application_s_body`;
//!   six in `crates/solid/tests/a_cone_between_two_walls_a_hair_apart.rs`, by
//!   `seed_353000000005193_a_shaft_and_a_bore_of_its_radius_3e_4_apart_joined_to_a_cone_across_them_keeps_every_rule`,
//!   `seed_353000000005193_the_same_bore_and_cone_keep_every_rule_through_the_application_s_body`,
//!   `seed_353000000005461_a_shaft_cut_by_a_cone_across_then_bored_by_its_radius_6e_3_off_its_axis_keeps_every_rule`,
//!   `seed_353000000005461_the_same_cone_and_bore_keep_every_rule_through_the_application_s_body`,
//!   `seed_353000000014733_a_shaft_and_a_bore_of_its_radius_9e_5_apart_cut_by_a_cone_leaning_30_degrees_keeps_every_rule`,
//!   `seed_353000000014733_the_same_bore_and_cone_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000002444_a_shaft_cut_by_a_cone_across_then_bored_a_hair_inside_its_wall_2e_7_off_its_axis_keeps_every_rule`,
//!   `seed_354000000002444_the_same_cone_and_bore_keep_every_rule_through_the_application_s_body`,
//!   `seed_353000000008193_a_block_bored_along_its_length_tangent_to_two_faces_then_cut_by_a_cone_leaning_18_degrees_keeps_every_rule`,
//!   `seed_353000000008193_the_same_bore_and_cone_keep_every_rule_through_the_application_s_body`,
//!   `seed_354000000012842_a_block_cut_by_a_cone_leaning_45_degrees_then_bored_along_its_length_tangent_to_two_faces_keeps_every_rule`,
//!   `seed_354000000012842_the_same_cone_and_bore_keep_every_rule_through_the_application_s_body`;
//!   two in
//!   `crates/solid/tests/a_block_face_a_leaning_bore_touches_is_drawn_without_a_fold.rs`,
//!   by
//!   `seed_354000000000132_a_block_bored_by_a_cylinder_leaning_1e_3_degrees_tangent_to_two_faces_then_joined_to_a_post_keeps_every_rule`,
//!   `seed_354000000000132_the_same_bore_and_post_keep_every_rule_through_the_application_s_body`,
//!   `seed_352000000002266_a_shaft_cut_by_a_cone_across_then_bored_by_its_radius_1e_5_off_its_axis_keeps_every_rule`,
//!   `seed_352000000002266_the_same_cone_and_bore_keep_every_rule_through_the_application_s_body`;
//!   and 353000000013233 is declined, for the reason above —
//!   `seed_353000000013233_a_block_bored_at_45_degrees_tangent_to_two_faces_then_along_its_length_grazing_both_is_declined_as_unverified`,
//!   `seed_353000000013233_the_same_bores_are_declined_as_unverified_through_the_application_s_body`
//! - No draw regresses against `main`, seed by seed — no test: a campaign
//!   measurement, the walls sets 352000000000000, 353000000000000 and
//!   354000000000000 run on both kernels on `main` and on the branch and
//!   compared seed by seed, recorded in `docs/archive/exact-kernel-failures.md`
//!
//! The shrunk case of 353000000016959, two walls 6e-8 apart where a cone meets
//! them, is of the same family and is pinned under #755 in
//! `no_two_faces_fold_through_each_other_at_a_vertex_where_three_walls_meet.rs`.
//!
//! The twenty draws of #756 are the ones where the first attempt at #706 let
//! a pair of cylinders a hair off parallel through and the boolean answered
//! wrong. Both kernels answer each alike: fifteen are built at every step,
//! five are refused as unsupported at the step that makes the pair or crosses
//! it, the steps before it built. A refusal is excused by the scope rule, so
//! holding a draw to the rules says nothing of what was built: the pins below
//! name the step refused, or that none is.
//!
//! Refused because the body made with the pair let through does not pass the
//! boolean's own check, an edge not run once each way by its faces
//! (`brep/assembly.rs`): 352000000015043 and 354000000005984. Refused because
//! the drawing of the body, at a thousandth of its reach, leaves a face uncut
//! and is open: 352000000005489 beside a third wall, 354000000002444 and
//! 354000000006300 beside a cone.
//!
//! 354000000011715 is built as drawn, and refused shrunk: the shaft and the
//! bore of its radius are built, and the square bore across them is a tie of
//! the boolean's (`brep/overlay/partition.rs`).
//!
//! The draws too slow for the gate, 352000000010441, 354000000011715,
//! 354000000012842 and 354000000017912, were replayed by hand:
//! `docs/archive/exact-kernel-failures.md` says what each answered.
//!
//! Closes #756.
//! - Each seed above, with the decline lifted, is built and holds on both
//!   kernels, or is declined as unsupported for a reason recorded here — of
//!   those that came out unverified,
//!   `the_two_draws_whose_body_comes_out_unverified_are_built_up_to_the_pair_and_refused_as_unsupported`,
//!   `seed_353000000011653_as_drawn_is_built_at_every_step`;
//!   of those a face was left uncut in,
//!   `the_draws_of_a_pair_beside_a_third_wall_keep_every_rule_with_no_step_declined`,
//!   `the_draws_of_a_pair_beside_a_cone_keep_every_rule_with_no_step_declined`,
//!   `the_slower_draws_of_a_pair_beside_a_third_wall_or_a_cone_are_built_at_every_step`,
//!   `the_three_draws_whose_drawing_leaves_a_face_uncut_are_refused_as_unsupported`;
//!   of the triple point missed,
//!   `seed_352000000002028_as_drawn_is_built_at_every_step`
//! - The shrunk case of 354000000011715 is pinned, its last step refused —
//!   `seed_354000000011715_a_shaft_bored_by_its_radius_at_0_01_degrees_is_built_and_a_square_bore_across_them_is_refused_as_unsupported`
//! - No draw regresses against `main`, seed by seed — no test: a campaign
//!   measurement, and no kernel code changes here; the twenty draws, held on
//!   `main` by a decline, all hold on both kernels

#[allow(dead_code, unused_imports)]
mod random_solids;

use glam::DVec3;
use larissa_solid::brep::{Body, Declined, Surface};
use random_solids::{Application, Axis, Case, Exact, Kernel, Leaf, Outline, Plane, Section, Step};

/// What a leaf's wall is, as the pairs of #577 name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Cylinder,
    Elliptic,
    Cone,
}

fn kind_of(leaf: &Leaf) -> Kind {
    match (leaf, leaf.as_turned()) {
        (_, Some(turned)) if turned.section.slopes() => Kind::Cone,
        (
            Leaf::Prism {
                outline: Outline::Ellipse { .. },
                ..
            },
            _,
        ) => Kind::Elliptic,
        _ => Kind::Cylinder,
    }
}

fn axis_of(leaf: &Leaf) -> DVec3 {
    leaf.as_turned()
        .map_or_else(|| leaf.plane().normal(), |turned| turned.swept(1.0).along)
}

/// A tool against the start: what each wall is, and the sines of the angle
/// between their axes off parallel and off square.
#[derive(Clone, Copy, Debug)]
struct Pair {
    start: Kind,
    tool: Kind,
    off_parallel: f64,
    off_square: f64,
}

impl Pair {
    fn of(case: &Case, tool: &Leaf) -> Pair {
        let (one, other) = (axis_of(&case.start), axis_of(tool));
        Pair {
            start: kind_of(&case.start),
            tool: kind_of(tool),
            off_parallel: one.cross(other).length(),
            off_square: one.dot(other).abs(),
        }
    }

    fn is(&self, one: Kind, other: Kind) -> bool {
        (self.start, self.tool) == (one, other) || (self.start, self.tool) == (other, one)
    }

    fn skew(&self) -> bool {
        self.off_parallel > 1e-3 && self.off_square > 1e-3
    }
}

#[test]
fn the_draw_of_walls_at_any_angle_draws_every_pair_the_issue_names() {
    let cases: Vec<Case> = (0..400).map(Case::drawn_walls_at_any_angle).collect();
    let pairs: Vec<Pair> = cases
        .iter()
        .flat_map(|case| case.steps.iter().map(|step| Pair::of(case, &step.tool)))
        .collect();
    let count = |wanted: &dyn Fn(&Pair) -> bool| pairs.iter().filter(|pair| wanted(pair)).count();
    let families = [
        (
            "two cylinders at a skew angle",
            count(&|pair| pair.is(Kind::Cylinder, Kind::Cylinder) && pair.skew()),
        ),
        (
            "a cylinder against a cone",
            count(&|pair| pair.is(Kind::Cylinder, Kind::Cone)),
        ),
        (
            "two cones of other axes",
            count(&|pair| pair.is(Kind::Cone, Kind::Cone)),
        ),
        (
            "an elliptic wall against a cone",
            count(&|pair| pair.is(Kind::Elliptic, Kind::Cone)),
        ),
        (
            "an elliptic wall at a skew angle to a cylinder",
            count(&|pair| pair.is(Kind::Elliptic, Kind::Cylinder) && pair.skew()),
        ),
        (
            "a pair a hair off square",
            count(&|pair| pair.off_square > 0.0 && pair.off_square < 1e-3),
        ),
        (
            "a pair a hair off parallel",
            count(&|pair| pair.off_parallel > 0.0 && pair.off_parallel < 1e-3),
        ),
    ];
    for (family, drawn) in families {
        assert!(drawn >= 10, "{family}: {drawn} pairs in 400 cases");
    }
    let coned: Vec<&Case> = cases
        .iter()
        .filter(|case| !case.steps.is_empty())
        .filter(|case| case.leaves().any(|leaf| kind_of(leaf) == Kind::Cone))
        .collect();
    let asking = coned
        .iter()
        .filter(|case| case.asks_beyond_the_conics())
        .count();
    assert!(
        asking < coned.len(),
        "{asking} of {} cases with a cone ask beyond the conics: since #577 a cone \
         off its axis is built but where the kernel still declines it",
        coned.len()
    );
    let empty = cases.iter().filter(|case| case.steps.is_empty()).count();
    assert!(empty * 50 < cases.len(), "{empty} cases with no tool");
}

#[test]
fn random_walls_at_any_angle_keep_every_rule_on_the_exact_kernel() {
    let seeds: Vec<u64> = (0..16).collect();
    let weighed = random_solids::on_every_core(&seeds, |seed| {
        let case = Case::drawn_walls_at_any_angle(*seed);
        (random_solids::held_to_arithmetic(&case, &Exact), case)
    });
    for (seed, (measured, case)) in seeds.iter().zip(weighed) {
        assert!(measured.is_ok(), "seed {seed}: {measured:?}\n{case}");
    }
}

/// The case built on the exact kernel, step by step.
fn built(case: &Case) -> Body {
    let answered = |raised: Result<Body, Declined>| {
        raised.unwrap_or_else(|declined| panic!("the kernel answers: {declined:?}"))
    };
    let mut body = answered(Exact.raised(&case.start));
    for step in &case.steps {
        let tool = answered(Exact.raised(&step.tool));
        body = answered(Exact.combined(&body, &tool, step.mode));
    }
    body
}

/// Every pair of distinct walls of a body within a thousandth of square or
/// of parallel stands exactly so — there is at least one — and the step is
/// noted as nothing unstable: what decision 11 asks of walls a hair off.
fn laid_exactly(body: &Body) {
    let mut walls: Vec<Surface> = Vec::new();
    for face in body.listing().faces {
        if !walls.contains(&face.surface) {
            walls.push(face.surface);
        }
    }
    let axes: Vec<DVec3> = walls
        .iter()
        .filter_map(|wall| match wall {
            Surface::Cylinder(wall) => Some(wall.axis),
            Surface::Elliptic(wall) => Some(wall.axis),
            Surface::Cone(wall) => Some(wall.axis),
            _ => None,
        })
        .collect();
    let hairs: Vec<f64> = axes
        .iter()
        .enumerate()
        .flat_map(|(index, one)| {
            axes[index + 1..]
                .iter()
                .map(|other| one.cross(*other).length().min(one.dot(*other).abs()))
        })
        .filter(|sine| *sine < 1e-3)
        .collect();
    assert!(
        !hairs.is_empty() && hairs.iter().all(|sine| *sine == 0.0),
        "walls left a hair off: {hairs:?}"
    );
    assert_eq!(body.unstable(), None);
}

/// A pin 2e-8 degrees off square to a shaft, and a bore exactly parallel
/// to it a hair inside its wall: built crossed (`Uncrossed`) on the
/// campaign's seed 121233920451060, shrunk. In decision 11's band: laid
/// square, and sound.
#[test]
fn seed_121233920451060_a_pin_a_hair_off_square_beside_a_bore_a_hair_inside_the_wall_is_laid_square()
 {
    let case = Case::new(
        Leaf::prism(Plane::xy(0.0), Outline::circle([1.0, 1.0], 4.5), 7.0),
        vec![
            Step::add(Leaf::prism(
                Plane::tilted([-19.0, 1.0, 3.0], [0.0, 89.99999998, 0.0]),
                Outline::circle([-0.0, -3.0], 2.0),
                40.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.0, 1.000000013980673, -17.577453065133664],
                    [0.0, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.4999999),
                40.0516780926679,
            )),
        ],
    );
    laid_exactly(&built(&case));
    random_solids::holds_exactly(&case);
}

/// A shaft along X, a pin of its radius 2e-8 degrees off square through its
/// axis — two ellipses crossing at two nodes — and a bore 3e-7 degrees off,
/// a hair narrower and a hair aside: declined as a tie on the campaign's
/// seed 121233920454262, shrunk. In decision 11's band: laid square, and
/// sound.
#[test]
fn seed_121233920454262_two_walls_a_hair_off_square_a_hair_from_their_nodes_are_laid_square() {
    let case = Case::new(
        Leaf::prism(Plane::yz(-3.0), Outline::circle([2.0, -1.0], 4.5), 4.0),
        vec![
            Step::add(Leaf::prism(
                Plane::tilted(
                    [-1.0000000065769814, 2.0, -19.841664064126334],
                    [0.0, 2e-8, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.5),
                37.68332812825267,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-1.0000000986547224, 2.0, -19.841664064126334],
                    [0.0, 3e-7, 0.0],
                ),
                Outline::circle([-0.0, -1.999999987845058e-8], 4.49999998),
                37.68332812825267,
            )),
        ],
    );
    laid_exactly(&built(&case));
    random_solids::holds_exactly(&case);
}

/// A shaft along X, a pin and an elliptic boss on it 2e-8 and 4e-8 degrees
/// off square: declined as unverified through the application's body on
/// the campaign's seed 187613593885498, shrunk. In decision 11's band: laid
/// square on the exact kernel, and sound through the application's body.
#[test]
fn seed_187613593885498_a_pin_and_an_elliptic_boss_a_hair_off_square_are_laid_square_through_the_application_s_body()
 {
    let case = Case::new(
        Leaf::prism(
            Plane::yz(-120.0),
            Outline::circle([30.0, -45.0], 150.0),
            240.0,
        ),
        vec![
            Step::add(Leaf::prism(
                Plane::tilted([-0.0, 697.0, -45.0], [90.0, 2e-8, 0.0]),
                Outline::circle([-0.0, -90.0], 60.0),
                1335.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-0.0, 697.0, -45.0], [90.0, 4e-8, 0.0]),
                Outline::ellipse([-0.0, -91.0], [-60.0, 0.0], 30.0),
                1335.0,
            )),
        ],
    );
    laid_exactly(&built(&case));
    random_solids::holds_through_the_application(&case);
}

/// The case of the decision of #577: a shaft Ø20 eighty long about Z, cut
/// by another of its radius whose axis crosses its own at its middle,
/// leaning `degrees` off it.
fn nearly_coaxial(degrees: f64) -> Case {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Case::new(
        Leaf::prism(Plane::xy(-40.0), Outline::circle([0.0, 0.0], 10.0), 80.0),
        vec![Step::cut(Leaf::prism(
            Plane::tilted([0.0, 50.0 * sin, -50.0 * cos], [degrees, 0.0, 0.0]),
            Outline::circle([0.0, 0.0], 10.0),
            100.0,
        ))],
    )
}

/// What a kernel answers on a case: its body, or the first decline.
fn answered<K: Kernel>(case: &Case, kernel: &K) -> Result<K::Body, Declined> {
    let mut body = kernel.raised(&case.start)?;
    for step in &case.steps {
        let tool = kernel.raised(&step.tool)?;
        body = kernel.combined(&body, &tool, step.mode)?;
    }
    Ok(body)
}

/// The first step a kernel refuses, counted from one, and what it declines
/// it as; none where it builds them all.
fn first_refused<K: Kernel>(case: &Case, kernel: &K) -> Option<(usize, Declined)> {
    let raised = |leaf: &Leaf| {
        kernel
            .raised(leaf)
            .unwrap_or_else(|declined| panic!("a leaf is declined {declined:?}\n{case}"))
    };
    let mut body = raised(&case.start);
    for (index, step) in case.steps.iter().enumerate() {
        match kernel.combined(&body, &raised(&step.tool), step.mode) {
            Ok(made) => body = made,
            Err(declined) => return Some((index + 1, declined)),
        }
    }
    None
}

/// A case both kernels build up to the step counted `refused` from one, and
/// refuse there as unsupported, which the scope rule excuses.
fn refused_as_unsupported_at_step(case: &Case, refused: usize) {
    let refusal = Some((refused, Declined::Unsupported));
    let asked = "once this step is built, pin the case as holding every rule";
    assert_eq!(first_refused(case, &Exact), refusal, "{asked}\n{case}");
    assert_eq!(
        first_refused(case, &Application),
        refusal,
        "{asked}\n{case}"
    );
}

/// A case neither kernel refuses a step of: its rules are not read here.
fn built_at_every_step(case: &Case) {
    assert_eq!(first_refused(case, &Exact), None, "{case}");
    assert_eq!(first_refused(case, &Application), None, "{case}");
}

/// A case held to every rule on both kernels, no step of it excused.
fn keeps_every_rule_with_no_step_declined(case: &Case) {
    let exact = random_solids::held_to_arithmetic(case, &Exact)
        .unwrap_or_else(|flaw| panic!("on the exact kernel: {flaw:?}\n{case}"));
    assert_eq!(exact.declined, 0, "{case}");
    let applied = random_solids::held_to_arithmetic(case, &Application)
        .unwrap_or_else(|flaw| panic!("through the application's body: {flaw:?}\n{case}"));
    assert_eq!(applied.declined, 0, "{case}");
}

/// A case built up to its last step, and that step refused as unverified.
fn declined_as_unverified_at_its_last_step<K: Kernel>(case: &Case, kernel: &K) {
    let mut before = case.clone();
    before.steps.pop();
    assert_eq!(answered(&before, kernel).err(), None, "{before}");
    assert_eq!(
        answered(case, kernel).err(),
        Some(Declined::Unverified),
        "once this case is built, pin it as holding every rule\n{case}"
    );
}

/// A decline the scope rule excuses, and only as unsupported.
fn declined_along_a_stretch(case: &Case) {
    assert_eq!(
        answered(case, &Exact).err(),
        Some(Declined::Unsupported),
        "{case}"
    );
    assert!(case.asks_of_walls_along_a_stretch(), "{case}");
}

/// Two walls nearly parallel, leaning `degrees` off each other at the last
/// step, built on both kernels rather than excused, their triangles
/// uncrossed and every other rule kept, and the lean noted unstable.
fn built_uncrossed_and_noted_unstable(case: &Case, degrees: f64) {
    noted_unstable(case, degrees);
    random_solids::holds_exactly(case);
    random_solids::holds_through_the_application(case);
}

/// The same, the two walls leaning at the step counted `step` from one and
/// others following: a body notes its own last step's lean alone.
fn built_uncrossed_and_noted_unstable_at_step(case: &Case, step: usize, degrees: f64) {
    let mut leaning = case.clone();
    leaning.steps.truncate(step);
    noted_unstable(&leaning, degrees);
    assert_eq!(answered(case, &Exact).err(), None, "{case}");
    assert_eq!(answered(case, &Application).err(), None, "{case}");
    random_solids::holds_exactly(case);
    random_solids::holds_through_the_application(case);
}

/// A case both kernels answer, its last step noted as leaning `degrees`.
fn noted_unstable(case: &Case, degrees: f64) {
    let body = answered(case, &Exact).unwrap_or_else(|declined| panic!("{declined:?}\n{case}"));
    let unstable = body.unstable().expect("a lean in the band is noted");
    assert!(
        matches!(
            unstable.lean,
            larissa_solid::Lean::Abreast | larissa_solid::Lean::Square
        ),
        "the walls lean abreast, and the tool's wall off square to the part's \
         caps by as much: either is the step's least lean, {:?}\n{case}",
        unstable.lean
    );
    assert!(
        ((unstable.degrees - degrees) / degrees).abs() <= 1e-6,
        "noted {} degrees off, drawn {degrees}",
        unstable.degrees
    );
    let applied = answered(case, &Application).unwrap_or_else(|declined| {
        panic!("declined through the application: {declined:?}\n{case}")
    });
    assert!(
        Application.unstable(&applied),
        "the application's body notes the lean too\n{case}"
    );
}

#[test]
fn two_shafts_of_one_radius_crossing_nearly_coaxially_at_1e_5_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(&nearly_coaxial(1e-5), 1e-5);
}

#[test]
fn seed_214398260937555_a_bar_touching_an_elliptic_shaft_inside_leaning_1e_5_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(
                Plane::yz(-3.0),
                Outline::ellipse([0.0, -1.5], [1.0000000000000002, 1.7320508075688772], 2.5),
                6.0,
            ),
            vec![Step::add(Leaf::prism(
                Plane::tilted(
                    [12.159812390934299, 0.0, -1.500002122287628],
                    [0.0, -89.99999, 0.0],
                ),
                Outline::circle([0.0, 0.384848003542364], 2.0),
                24.319624781868974,
            ))],
        ),
        1e-5,
    );
}

#[test]
fn seed_175696479588841_two_posts_of_one_radius_crossing_at_1e_5_degrees_are_declined_as_unsupported()
 {
    declined_along_a_stretch(&Case::new(
        Leaf::prism(Plane::xz(-1.0), Outline::circle([-1.0, 1.0], 4.0), -5.5),
        vec![Step::cut(Leaf::prism(
            Plane::tilted(
                [-0.9999969317555717, 17.790913166907888, 0.9999999999999979],
                [90.0, -1e-5, 0.0],
            ),
            Outline::circle([-0.0, -0.0], 4.0),
            35.15949125081825,
        ))],
    ));
}

/// Seed 175696479588841's two posts of radius 4, the second's axis crossing
/// the first's leaning `degrees` off it.
fn posts_crossing_at(degrees: f64) -> Case {
    posts_from(Outline::circle([-1.0, 1.0], 4.0), Step::cut, degrees)
}

/// The same posts, the first of `outline`, the second taken by `step`: it
/// runs past the first's caps at both ends.
fn posts_from(outline: Outline, step: fn(Leaf) -> Step, degrees: f64) -> Case {
    let along = 17.790913166907888;
    Case::new(
        Leaf::prism(Plane::xz(-1.0), outline, -5.5),
        vec![step(Leaf::prism(
            Plane::tilted(
                [-1.0 + along * degrees.to_radians().tan(), along, 1.0],
                [90.0, -degrees, 0.0],
            ),
            Outline::circle([0.0, 0.0], 4.0),
            35.15949125081825,
        ))],
    )
}

#[test]
fn seed_224442167740434_two_posts_of_radius_22_5_crossing_at_1e_4_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(Plane::xy(-15.0), Outline::circle([-5.0, 5.0], 22.5), 40.0),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [-5.0, -46.33324094593226, -83.91178143552975],
                        [-30.0, 0.0, 0.0],
                    ),
                    Outline::circle([-0.0, -0.0], 10.0),
                    205.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [-4.999820813185955, 5.0, -97.66648189170816],
                        [0.0, -0.0001, 0.0],
                    ),
                    Outline::circle([0.0, 0.0], 22.5),
                    205.0,
                )),
            ],
        ),
        1e-4,
    );
}

/// A shaft of radius 4 turned about Y, cut by one of radius 6 turned about
/// a line five from it leaning `degrees`: their walls cross, the first's
/// inside the second's at one side and outside at the other (#577's
/// decision on walls a sliver past decision 11, from the slanted draw's seed
/// 134820673287757).
fn crossing_a_sliver_past_decision_11(degrees: f64) -> Case {
    Case::new(
        Leaf::turned(
            Plane::xy(0.0),
            Axis::second(0.0).backwards(),
            Section::bands(-8.0, &[[7.0, 0.0, 4.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::xy(0.0),
            Axis::second(5.0).leaning(-degrees),
            Section::bands(1.0, &[[4.0, 0.0, 6.0]]),
            360.0,
        ))],
    )
}

#[test]
fn two_shafts_crossing_at_1e_5_degrees_a_sliver_past_decision_11_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(&crossing_a_sliver_past_decision_11(1e-5), 1e-5);
}

#[test]
fn the_same_shafts_crossing_at_3e_5_degrees_are_built_and_keep_every_rule() {
    let case = crossing_a_sliver_past_decision_11(3e-5);
    let body = answered(&case, &Exact).unwrap_or_else(|declined| panic!("{declined:?}\n{case}"));
    let unstable = body.unstable().expect("a lean in the band is noted");
    assert!(
        matches!(
            unstable.lean,
            larissa_solid::Lean::Abreast | larissa_solid::Lean::Square
        ),
        "the walls lean abreast, and the tool's ends off square to the shaft's \
         axis by as much: either is the step's least lean, {:?}\n{case}",
        unstable.lean
    );
    assert!(
        ((unstable.degrees - 3e-5) / 3e-5).abs() <= 1e-6,
        "noted {} degrees off, drawn 3e-5",
        unstable.degrees
    );
    random_solids::holds_exactly(&case);
}

#[test]
fn seed_12099367009951_a_bore_crossing_a_post_s_wall_at_1e_5_degrees_is_built_uncrossed_and_noted_unstable()
 {
    let case = Case::new(
        Leaf::prism(Plane::xy(0.0), Outline::circle([3.0, 10.0], 5.0), 9.0),
        vec![Step::cut(Leaf::prism(
            Plane::tilted(
                [2.9999998254653297, 10.0, 3.4999900000000155],
                [0.0, 1e-5, 0.0],
            ),
            Outline::circle([4.5, 0.0], 1.5),
            6.0,
        ))],
    );
    built_uncrossed_and_noted_unstable(&case, 1e-5);
}

#[test]
fn seed_12099367018660_a_bore_drifting_across_its_line_of_touch_is_declined_and_excused() {
    declined_along_a_stretch(&Case::new(
        Leaf::prism(Plane::xz(30.0), Outline::circle([25.0, 0.0], 10.0), 38.0),
        vec![Step::cut(Leaf::prism(
            Plane::tilted(
                [25.0, 39.76081505401357, -5.000497607595171],
                [89.999, 0.0, 0.0],
            ),
            Outline::circle([-2.5, 5.0], 7.5),
            57.0,
        ))],
    ));
}

#[test]
fn seed_12099367023529_a_bore_in_a_rounded_corner_leaning_1e_5_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(
                Plane::xy(-1.0),
                Outline::rounded([7.0, 8.0], [9.0, 12.0], 1.0),
                9.0,
            ),
            vec![Step::cut(Leaf::prism(
                Plane::tilted([8.0, 10.0, -2.0], [0.0, -1e-5, 0.0]),
                Outline::circle([0.0, 0.5], 0.5),
                11.0,
            ))],
        ),
        1e-5,
    );
}

#[test]
fn seed_106731298824406_a_bore_at_75_degrees_through_a_pocket_s_wall_keeps_every_rule() {
    let case = Case::new(
        Leaf::prism(
            Plane::xy(1.0),
            Outline::rectangle([2.0, 5.0], [8.0, 12.0]),
            7.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::xy(8.5),
                Outline::circle([4.75, 8.25], 2.75),
                -1.5,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [0.0914323562073589, 8.25, 6.501740561960004],
                    [0.0, 75.0, 0.0],
                ),
                Outline::circle([0.0, -1.0], 1.0),
                10.0,
            )),
        ],
    );
    assert!(!case.asks_beyond_the_conics(), "{case}");
    assert!(answered(&case, &Exact).is_ok(), "{case}");
    random_solids::holds_exactly(&case);
}

/// The shaft of `nearly_coaxial`, cut by a bore of `radius` drawn with
/// `shaft` as its outline's first half-axis, its axis shifted `off` along X
/// and leaning `degrees` about it.
fn a_shaft_bored_nearly_coaxially(shaft: Outline, radius: f64, off: f64, degrees: f64) -> Case {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Case::new(
        Leaf::prism(Plane::xy(-40.0), shaft, 80.0),
        vec![Step::cut(Leaf::prism(
            Plane::tilted([off, 50.0 * sin, -50.0 * cos], [degrees, 0.0, 0.0]),
            Outline::circle([0.0, 0.0], radius),
            100.0,
        ))],
    )
}

/// Seed 318277455103234's block, from -11 to -1 along Y, bored by a pin of
/// radius 0.5 leaning 0.01°, then refilled by a bar of its radius square to
/// the block, from `from` along Y over `length` towards -Y.
fn block_bored_and_refilled(from: f64, length: f64) -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(-1.0),
            Outline::rectangle([-3.0, -4.0], [7.0, 2.0]),
            10.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.9966206426438418, 21.165917727536772, -1.0000000000000027],
                    [90.0, 0.01, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 0.5),
                39.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([2.0, from, -1.0], [90.0, 0.0, 0.0]),
                Outline::circle([-0.0, -0.0], 0.5),
                length,
            )),
        ],
    )
}

#[test]
fn the_same_shafts_crossing_at_1e_4_degrees_are_built_uncrossed_and_noted_unstable() {
    built_uncrossed_and_noted_unstable(&nearly_coaxial(1e-4), 1e-4);
}

#[test]
fn the_same_posts_crossing_at_3e_4_or_1e_4_degrees_are_built_uncrossed_and_noted_unstable() {
    built_uncrossed_and_noted_unstable(&posts_crossing_at(3e-4), 3e-4);
    built_uncrossed_and_noted_unstable(&posts_crossing_at(1e-4), 1e-4);
}

#[test]
fn two_posts_of_one_radius_crossing_nearly_coaxially_at_1e_3_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(&posts_crossing_at(1e-3), 1e-3);
}

#[test]
fn seed_224442167739556_two_shafts_of_radius_150_crossing_at_1e_4_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(
                Plane::xz(-60.0),
                Outline::circle([0.0, 30.0], 150.0),
                -300.0,
            ),
            vec![Step::cut(Leaf::prism(
                Plane::tilted(
                    [0.0, 753.7553595345719, 29.99877894105255],
                    [89.9999, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 150.0),
                1399.0,
            ))],
        ),
        1e-4,
    );
}

#[test]
fn seed_318277455102885_a_shaft_cut_by_a_bore_of_its_radius_at_0_001_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(Plane::xy(-15.0), Outline::circle([-5.0, 0.0], 15.0), 20.0),
            vec![Step::cut(Leaf::prism(
                Plane::tilted(
                    [-4.998832302166697, 0.0, -72.43055956539959],
                    [0.0, -0.001, 0.0],
                ),
                Outline::circle([0.0, 0.0], 15.0),
                134.0,
            ))],
        ),
        1e-3,
    );
}

#[test]
fn seed_331906274213776_a_shaft_cut_by_a_bore_of_its_radius_at_0_01_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(Plane::xy(0.0), Outline::circle([5.0, -10.0], 17.5), 20.0),
            vec![Step::cut(Leaf::prism(
                Plane::tilted(
                    [5.013244499249297, -10.0, -62.42770816231506],
                    [0.0, -0.01, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 17.5),
                152.0,
            ))],
        ),
        1e-2,
    );
}

#[test]
fn seed_331906274218763_a_shaft_cut_by_a_bore_of_its_radius_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(Plane::xy(0.0), Outline::circle([-1.0, 1.0], 5.0), 4.5),
            vec![Step::cut(Leaf::prism(
                Plane::tilted(
                    [-1.0, 1.000036374096411, -16.588113279919327],
                    [0.0001, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 5.0),
                42.0,
            ))],
        ),
        1e-4,
    );
}

#[test]
fn a_bore_a_hundredth_inside_a_shaft_s_wall_leaning_1e_4_degrees_never_meeting_it_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &a_shaft_bored_nearly_coaxially(Outline::circle([0.0, 0.0], 10.0), 9.99, 0.0, 1e-4),
        1e-4,
    );
}

#[test]
fn a_narrower_bore_off_the_axis_crossing_a_shaft_s_wall_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &a_shaft_bored_nearly_coaxially(Outline::circle([0.0, 0.0], 10.0), 9.99, 0.02, 1e-4),
        1e-4,
    );
}

#[test]
fn a_tube_cut_by_a_post_of_its_outer_radius_at_1e_3_degrees_is_built_uncrossed_and_noted_unstable()
{
    built_uncrossed_and_noted_unstable(
        &posts_from(Outline::ring([-1.0, 1.0], 4.0, 2.0), Step::cut, 1e-3),
        1e-3,
    );
}

#[test]
fn a_post_added_to_one_of_its_radius_at_1e_3_degrees_past_its_caps_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &posts_from(Outline::circle([-1.0, 1.0], 4.0), Step::add, 1e-3),
        1e-3,
    );
}

#[test]
fn the_same_bore_refilled_by_a_bar_ending_flush_on_both_faces_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(&block_bored_and_refilled(-1.0, 10.0), 1e-2);
}

#[test]
fn two_walls_closer_than_a_sag_are_drawn_uncrossed_and_closed_three_and_ten_times_coarser_than_the_campaigns()
 {
    for case in [
        nearly_coaxial(1e-4),
        posts_crossing_at(1e-3),
        posts_crossing_at(1e-4),
        posts_from(Outline::circle([-1.0, 1.0], 4.0), Step::add, 1e-3),
        Case::new(
            Leaf::prism(Plane::xy(-15.0), Outline::circle([-5.0, 0.0], 15.0), 20.0),
            vec![Step::cut(Leaf::prism(
                Plane::tilted(
                    [-4.998832302166697, 0.0, -72.43055956539959],
                    [0.0, -0.001, 0.0],
                ),
                Outline::circle([0.0, 0.0], 15.0),
                134.0,
            ))],
        ),
    ] {
        let body = built(&case);
        for share in [3e-3, 1e-2] {
            let tolerance = share * body.scale().reach();
            let triangles = body.triangles(tolerance);
            assert_eq!(
                larissa_solid::soundness::uncrossed(&triangles),
                Ok(()),
                "drawn within {tolerance}\n{case}"
            );
            assert_eq!(
                larissa_solid::soundness::closed(&triangles),
                Ok(()),
                "drawn within {tolerance}\n{case}"
            );
        }
    }
}

#[test]
fn an_elliptic_shaft_bored_round_closer_than_a_sag_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &a_shaft_bored_nearly_coaxially(
            Outline::ellipse([0.0, 0.0], [10.0, 0.0], 9.995),
            9.99,
            0.0,
            1e-4,
        ),
        1e-4,
    );
}

#[test]
fn seed_354000000003156_a_shaft_cut_by_a_cone_grazing_it_1e_5_degrees_off_square_is_built_uncrossed_and_noted_unstable()
 {
    let case = Case::new(
        Leaf::prism(Plane::xz(-1.0), Outline::circle([2.0, -2.0], 2.5), -6.5),
        vec![Step::cut(Leaf::turned(
            Plane::yz(3.25),
            Axis::second(2.2499996509341496).leaning(1e-5),
            Section::bands(-15.104686356149303, &[[26.209372712298546, 0.0, 0.0]])
                .sloping_to(&[[0.0, 2.5]]),
            360.0,
        ))],
    );
    let body = answered(&case, &Exact).unwrap_or_else(|declined| panic!("{declined:?}\n{case}"));
    let unstable = body.unstable().expect("a lean in the band is noted");
    assert_eq!(unstable.lean, larissa_solid::Lean::Across, "{case}");
    assert!(
        ((unstable.degrees - 1e-5) / 1e-5).abs() <= 1e-6,
        "noted {} degrees off, drawn 1e-5",
        unstable.degrees
    );
    assert_eq!(answered(&case, &Application).err(), None, "{case}");
    random_solids::holds_exactly(&case);
    random_solids::holds_through_the_application(&case);
}

#[test]
fn seed_318277455101196_two_shafts_of_one_radius_at_1e_4_degrees_bored_at_30_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable_at_step(
        &Case::new(
            Leaf::prism(
                Plane::xz(-30.0),
                Outline::circle([-60.0, 30.0], 60.0),
                -135.0,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted([-60.0, 381.0, 30.0], [90.0, -0.0001, 0.0]),
                    Outline::circle([0.0, 0.0], 60.0),
                    614.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted([-60.0, 161.0, -241.0], [30.0, 0.0, 0.0]),
                    Outline::circle([15.0, 0.0], 45.0),
                    614.0,
                )),
            ],
        ),
        1,
        1e-4,
    );
}

#[test]
fn seed_318277455100734_two_shafts_of_one_radius_at_0_05_degrees_beside_a_cut_at_45_degrees_are_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(
                Plane::xz(-10.0),
                Outline::circle([10.0, -10.0], 25.0),
                -25.0,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [84.10773177279917, 76.88443447046465, -10.000000000000016],
                        [90.0, -44.89323424388429, 0.0],
                    ),
                    Outline::circle([0.0, 0.0], 25.0),
                    210.0,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted(
                        [10.09162977409969, 112.16576409920087, -10.000000000000023],
                        [90.0, -0.05, 0.0],
                    ),
                    Outline::circle([-0.0, -0.0], 25.0),
                    210.0,
                )),
            ],
        ),
        0.05,
    );
}

#[test]
fn seed_318277455103234_a_bore_of_radius_0_5_at_0_01_degrees_refilled_by_a_bar_running_through_the_block_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(&block_bored_and_refilled(23.0, 39.0), 1e-2);
}

#[test]
fn seed_252118752294648_a_slot_s_end_crossing_a_turned_groove_at_1e_5_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &Case::new(
            Leaf::prism(
                Plane::xy(8.0),
                Outline::slot([1.5, 1.0], [1.5, -4.5], 1.0),
                -8.5,
            ),
            vec![
                Step::cut(Leaf::prism(
                    Plane::xy(7.9999999),
                    Outline::circle([1.0, 4.0], 4.0),
                    1.0,
                )),
                Step::cut(Leaf::turned(
                    Plane::xz(0.0),
                    Axis::second(0.0).leaning(-1e-5),
                    Section::bands(-3.0, &[[6.0, 3.0, 7.5]])
                        .with_holes(&[([-1.0, 5.5], [0.0, 7.0])]),
                    360.0,
                )),
            ],
        ),
        1e-5,
    );
}

#[test]
fn seed_3408641411362_a_rounded_corner_crossing_a_ring_s_wall_at_1e_5_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable_at_step(
        &Case::new(
            Leaf::prism(Plane::xy(7.0), Outline::ring([6.0, 6.0], 5.5, 2.0), 8.5),
            vec![
                Step::cut(Leaf::prism(
                    Plane::tilted([6.0, 0.4999999999999651, 15.5000002], [1e-5, 0.0, 0.0]),
                    Outline::rectangle([-6.0, -1.0], [6.0, 11.5]),
                    0.5,
                )),
                Step::add(Leaf::prism(
                    Plane::tilted(
                        [6.0, 0.5000001745328903, 14.500000200000017],
                        [1e-5, 0.0, 0.0],
                    ),
                    Outline::rounded([3.0, 1.0], [4.0, 5.5], 0.5),
                    0.4999999,
                )),
                Step::cut(Leaf::prism(
                    Plane::tilted([6.0, 6.0, 16.0], [30.0, 45.0, 0.0]),
                    Outline::rectangle([-7.5, -6.5], [7.5, 6.0]),
                    -7.5,
                )),
            ],
        ),
        2,
        1e-5,
    );
}

/// A block, a bore at 84°, and a bore 1.8e-8 off square to it: declined on
/// the tilted draw's seed 3408641393912, where decision 11 should lay the
/// two square and the kernel build them.
#[test]
fn seed_3408641393912_two_bores_a_hair_off_square_to_each_other_keep_every_rule() {
    let case = Case::new(
        Leaf::prism(
            Plane::xy(1.0),
            Outline::rectangle([1.0, -1.0], [9.0, 2.0]),
            3.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-0.4712399506834357, 0.5, 1.9512255678448192],
                    [0.0, 84.0, 0.0],
                ),
                Outline::circle([-1.0, -1.0], 0.5),
                11.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [4.75, 5.749999999999919, 2.499999083702142],
                    [89.99999, 0.0, 0.0],
                ),
                Outline::circle([0.0, 0.0], 1.0),
                11.0,
            )),
        ],
    );
    assert!(answered(&case, &Exact).is_ok(), "{case}");
    random_solids::holds_exactly(&case);
}

/// Two posts of radius 4.5, the second a ten-millionth wider and off, at
/// 45.5° to the first: two ellipses crossing at two nodes, a hair off;
/// built with a volume off the promise (seed 86751972229989, shrunk).
#[test]
fn seed_86751972229989_two_posts_of_one_radius_crossing_at_45_degrees_keep_every_rule() {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(Plane::yz(-1.0), Outline::circle([-1.0, -1.0], 4.5), 8.0),
        vec![Step::add(Leaf::prism(
            Plane::tilted([-10.0, -1.0, -16.0], [0.0, 44.489716596826945, 0.0]),
            Outline::circle([0.0, 1.000000002804313e-7], 4.5000001),
            41.06659275674582,
        ))],
    ));
}

fn a_shaft_with_a_post_a_thousandth_of_a_degree_off_touching_it_inside(cut: Option<Step>) -> Case {
    Case::new(
        Leaf::prism(Plane::yz(-5.0), Outline::circle([0.0, 7.5], 15.0), 23.0),
        cut.into_iter()
            .chain([Step::add(Leaf::prism(
                Plane::tilted(
                    [
                        -62.899457621699895,
                        0.0011872328530238138,
                        7.4999999999999964,
                    ],
                    [90.0, 89.999, 0.0],
                ),
                Outline::circle([-0.0, -7.4999899999999995], 7.5),
                136.0,
            ))])
            .collect(),
    )
}

/// A shaft of radius 15 about X joined to a post of half its radius leaning
/// 0.001° off it, touching it inside along its top: held on `main`, left
/// open beside the line they touch along by #706's second step (seed
/// 352000000014902, shrunk).
#[test]
fn seed_352000000014902_a_post_touching_a_shaft_inside_a_thousandth_of_a_degree_off_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_with_a_post_a_thousandth_of_a_degree_off_touching_it_inside(None),
    );
}

/// The same, a slot cut through the shaft first: answered on `main`,
/// refused through the application's body by #706's second step.
#[test]
fn seed_352000000014902_the_same_post_beside_a_slot_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &a_shaft_with_a_post_a_thousandth_of_a_degree_off_touching_it_inside(Some(Step::cut(
            Leaf::prism(
                Plane::xy(-51.0),
                Outline::rectangle([-5.0, 2.0], [5.0, 17.0]),
                136.0,
            ),
        ))),
    );
}

/// A shaft of radius 2.5 about Y bored by one of its radius two thousandths
/// off its axis, then across along Z, then by one of its radius at ten
/// degrees: on `main`, the third bore, snapped a few ulps onto its touch at
/// one meet, was taken for a surface the meet grazes at the vertex, and the
/// mesh opened on the exact kernel and crossed through the application's
/// body (seed 352000000000597, shrunk on #706's lift).
fn a_shaft_bored_by_its_radius_two_thousandths_off_its_axis_then_twice_more() -> Case {
    Case::new(
        Leaf::prism(Plane::xz(-0.5), Outline::circle([0.0, 1.0], 2.5), -6.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [
                        -0.002174372436540451,
                        14.708236243834666,
                        0.9999999999999983,
                    ],
                    [90.0, 0.0, 0.0],
                ),
                Outline::circle([0.0, 0.0], 2.5),
                25.0,
            )),
            Step::cut(Leaf::prism(
                Plane::xy(-8.0),
                Outline::circle([1.0, 0.0], 1.5),
                25.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([0.0, 16.0, -1.0], [79.89117639215662, 0.0, 0.0]),
                Outline::circle([0.0, 0.0], 2.5),
                25.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000000597_a_shaft_bored_by_its_radius_two_thousandths_off_its_axis_then_twice_more_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_bored_by_its_radius_two_thousandths_off_its_axis_then_twice_more(),
    );
}

#[test]
fn seed_352000000000597_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_bored_by_its_radius_two_thousandths_off_its_axis_then_twice_more(),
    );
}

/// A shaft of radius 4 about Z bored at 15° by one of radius 2, then by one
/// of its own radius leaning 1e-4° off it: the skew family #706's lift
/// reaches, built open on the lift where a third wall's snapped copy was
/// taken for another surface (seed 352000000002028, shrunk on the lift).
fn a_shaft_bored_at_15_degrees_then_by_its_radius_at_1e_4_degrees() -> Case {
    Case::new(
        Leaf::prism(Plane::xy(-3.0), Outline::circle([-1.5, 0.0], 4.0), 6.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-1.5, 4.608596227122955, -17.199515271193107],
                    [15.0, 0.0, 0.0],
                ),
                Outline::circle([-2.0, -0.0], 2.0),
                36.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-1.5, -3.107776633144674e-5, -19.273794477160152],
                    [-0.0001, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.0),
                36.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000002028_a_shaft_bored_at_15_degrees_then_by_its_radius_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable()
 {
    built_uncrossed_and_noted_unstable(
        &a_shaft_bored_at_15_degrees_then_by_its_radius_at_1e_4_degrees(),
        1e-4,
    );
}

/// A shaft of radius 20 bored by one of radius 7.5 at 80°, then by a cone
/// leaning 24°: held on `main`, drawn crossed on the exact kernel once a
/// wall's snapped copy is told for its own (seed 354000000005870).
#[test]
fn seed_354000000005870_a_shaft_bored_at_80_degrees_then_by_a_cone_leaning_24_degrees_is_drawn_uncrossed()
 {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(Plane::xz(-5.0), Outline::circle([10.0, 0.0], 20.0), -42.5),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [10.0, 110.5501270299569, -16.627656679617015],
                    [80.0, 0.0, 0.0],
                ),
                Outline::circle([12.499999999999998, 0.0], 7.5),
                191.50971698084905,
            )),
            Step::cut(Leaf::turned(
                Plane::xy(-1.0000000000000001e-7),
                Axis::first(11.797713146914639).leaning(24.0),
                Section::bands(-84.80849570536405, &[[191.50971698084905, 0.0, 5.0]])
                    .sloping_to(&[[0.0, 2.5]]),
                360.0,
            )),
        ],
    ));
}

/// An elliptic shaft of half-axes 90 and 75 bored by a round bore of radius
/// 75 a thousandth of a degree off parallel, touching its wall along a line:
/// held on `main`, drawn crossed once a wall's snapped copy is told for its
/// own (seed 354000000008476, shrunk).
fn an_elliptic_shaft_bored_round_along_its_wall_a_thousandth_of_a_degree_off() -> Case {
    Case::new(
        Leaf::prism(
            Plane::yz(-120.0),
            Outline::ellipse([-60.0, 0.0], [90.0, 0.0], 75.0),
            135.0,
        ),
        vec![Step::cut(Leaf::prism(
            Plane::tilted(
                [
                    322.91634560261997,
                    -59.99344774870274,
                    -2.0840884704471192e-14,
                ],
                [90.0, -89.999, 0.0],
            ),
            Outline::circle([-0.0, -0.0], 75.0),
            751.0,
        ))],
    )
}

#[test]
fn seed_354000000008476_an_elliptic_shaft_bored_round_along_its_wall_a_thousandth_of_a_degree_off_is_drawn_uncrossed()
 {
    random_solids::holds_exactly(
        &an_elliptic_shaft_bored_round_along_its_wall_a_thousandth_of_a_degree_off(),
    );
}

#[test]
fn seed_354000000008476_the_same_bore_is_drawn_uncrossed_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &an_elliptic_shaft_bored_round_along_its_wall_a_thousandth_of_a_degree_off(),
    );
}

/// A tube of radii 20 and 10 cut by an elliptic slot whose half-axis of 10
/// touches the tube's bore along a line, then by a turned band, then joined
/// to a post of radius 10 leaning about 38° off the tube's axis: held on
/// `main`, drawn crossed once a wall's snapped copy is told for its own
/// (seed 352000000007085).
fn a_tube_slotted_along_its_bore_banded_and_posted() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(-15.0),
            Outline::ring([0.0, 0.0], 20.0, 10.0),
            -42.5,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [0.0, -89.50485849042452, -3.342475995830307e-8],
                    [-89.99999998, 0.0, 0.0],
                ),
                Outline::ellipse([-1e-5, -0.0], [0.0, 5.0], 10.0),
                191.50971698084905,
            )),
            Step::cut(Leaf::turned(
                Plane::xy(1e-5),
                Axis::first(21.040500500744173).leaning(1e-7),
                Section::bands(-95.75485849042452, &[[191.50971698084905, 0.0, 2.5]]),
                360.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted(
                    [0.0, -68.71791358247505, -59.57184618267071],
                    [-51.528248972576364, 0.0, 0.0],
                ),
                Outline::circle([5.0000000000000004e-8, 0.0], 10.0),
                191.50971698084905,
            )),
        ],
    )
}

#[test]
fn seed_352000000007085_a_tube_slotted_along_its_bore_banded_and_posted_is_drawn_uncrossed() {
    random_solids::holds_exactly(&a_tube_slotted_along_its_bore_banded_and_posted());
}

#[test]
fn seed_352000000007085_the_same_tube_is_drawn_uncrossed_through_the_application_s_body() {
    random_solids::holds_through_the_application(&a_tube_slotted_along_its_bore_banded_and_posted());
}

/// A shaft of radius 17.5 about X bored by one of radius 17 at 75°, by one
/// of radius 5 at 30° set off so that it grazes, and by one of radius 10
/// square to it: held on `main`, drawn crossed near (5, -5, 7.5) on #759's
/// branch (seed 353000000013767, as drawn).
fn a_shaft_bored_three_times_one_bore_grazing() -> Case {
    Case::new(
        Leaf::prism(Plane::yz(-20.0), Outline::circle([-5.0, -10.0], 17.5), 50.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([-85.0, -5.0, -34.0], [0.0, 75.0, 0.0]),
                Outline::circle([0.0, 7.0], 17.0),
                186.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([51.0, 75.0, -10.0], [90.0, -30.0, 0.0]),
                Outline::circle([0.0, 12.4999999], 5.0),
                186.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([98.0, -5.0, -10.0], [90.0, -90.0, 0.0]),
                Outline::circle([0.0, 7.5], 10.0),
                186.0,
            )),
        ],
    )
}

#[test]
fn seed_353000000013767_a_shaft_bored_three_times_one_bore_grazing_is_drawn_uncrossed() {
    random_solids::holds_exactly(&a_shaft_bored_three_times_one_bore_grazing());
}

#[test]
fn seed_353000000013767_the_same_bores_are_drawn_uncrossed_through_the_application_s_body() {
    random_solids::holds_through_the_application(&a_shaft_bored_three_times_one_bore_grazing());
}

/// A cone of radius 4.5 tapering to its tip over 9 about Y, bored by a hole
/// of radius 2.577 standing a hundredth of a degree off square to the
/// plane it is raised on: held on `main`, drawn crossed on #762's branch
/// (seed 354000000005119, shrunk).
#[test]
fn seed_354000000005119_a_cone_bored_at_89_99_degrees_by_a_hole_of_radius_2_577_is_drawn_uncrossed()
{
    random_solids::holds_exactly(&Case::new(
        Leaf::turned(
            Plane::yz(-1.0),
            Axis::second(-1.0),
            Section::bands(-4.0, &[[9.0, 0.0, 4.5]]).sloping_to(&[[0.0, 0.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::prism(
            Plane::tilted(
                [-1.0, 18.16551555484623, -0.157462170794368],
                [89.99, 0.0, 0.0],
            ),
            Outline::circle([9.99999987845058e-9, 0.0], 2.5770585586338313),
            38.0,
        ))],
    ));
}

/// An elliptic shaft of half-axes 60 and 90 bored along its wall by a hole
/// of radius 15 leaning a ten-thousandth of a degree, six ten-millionths
/// inside the wall, then by a bore of radius 90 at 75°: held on `main`,
/// drawn crossed through the application's body on #762's branch (seed
/// 353000000010626, shrunk).
#[test]
fn seed_353000000010626_an_elliptic_shaft_bored_along_its_wall_a_hair_inside_then_across_at_75_degrees_is_drawn_uncrossed_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&Case::new(
        Leaf::prism(
            Plane::xy(-45.0),
            Outline::ellipse([0.0, -30.0], [-60.0, 0.0], 90.0),
            300.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([0.0, -30.0, -393.0], [0.0, -0.0001, 0.0]),
                Outline::circle([0.0, 74.9999994], 15.0),
                980.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-473.0, -30.0, -57.0], [0.0, 75.0, 0.0]),
                Outline::circle([0.0, 0.0], 90.0),
                980.0,
            )),
        ],
    ));
}

#[test]
fn seed_353000000010626_the_same_shaft_as_drawn_is_drawn_uncrossed_through_the_application_s_body()
{
    walls_seed_through_the_application(353000000010626);
}

/// An elliptic shaft of half-axes 25 and 20 bored at 24° by a hole a
/// hundredth wider than its minor half-axis, then across by a hole of radius
/// 7.5 and posted by a pin of that radius: held through the application's
/// body on #762's merge (seed 352000000014330, as drawn; its shrunk form
/// crosses there too).
#[test]
fn seed_352000000014330_an_elliptic_shaft_bored_at_24_degrees_a_hair_wider_than_it_then_across_and_posted_is_drawn_uncrossed_through_the_application_s_body()
 {
    walls_seed_through_the_application(352000000014330);
}

/// A shaft of radius 5 bored at 30° by a hole of its radius less a
/// ten-millionth, then posted by a pin of radius 5 a thousandth of a degree
/// off square: held through the application's body on #762's merge (seed
/// 352000000017007, shrunk).
#[test]
fn seed_352000000017007_a_shaft_bored_at_30_degrees_by_its_radius_then_posted_a_thousandth_of_a_degree_off_square_is_drawn_uncrossed_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&Case::new(
        Leaf::prism(Plane::xy(-4.0), Outline::circle([1.0, -1.0], 5.0), 9.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.0, -12.381527307120104, -19.21338356366461],
                    [-30.0, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.9999999),
                46.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted(
                    [1.0, -23.7630546107732, 0.4996027097491902],
                    [-89.999, 0.0, 0.0],
                ),
                Outline::circle([6e-8, 0.0], 5.0),
                46.0,
            )),
        ],
    ));
}

#[test]
fn seed_352000000017007_the_same_shaft_as_drawn_is_drawn_uncrossed_through_the_application_s_body()
{
    walls_seed_through_the_application(352000000017007);
}

/// A shaft of radius 2.5 about X bored by a hole of radius 3 at 75°, then
/// along its axis by a square of half-side 2.49999998, its sides a hair
/// inside the shaft's wall: a face went missing where a face along a meet
/// curve was boxed short of the wall (seed 353000000011653, shrunk; #775).
fn a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall() -> Case {
    Case::new(
        Leaf::prism(Plane::yz(-4.0), Outline::circle([2.0, -2.0], 2.5), 6.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([12.0, 6.0, -2.0], [0.0, -75.0, 0.0]),
                Outline::circle([-0.0, -0.0], 3.0),
                26.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([12.0, 2.0, -2.0], [0.0, -90.0, 0.0]),
                Outline::rectangle([-2.49999998, -2.49999998], [2.49999998, 2.49999998]),
                26.0,
            )),
        ],
    )
}

#[test]
fn seed_353000000011653_a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall(),
    );
}

#[test]
fn seed_353000000011653_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_bored_at_75_degrees_then_by_a_square_a_hair_inside_its_wall(),
    );
}

/// A shaft of radius 4 about Z cut across by a cone turned about X, then
/// joined along its axis to a square of half-side 3.99999994, its sides a
/// hair inside the shaft's wall: a face went missing where a face along a
/// meet curve was boxed short of the wall (seed 354000000006300, shrunk;
/// #775).
fn a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall() -> Case {
    Case::new(
        Leaf::prism(Plane::xy(-3.0), Outline::circle([-2.0, 1.0], 4.0), 9.0),
        vec![
            Step::cut(Leaf::turned(
                Plane::xy(1.0),
                Axis::first(0.0),
                Section::bands(-21.0, &[[39.0, 0.0, 0.0]]).sloping_to(&[[0.0, 3.0]]),
                360.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-2.0, 1.0, -16.0], [0.0, 0.0, 0.0]),
                Outline::rectangle([-3.99999994, -3.9999998199999998], [3.99999994, 4.00000006]),
                39.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000006300_a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall(),
    );
}

#[test]
fn seed_354000000006300_the_same_shaft_and_square_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_cut_by_a_cone_then_joined_to_a_square_a_hair_inside_its_wall(),
    );
}

/// A shaft of radius 4.5 about Z bored by a hole of radius 5 at 45°, then
/// along its axis by a square whose sides stand a hair from its wall: the
/// bore's face was boxed to x = 4.49966 where it reaches 4.5, beside a side
/// standing at x = 4.49999994, and went missing (seed 354000000017912,
/// shrunk; #775).
fn a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall() -> Case {
    Case::new(
        Leaf::prism(Plane::xy(-4.0), Outline::circle([0.0, -2.0], 4.5), 9.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([0.0, 16.0, -14.0], [45.0, 0.0, 0.0]),
                Outline::circle([-0.0, -0.0], 5.0),
                42.0,
            )),
            Step::cut(Leaf::prism(
                Plane::xy(-22.0),
                Outline::rectangle([-4.50000006, -4.5], [4.49999994, 4.5]),
                42.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000017912_a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall(),
    );
}

#[test]
fn seed_354000000017912_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_bored_at_45_degrees_then_by_a_square_a_hair_from_its_wall(),
    );
}

/// A shaft of radius 10 about Z bored by a hole of its radius a unit off its
/// axis and a hundredth of a micron aside, then cut by a cylinder of radius
/// 5 along Y touching the shaft exactly at a node, and the bore within the
/// tolerance, where the crescent's tip line crosses it (#776).
fn a_shaft_bored_a_unit_off_its_axis_then_cut_by_a_wall_touching_it_where_the_crescent_ends() -> Case
{
    Case::new(
        Leaf::prism(Plane::xy(0.0), Outline::circle([0.0, 0.0], 10.0), 20.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::xy(-10.0),
                Outline::circle([1e-8, 1.0], 10.0),
                40.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([5.0, 30.0, 10.0], [90.0, 0.0, 0.0]),
                Outline::circle([0.0, 0.0], 5.0),
                60.0,
            )),
        ],
    )
}

#[test]
fn a_shaft_bored_a_unit_off_its_axis_then_cut_by_a_wall_touching_it_where_the_crescent_ends_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_bored_a_unit_off_its_axis_then_cut_by_a_wall_touching_it_where_the_crescent_ends(),
    );
}

#[test]
fn the_same_shaft_bored_and_cut_where_the_crescent_ends_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(
        &a_shaft_bored_a_unit_off_its_axis_then_cut_by_a_wall_touching_it_where_the_crescent_ends(),
    );
}

/// A shaft of radius 5 about X bored by a hole of radius 5.00000002 along
/// it, 4e-3 off its axis, then joined to a post of radius 5 square to both:
/// refused as `Unverified` on both kernels (seed 352000000012683, shrunk;
/// #755, #776).
fn a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both()
-> Case {
    Case::new(
        Leaf::prism(Plane::yz(-2.0), Outline::circle([2.0, 2.0], 5.0), 7.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-20.232004258890136, 2.0, 1.9961987193624795],
                    [0.0, 90.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 5.00000002),
                44.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-0.0, 2.0, -20.0], [0.0, 0.0, 0.0]),
                Outline::circle([0.0, 0.0], 5.0),
                44.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000012683_a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both(
        ),
    );
}

#[test]
fn seed_352000000012683_the_same_bore_and_post_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_4e_3_apart_joined_to_a_post_of_its_radius_square_to_both(
        ),
    );
}

/// A shaft of radius 4 about X bored by a hole of its radius along it, two
/// hundredths off its axis, then joined to a post of radius 1 at 60°:
/// refused as `Unverified` on both kernels (seed 352000000009612, shrunk;
/// #755, #776).
fn a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees() -> Case {
    Case::new(
        Leaf::prism(Plane::yz(-4.0), Outline::circle([2.0, 2.0], 4.0), 6.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-18.829738931538614, 2.0, 1.984658779805846],
                    [0.0, 90.0, 0.0],
                ),
                Outline::circle([0.0, 1.0000000000000002e-8], 4.0),
                35.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-17.0, 2.0, -7.0], [0.0, 60.0, 0.0]),
                Outline::circle([-0.0, -3.0], 1.0),
                35.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000009612_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees(),
    );
}

#[test]
fn seed_352000000009612_the_same_bore_and_post_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_joined_to_a_post_at_60_degrees(),
    );
}

/// A shaft of radius 60 about Z bored by a hole of its radius along it, 0.35
/// off its axis, then by a hole of radius 15 square to both: refused as
/// `Unverified` on both kernels (seed 352000000014009, shrunk; #755, #776).
fn a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xy(-60.0),
            Outline::circle([-30.0, 45.0], 60.0),
            255.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-30.0, 45.34584451151275, -328.8085169467869],
                    [0.0, 0.0, 0.0],
                ),
                Outline::circle([3.0000000000000004e-7, 0.0], 60.0),
                793.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-30.0, 441.0, 53.0], [90.0, 0.0, 0.0]),
                Outline::circle([45.0, 0.0], 15.0),
                793.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000014009_a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius(),
    );
}

#[test]
fn seed_352000000014009_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_0_35_apart_bored_square_by_a_quarter_of_its_radius(),
    );
}

/// A shaft of radius 4.5 about Y bored by a hole of radius 4.50000001 along
/// it, two hundredths off its axis, then by a hole of radius 4.5 at 51°:
/// refused as `Unverified` on both kernels (seed 352000000005489, shrunk;
/// #755, #776).
fn a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees() -> Case {
    Case::new(
        Leaf::prism(Plane::xz(-3.0), Outline::circle([1.0, 2.0], 4.5), -4.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.0, 18.190425199614666, 1.9835575483632566],
                    [90.0, 0.0, 0.0],
                ),
                Outline::circle([-2.0000000000000004e-8, -0.0], 4.50000001),
                38.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([1.0, 14.0, -10.0], [51.0, 0.0, 0.0]),
                Outline::circle([0.0, 0.0], 4.5),
                38.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000005489_a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees(),
    );
}

#[test]
fn seed_352000000005489_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_two_hundredths_apart_bored_again_at_51_degrees(),
    );
}

/// A shaft of radius 105 about Y bored by a hole of radius 104.9999997
/// along it, 8e-4 off its axis, then by a hole of radius 105 at 45°:
/// refused as `Unverified` on both kernels (seed 352000000010441, shrunk;
/// #755, #776).
fn a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(-90.0),
            Outline::circle([60.0, -30.0], 105.0),
            -135.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [59.99919500449862, 477.80032043920227, -30.00000000000007],
                    [90.0, 0.0, 0.0],
                ),
                Outline::circle([0.0, 0.0], 104.99999970000002),
                922.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-283.0, 286.0, -30.0], [90.0, 45.0, 0.0]),
                Outline::circle([0.0, 0.0], 105.0),
                922.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000010441_a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees(),
    );
}

#[test]
fn seed_352000000010441_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_8e_4_apart_bored_again_at_45_degrees(),
    );
}

/// A shaft of radius 135 about Z bored by a hole of its radius along it, a
/// tenth off its axis, then by a hole of radius 135 at 75°: refused as
/// `Unverified` on both kernels (seed 354000000007504, shrunk; #755, #776).
fn a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xy(-105.0),
            Outline::circle([30.0, 45.0], 135.0),
            135.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [29.9005162331414, 45.0, -669.9025005773849],
                    [0.0, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -6.000000000000001e-7], 135.0),
                1140.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-521.0, 45.0, -185.0], [0.0, 75.0, 0.0]),
                Outline::circle([0.0, 0.0], 135.0),
                1140.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000007504_a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees(),
    );
}

#[test]
fn seed_354000000007504_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_a_tenth_apart_bored_again_at_75_degrees(),
    );
}

fn a_shaft_and_a_bore_of_its_radius_2e_5_apart_bored_again_at_30_degrees() -> Case {
    Case::new(
        Leaf::prism(Plane::xy(0.0), Outline::circle([2.0, -2.0], 2.0), 7.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.999979056048976, -2.0, -8.499999999981723],
                    [0.0, 0.0, 0.0],
                ),
                Outline::circle([0.0, 6e-8], 2.0),
                24.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-4.0, -2.0, -4.0], [0.0, 30.0, 0.0]),
                Outline::circle([-0.0, -0.0], 2.0),
                24.0,
            )),
        ],
    )
}

#[test]
fn seed_352000000000074_a_shaft_and_a_bore_of_its_radius_2e_5_apart_bored_again_at_30_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_and_a_bore_of_its_radius_2e_5_apart_bored_again_at_30_degrees(),
    );
}

#[test]
fn seed_352000000000074_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_and_a_bore_of_its_radius_2e_5_apart_bored_again_at_30_degrees(),
    );
}

fn a_block_bored_at_45_degrees_tangent_to_two_faces_then_along_its_length_grazing_both() -> Case {
    Case::new(
        Leaf::prism(
            Plane::xy(-20.0),
            Outline::rectangle([-28.0, -25.0], [18.0, 20.0]),
            48.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-80.59813009567057, -2.5, -71.84813009567056],
                    [0.0, 45.0, 0.0],
                ),
                Outline::circle([0.0, 0.0], 22.5),
                214.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-5.0, -2.498134035320324, -103.16190085505933],
                    [0.001, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 22.49999995),
                214.0,
            )),
        ],
    )
}

#[test]
fn seed_353000000013233_a_block_bored_at_45_degrees_tangent_to_two_faces_then_along_its_length_grazing_both_is_declined_as_unverified()
 {
    declined_as_unverified_at_its_last_step(
        &a_block_bored_at_45_degrees_tangent_to_two_faces_then_along_its_length_grazing_both(),
        &Exact,
    );
}

#[test]
fn seed_353000000013233_the_same_bores_are_declined_as_unverified_through_the_application_s_body() {
    declined_as_unverified_at_its_last_step(
        &a_block_bored_at_45_degrees_tangent_to_two_faces_then_along_its_length_grazing_both(),
        &Application,
    );
}

/// A block bored along Z by `bore`, then by an elliptic hole of half-axes 3
/// along X and 2, leaning 60° off the bore's axis, its axis `across` the
/// bore's along X, where the two walls face each other (#795).
fn a_block_bored_then_by_an_elliptic_hole_at_60_degrees(bore: Outline, across: f64) -> Case {
    Case::new(
        Leaf::prism(
            Plane::xy(0.0),
            Outline::rectangle([-15.0, -15.0], [15.0, 15.0]),
            20.0,
        ),
        vec![
            Step::cut(Leaf::prism(Plane::xy(-10.0), bore, 40.0)),
            Step::cut(Leaf::prism(
                Plane::tilted([across, 25.980762113533157, -5.0], [60.0, 0.0, 0.0]),
                Outline::ellipse([0.0, 0.0], [3.0, 0.0], 2.0),
                60.0,
            )),
        ],
    )
}

fn round_bore() -> (Outline, f64) {
    (Outline::circle([0.0, 0.0], 5.0), 5.0)
}

fn elliptic_bore() -> (Outline, f64) {
    (Outline::ellipse([0.0, 0.0], [4.0, 0.0], 2.5), 4.0)
}

/// The hole beside the bore, its wall `gap` short of touching the bore's
/// from outside: past the touch when `gap` is negative.
fn beside((bore, reach): (Outline, f64), gap: f64) -> Case {
    a_block_bored_then_by_an_elliptic_hole_at_60_degrees(bore, reach + 3.0 + gap)
}

/// The hole across the bore, its wall `gap` short of touching the bore's
/// from inside, at the node where the two loops they cross along would
/// meet: past the node when `gap` is negative.
fn within((bore, reach): (Outline, f64), gap: f64) -> Case {
    a_block_bored_then_by_an_elliptic_hole_at_60_degrees(bore, reach - 3.0 - gap)
}

fn round_bore_and_elliptic_hole(gap: f64) -> Case {
    beside(round_bore(), gap)
}

fn elliptic_bore_and_elliptic_hole(gap: f64) -> Case {
    beside(elliptic_bore(), gap)
}

#[test]
fn a_block_bored_round_then_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_the_bore_keeps_every_rule()
 {
    random_solids::holds_exactly(&round_bore_and_elliptic_hole(1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_short_of_the_round_bore_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&round_bore_and_elliptic_hole(1e-8));
}

#[test]
fn a_block_bored_round_then_by_an_elliptic_hole_at_60_degrees_breaking_into_the_bore_by_a_hair_keeps_every_rule()
 {
    random_solids::holds_exactly(&round_bore_and_elliptic_hole(-1e-8));
}

#[test]
fn the_same_elliptic_hole_breaking_into_the_round_bore_by_a_hair_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&round_bore_and_elliptic_hole(-1e-8));
}

#[test]
fn a_block_bored_elliptic_then_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_the_bore_keeps_every_rule()
 {
    random_solids::holds_exactly(&elliptic_bore_and_elliptic_hole(1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_short_of_the_elliptic_bore_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&elliptic_bore_and_elliptic_hole(1e-8));
}

#[test]
fn a_block_bored_elliptic_then_by_an_elliptic_hole_at_60_degrees_breaking_into_the_bore_by_a_hair_keeps_every_rule()
 {
    random_solids::holds_exactly(&elliptic_bore_and_elliptic_hole(-1e-8));
}

#[test]
fn the_same_elliptic_hole_breaking_into_the_elliptic_bore_by_a_hair_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&elliptic_bore_and_elliptic_hole(-1e-8));
}

#[test]
fn a_block_bored_round_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_touching_the_bore_inside_keeps_every_rule()
 {
    random_solids::holds_exactly(&within(round_bore(), 1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_short_of_touching_the_round_bore_inside_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&within(round_bore(), 1e-8));
}

#[test]
fn a_block_bored_round_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_past_touching_the_bore_inside_keeps_every_rule()
 {
    random_solids::holds_exactly(&within(round_bore(), -1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_past_touching_the_round_bore_inside_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&within(round_bore(), -1e-8));
}

#[test]
fn a_block_bored_elliptic_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_short_of_touching_the_bore_inside_keeps_every_rule()
 {
    random_solids::holds_exactly(&within(elliptic_bore(), 1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_short_of_touching_the_elliptic_bore_inside_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&within(elliptic_bore(), 1e-8));
}

#[test]
fn a_block_bored_elliptic_then_across_by_an_elliptic_hole_at_60_degrees_a_hair_past_touching_the_bore_inside_keeps_every_rule()
 {
    random_solids::holds_exactly(&within(elliptic_bore(), -1e-8));
}

#[test]
fn the_same_elliptic_hole_a_hair_past_touching_the_elliptic_bore_inside_keeps_every_rule_through_the_application_s_body()
 {
    random_solids::holds_through_the_application(&within(elliptic_bore(), -1e-8));
}

#[test]
fn seed_86751972219231_an_elliptic_shaft_with_a_skew_bore_and_a_skew_post_keeps_every_rule() {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(
            Plane::xz(-3.0),
            Outline::ellipse(
                [-1.0, -2.0],
                [-1.4546261850263216, -2.0332394501965996],
                4.0,
            ),
            -6.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([-14.0, 8.0, -2.0], [90.0, 60.0, 0.0]),
                Outline::circle([-0.0, -0.0], 3.0904469332988396),
                30.541573641595576,
            )),
            Step::add(Leaf::prism(
                Plane::tilted([-1.0, -6.0, -16.0], [-23.0, 0.0, 0.0]),
                Outline::circle([-0.0, -0.0], 4.0),
                31.0,
            )),
        ],
    ));
}

#[test]
#[ignore = "declined as a tie, the square bar standing a hair inside its touch: the owner keeps this decline, decision of 2026-11-06 written on #707"]
fn seed_86751972220241_a_post_a_square_bar_a_hair_from_its_touch_and_a_bar_at_15_degrees_keep_every_rule()
 {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(Plane::xy(-1.0), Outline::circle([2.0, -2.0], 4.0), 10.0),
        vec![
            Step::add(Leaf::prism(
                Plane::tilted([2.0, -22.0, 4.0], [-90.0, 0.0, 0.0]),
                Outline::circle([-7.99999994, -0.0], 4.0),
                40.0,
            )),
            Step::add(Leaf::prism(
                Plane::tilted(
                    [2.0, 3.2021771039504117, -15.414789261914457],
                    [15.0, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 4.0),
                40.0,
            )),
        ],
    ));
}

#[test]
fn seed_86751972222643_a_post_bored_square_by_a_hair_wider_bore_then_at_12_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(Plane::xy(-1.0), Outline::circle([-2.0, 1.0], 2.5), 4.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-2.0, -10.62403840463596, 1.4999999959424442],
                    [-90.0, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 2.50000006),
                23.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [-2.0, 3.4167734788384316, -9.870025276332276],
                    [12.0, 0.0, 0.0],
                ),
                Outline::circle([2.0, 0.0], 0.5),
                23.0,
            )),
        ],
    ));
}

#[test]
fn seed_86751972224624_a_post_cut_by_an_elliptic_bore_and_a_turned_one_at_skew_angles_keeps_every_rule()
 {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(
            Plane::xy(-60.0),
            Outline::circle([60.0, -60.0], 60.0),
            120.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([-89.0, -60.0, -258.0], [0.0, 30.0, 0.0]),
                Outline::ellipse([0.0, 26.5], [10.606601717798211, -10.606601717798217], 45.0),
                596.0,
            )),
            Step::cut(Leaf::turned(
                Plane::yz(30.0),
                Axis::second(-38.21177906001094).leaning(32.0),
                Section::bands(-257.0, &[[596.0, 0.0, 30.0]]),
                360.0,
            )),
        ],
    ));
}

/// A shaft of radius 135 cut by a bore 1e-3° off square to it, then by one
/// at 30°: once drawn crossed, at a node where two of the walls are tangent,
/// in the band near square (seed 86751972230062, shrunk).
fn a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees() -> Case {
    Case::new(
        Leaf::prism(
            Plane::yz(-30.0),
            Outline::circle([0.0, -30.0], 135.0),
            225.0,
        ),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted([83.0, 608.0, -30.0], [90.0, -0.001, 0.0]),
                Outline::circle([0.0, 90.0], 45.0),
                1216.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([386.0, 0.0, -557.0], [0.0, -30.0, 0.0]),
                Outline::circle([0.0, 0.0], 60.0),
                1216.0,
            )),
        ],
    )
}

#[test]
fn seed_86751972230062_a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees_keeps_every_rule()
 {
    random_solids::holds_exactly(
        &a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees(),
    );
}

#[test]
fn seed_86751972230062_the_same_bores_keep_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_cut_by_a_bore_1e_3_degrees_off_square_and_one_at_30_degrees(),
    );
}

/// A post of radius 2 bored square by a small bore, then by one of its
/// radius at 45° a hair off its axis: built open (seed 86751972230147,
/// shrunk).
#[test]
fn seed_86751972230147_a_post_bored_square_then_by_its_radius_at_45_degrees_keeps_every_rule() {
    random_solids::holds_exactly(&Case::new(
        Leaf::prism(Plane::xz(-2.5), Outline::circle([-2.0, 1.0], 2.0), -7.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::xy(1.0),
                Outline::circle([0.0, 0.0], 0.5),
                30.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([-2.0, -9.0, -9.0], [-45.0, 0.0, 0.0]),
                Outline::circle([2e-7, 0.0], 2.0),
                27.0,
            )),
        ],
    ));
}

/// Seeds of the walls-at-any-angle campaigns lane 3 of #577 left wrong,
/// each replayed from its draw as the campaign drew it: the exact kernel's,
/// or the application's body's.
fn walls_seed_on_the_exact_kernel(seed: u64) {
    random_solids::holds_exactly(&Case::drawn_walls_at_any_angle(seed));
}

fn walls_seed_through_the_application(seed: u64) {
    random_solids::holds_through_the_application(&Case::drawn_walls_at_any_angle(seed));
}

#[test]
fn seed_93075255850034_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850034);
}

#[test]
fn seed_93075255850115_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850115);
}

#[test]
fn seed_93075255850150_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850150);
}

#[test]
fn seed_93075255850326_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850326);
}

#[test]
fn seed_93075255850400_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850400);
}

#[test]
fn seed_93075255850402_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850402);
}

#[test]
fn seed_93075255850476_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850476);
}

#[test]
fn seed_93075255850694_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850694);
}

#[test]
fn seed_93075255850884_a_cone_face_is_drawn_uncrossed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850884);
}

#[test]
fn seed_25875769009446_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769009446);
}

#[test]
fn seed_25875769009839_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769009839);
}

#[test]
fn seed_25875769009854_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769009854);
}

#[test]
fn seed_25875769009915_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769009915);
}

#[test]
fn seed_25875769010058_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010058);
}

#[test]
fn seed_25875769010076_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010076);
}

#[test]
fn seed_25875769010112_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010112);
}

#[test]
fn seed_25875769010597_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010597);
}

#[test]
fn seed_25875769010603_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010603);
}

#[test]
fn seed_25875769010631_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010631);
}

#[test]
fn seed_25875769010654_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010654);
}

#[test]
fn seed_25875769010704_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010704);
}

#[test]
fn seed_25875769010757_a_cone_face_is_drawn_uncrossed_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010757);
}

#[test]
fn seed_93075255850420_a_cone_face_is_drawn_closed_on_the_exact_kernel() {
    walls_seed_on_the_exact_kernel(93075255850420);
}

#[test]
fn seed_93075255850420_the_same_cone_face_is_drawn_closed_through_the_application_s_body() {
    walls_seed_through_the_application(93075255850420);
}

#[test]
fn seed_25875769010357_is_answered_through_the_application_s_body() {
    walls_seed_through_the_application(25875769010357);
}

#[test]
fn seed_93075255850138_a_floor_against_a_cap_leaning_a_hair_keeps_every_rule() {
    walls_seed_on_the_exact_kernel(93075255850138);
}

/// Decision 11 turns the cone onto the shaft's axis under a sine of
/// `Scale::HAIR · eps / lever`, 20 · 1e-9 · 14.49 / 12.80 here: 1.297e-6°.
fn an_elliptic_shaft_bored_by_a_cone_leaning(degrees: f64) -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(-0.5),
            Outline::ellipse([-2.0, 2.0], [-2.0, 0.0], 3.5),
            -5.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::yz(-2.0),
            Axis::first(1.9999999965093416).leaning(degrees),
            Section::bands(-10.486832980505138, &[[24.973665961010276, 0.0, 1.5]])
                .sloping_to(&[[0.0, 2.0]]),
            360.0,
        ))],
    )
}

#[test]
fn seed_353000000005017_an_elliptic_shaft_bored_by_a_cone_leaning_1e_7_degrees_is_declined_and_excused()
 {
    let case = an_elliptic_shaft_bored_by_a_cone_leaning(1e-7);
    assert_eq!(
        answered(&case, &Exact).err(),
        Some(Declined::Unsupported),
        "{case}"
    );
    assert_eq!(
        answered(&case, &Application).err(),
        Some(Declined::Unsupported),
        "{case}"
    );
    assert!(
        case.asks_beyond_the_conics(),
        "the kernel lays the cone along the elliptic wall's axis and declines the \
         pair as coaxial, which the scope rule promises to excuse\n{case}"
    );
}

#[test]
fn the_same_bore_leaning_1_5e_6_degrees_past_what_decision_11_lays_is_built_and_not_excused() {
    let case = an_elliptic_shaft_bored_by_a_cone_leaning(1.5e-6);
    if let Err(declined) = answered(&case, &Exact) {
        panic!("the kernel builds a cone it does not lay coaxial: {declined:?}\n{case}");
    }
    assert!(
        !case.asks_beyond_the_conics(),
        "a pair the kernel builds is held to every rule, not excused\n{case}"
    );
}

#[test]
fn seed_353000000005017_as_drawn_is_counted_as_declined_on_both_kernels() {
    let case = Case::drawn_walls_at_any_angle(353000000005017);
    let exact = random_solids::held_to_arithmetic(&case, &Exact)
        .unwrap_or_else(|flaw| panic!("on the exact kernel: {flaw:?}\n{case}"));
    assert_eq!(exact.declined, 1, "{case}");
    let applied = random_solids::held_to_arithmetic(&case, &Application)
        .unwrap_or_else(|flaw| panic!("through the application's body: {flaw:?}\n{case}"));
    assert_eq!(applied.declined, 1, "{case}");
}

/// A shaft of radius 2, a bore of its radius leaning 0.01° off it, and a
/// square bore across them both (seed 354000000011715, shrunk on #706's first
/// lift, which declined it `Tie`).
fn a_shaft_bored_by_its_radius_at_0_01_degrees_then_by_a_square_across() -> Case {
    Case::new(
        Leaf::prism(Plane::xy(0.0), Outline::circle([1.0, 0.0], 2.0), 8.0),
        vec![
            Step::cut(Leaf::prism(
                Plane::tilted(
                    [1.0, 0.0022336652044738954, -8.356976263854044],
                    [0.01, 0.0, 0.0],
                ),
                Outline::circle([-0.0, -0.0], 2.0),
                26.0,
            )),
            Step::cut(Leaf::prism(
                Plane::tilted([1.0, 13.0, 4.0], [90.0, 0.0, 0.0]),
                Outline::rectangle([-2.0, -2.0], [2.0, 2.0]),
                26.0,
            )),
        ],
    )
}

#[test]
fn seed_354000000011715_a_shaft_bored_by_its_radius_at_0_01_degrees_is_built_and_a_square_bore_across_them_is_refused_as_unsupported()
 {
    let case = a_shaft_bored_by_its_radius_at_0_01_degrees_then_by_a_square_across();
    let mut the_pair = case.clone();
    the_pair.steps.truncate(1);
    built_uncrossed_and_noted_unstable(&the_pair, 0.01);
    refused_as_unsupported_at_step(&case, 2);
}

#[test]
fn the_two_draws_whose_body_comes_out_unverified_are_built_up_to_the_pair_and_refused_as_unsupported()
 {
    for seed in [352000000015043, 354000000005984] {
        refused_as_unsupported_at_step(&Case::drawn_walls_at_any_angle(seed), 2);
    }
}

#[test]
fn seed_353000000011653_as_drawn_is_built_at_every_step() {
    built_at_every_step(&Case::drawn_walls_at_any_angle(353000000011653));
}

#[test]
fn the_draws_of_a_pair_beside_a_third_wall_keep_every_rule_with_no_step_declined() {
    for seed in [352000000009612, 352000000014009, 354000000007504] {
        keeps_every_rule_with_no_step_declined(&Case::drawn_walls_at_any_angle(seed));
    }
}

#[test]
fn the_draws_of_a_pair_beside_a_cone_keep_every_rule_with_no_step_declined() {
    for seed in [353000000005193, 353000000014733] {
        keeps_every_rule_with_no_step_declined(&Case::drawn_walls_at_any_angle(seed));
    }
}

#[test]
fn the_slower_draws_of_a_pair_beside_a_third_wall_or_a_cone_are_built_at_every_step() {
    for seed in [
        352000000012683,
        352000000002266,
        353000000005461,
        353000000008193,
    ] {
        built_at_every_step(&Case::drawn_walls_at_any_angle(seed));
    }
}

#[test]
fn the_three_draws_whose_drawing_leaves_a_face_uncut_are_refused_as_unsupported() {
    for (seed, refused) in [
        (352000000005489, 3),
        (354000000002444, 2),
        (354000000006300, 2),
    ] {
        refused_as_unsupported_at_step(&Case::drawn_walls_at_any_angle(seed), refused);
    }
}

#[test]
fn seed_352000000002028_as_drawn_is_built_at_every_step() {
    built_at_every_step(&Case::drawn_walls_at_any_angle(352000000002028));
}

fn an_elliptic_shaft_60_long_bored_at_50_by_a_cone_leaning(radians: f64, crossing: f64) -> Case {
    Case::new(
        Leaf::prism(
            Plane::xz(0.0),
            Outline::ellipse([0.0, 0.0], [3.0, 0.0], 2.0),
            -60.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::yz(0.0),
            Axis::first(-crossing * radians.tan()).leaning(radians.to_degrees()),
            Section::bands(48.0, &[[4.0, 0.0, 1.5]]).sloping_to(&[[0.0, 2.5]]),
            360.0,
        ))],
    )
}

#[test]
fn a_cone_whose_axis_crosses_the_elliptic_wall_s_on_its_sketch_plane_far_from_the_cone_is_built_and_not_excused()
 {
    let case = an_elliptic_shaft_60_long_bored_at_50_by_a_cone_leaning(2.5e-7, 0.0);
    if let Err(declined) = answered(&case, &Exact) {
        panic!(
            "turned about the cone's middle, 50 from where the axes cross, the axes stand \
             1.25e-5 apart, ten hairs: not coaxial, and built: {declined:?}\n{case}"
        );
    }
    assert!(
        !case.asks_beyond_the_conics(),
        "the axes meet on the sketch plane, but the kernel reads them where it turns \
         the cone, ten hairs apart: a pair it builds is held to every rule\n{case}"
    );
}

#[test]
fn a_cone_whose_axis_crosses_the_elliptic_wall_s_at_the_cone_s_middle_is_declined_as_coaxial_and_excused()
 {
    let case = an_elliptic_shaft_60_long_bored_at_50_by_a_cone_leaning(2.5e-7, 50.0);
    assert_eq!(
        answered(&case, &Exact).err(),
        Some(Declined::Unsupported),
        "{case}"
    );
    assert_eq!(
        answered(&case, &Application).err(),
        Some(Declined::Unsupported),
        "{case}"
    );
    assert!(
        case.asks_beyond_the_conics(),
        "the axes stand ten hairs apart on the sketch plane, but meet where the kernel \
         turns the cone, which lays them coaxial and declines the pair\n{case}"
    );
}

fn a_cone_bored_along_its_axis_a_hair_beside_its_apex() -> Case {
    Case::new(
        Leaf::turned(
            Plane::xz(1.0),
            Axis::first(0.5),
            Section::bands(-1.0, &[[10.0, 0.0, 1.0]]).sloping_to(&[[0.0, 3.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::xz(0.0),
            Axis::first(0.5006544984761436),
            Section::bands(-12.0, &[[31.0, 0.0, 1.0]]),
            360.0,
        ))],
    )
}

#[test]
fn seed_354000000003214_a_cone_bored_along_its_axis_a_hair_beside_its_apex_keeps_every_rule() {
    random_solids::holds_exactly(&a_cone_bored_along_its_axis_a_hair_beside_its_apex());
}

#[test]
fn seed_354000000003214_the_same_bore_keeps_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_cone_bored_along_its_axis_a_hair_beside_its_apex(),
    );
}

#[test]
fn seed_354000000003214_the_same_cone_as_drawn_keeps_every_rule() {
    walls_seed_on_the_exact_kernel(354000000003214);
}

#[test]
fn seed_354000000003214_the_same_cone_as_drawn_keeps_every_rule_through_the_application_s_body() {
    walls_seed_through_the_application(354000000003214);
}

/// Its bore, a cone too, leaves through the point's flank beside the apex: the
/// step was declined for that until #711, and is built right only with the
/// narrow stretches of #577 read.
fn a_point_bored_by_a_slender_cone_beside_its_apex() -> Case {
    Case::new(
        Leaf::turned(
            Plane::xy(-1.0),
            Axis::first(-1.5),
            Section::bands(0.0, &[[7.5, 0.0, 0.0]]).sloping_to(&[[0.0, 5.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::xy(-2.2526553977427977),
            Axis::second(0.003983067137794782),
            Section::bands(-18.5, &[[34.0, 0.0, 1.0]]).sloping_to(&[[0.0, 1.5]]),
            360.0,
        ))],
    )
}

#[test]
fn seed_354000000017056_a_point_bored_by_a_slender_cone_beside_its_apex_is_built_and_keeps_every_rule()
 {
    let case = a_point_bored_by_a_slender_cone_beside_its_apex();
    assert_eq!(answered(&case, &Exact).err(), None, "{case}");
    assert_eq!(answered(&case, &Application).err(), None, "{case}");
    random_solids::holds_exactly(&case);
    random_solids::holds_through_the_application(&case);
}

fn a_shaft_pointed_out_of_the_box_bored_by_a_taper_through_its_point() -> Case {
    Case::new(
        Leaf::turned(
            Plane::xz(-30.0),
            Axis::first(0.0),
            Section::bands(-60.0, &[[300.0, 0.0, 150.0]]).sloping_to(&[[0.0, 120.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::xy(-45.0),
            Axis::first(-30.0).leaning(0.0001),
            Section::bands(-595.0, &[[1369.0, 0.0, 75.0]]).sloping_to(&[[0.0, 45.0]]),
            360.0,
        ))],
    )
}

#[test]
fn seed_352000000000590_a_rim_in_line_with_a_far_apex_keeps_every_rule() {
    random_solids::holds_exactly(
        &a_shaft_pointed_out_of_the_box_bored_by_a_taper_through_its_point(),
    );
}

#[test]
fn seed_352000000000590_the_same_rim_keeps_every_rule_through_the_application_s_body() {
    random_solids::holds_through_the_application(
        &a_shaft_pointed_out_of_the_box_bored_by_a_taper_through_its_point(),
    );
}

fn a_shaft_pointing_to_x_21_bored_by_a_hole_through_its_axis(radius: f64, degrees: f64) -> Case {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Case::new(
        Leaf::turned(
            Plane::xz(0.0),
            Axis::first(0.0),
            Section::bands(-5.0, &[[15.0, 0.0, 4.0]]).sloping_to(&[[0.0, 4.0 * 11.0 / 26.0]]),
            360.0,
        ),
        vec![Step::cut(Leaf::prism(
            Plane::yz(-9.0),
            Outline::circle([radius * cos, radius * sin], radius),
            22.0,
        ))],
    )
}

fn every_hole_through_the_axis_of_a_shaft_pointing_to_x_21_is_built_and_keeps_every_rule<
    K: Kernel,
>(
    kernel: &K,
) {
    let mut failures = Vec::new();
    for radius in [1.0, 1.7] {
        for degrees in [0.0, 37.0, 90.0, 143.0, 180.0, 200.0, 270.0, 311.0] {
            let case = a_shaft_pointing_to_x_21_bored_by_a_hole_through_its_axis(radius, degrees);
            match random_solids::held_to_arithmetic(&case, kernel) {
                Ok(measured) if measured.declined == 0 && measured.held > 0 => {}
                Ok(measured) => failures.push(format!(
                    "the hole of radius {radius} at {degrees}° was not built and held: {measured:?}"
                )),
                Err(flaw) => failures.push(format!(
                    "the hole of radius {radius} at {degrees}°: {:?} broke the rule: {flaw:?}",
                    flaw.rule()
                )),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_shaft_pointing_to_x_21_is_bored_through_its_axis_from_every_side_and_keeps_every_rule() {
    every_hole_through_the_axis_of_a_shaft_pointing_to_x_21_is_built_and_keeps_every_rule(&Exact);
}

#[test]
fn the_same_shaft_and_holes_keep_every_rule_through_the_application_s_body() {
    every_hole_through_the_axis_of_a_shaft_pointing_to_x_21_is_built_and_keeps_every_rule(
        &Application,
    );
}

/// The campaigns, compiled only when asked for — `--features campaigns` —
/// so that work on any other issue never pays for them.
#[cfg(feature = "campaigns")]
mod campaign {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use larissa_solid::soundness::{Check, Flaw};
    use random_solids::Application;
    use random_solids::campaigning::{
        Answering, BOWED, DECLINED, GRAZING, HELD, THIN, TIPS, UNSTABLE, campaign_over,
        shrunk_one_by_one, tally_conics,
    };

    use super::*;

    fn tallied(measured: random_solids::Measured) {
        HELD.fetch_add(measured.held, Ordering::Relaxed);
        GRAZING.fetch_add(measured.grazing, Ordering::Relaxed);
        TIPS.fetch_add(measured.through_a_tip, Ordering::Relaxed);
        DECLINED.fetch_add(measured.declined, Ordering::Relaxed);
        UNSTABLE.fetch_add(measured.unstable, Ordering::Relaxed);
        THIN.fetch_add(measured.thin, Ordering::Relaxed);
        BOWED.fetch_add(measured.bowed, Ordering::Relaxed);
    }

    fn exactly(case: &Case) -> Result<(), Flaw> {
        tallied(random_solids::held_to_arithmetic(case, &Exact)?);
        tally_conics(case);
        Ok(())
    }

    fn through_the_application(case: &Case) -> Result<(), Flaw> {
        tallied(random_solids::held_to_arithmetic(case, &Application)?);
        tally_conics(case);
        Ok(())
    }

    /// The case a seed stands for, with the seed written where a campaign
    /// that ends the program still leaves it to be read.
    fn drawn(seed: u64) -> Case {
        eprint!("\rseed {seed} ");
        Case::drawn_walls_at_any_angle(seed)
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_campaign_of_walls_at_any_angle_on_the_exact_kernel_keeps_every_rule() {
        campaign_over("walls at any angle", Answering::Exactly, drawn, exactly);
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_campaign_of_walls_at_any_angle_through_the_application_s_body_keeps_every_rule() {
        campaign_over(
            "walls at any angle",
            Answering::ThroughTheApplication,
            drawn,
            through_the_application,
        );
    }

    /// Each seed named in `CAO_TRIAGE_SEEDS`, commas between them, run again
    /// on the exact kernel — through the application's body when
    /// `CAO_TRIAGE_KERNEL` is `application` — shrunk while it still breaks
    /// the same rule, and printed as a test.
    #[test]
    #[ignore = "run by hand on the seeds a campaign named"]
    fn the_seeds_a_walls_campaign_named_are_shrunk_one_by_one() {
        let seeds: Vec<u64> = std::env::var("CAO_TRIAGE_SEEDS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|seed| seed.trim().parse().ok())
            .collect();
        let check: Check<Case> = match std::env::var("CAO_TRIAGE_KERNEL").as_deref() {
            Ok("application") => Arc::new(through_the_application),
            _ => Arc::new(exactly),
        };
        shrunk_one_by_one(seeds, Case::drawn_walls_at_any_angle, check);
    }
}
