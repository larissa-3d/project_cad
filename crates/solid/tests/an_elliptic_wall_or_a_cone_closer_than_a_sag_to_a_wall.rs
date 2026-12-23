//! An elliptic wall or a cone closer to a wall than a chord's sag, leaning a
//! hair off parallel to it or grazing it, is built where its drawing holds
//! (#720), as two cylinders are since #706.
//!
//! The boolean answers first with such a pair declined, and asked again with
//! it let through keeps the body only if its drawing, at a thousandth and at
//! two ten-thousandths of its reach, is whole, closed and uncrossed. Before
//! #720 only a pair of cylinders was let through, and every body here was
//! declined as unsupported.
//!
//! The wall stands about Z, twenty tall, and a cylinder of radius 5 runs past
//! both its ends, its axis leaning towards X at the leans of [`LEANS`]. A
//! chord's sag on it is some 0.024 at the coarsest drawing, and the two walls
//! stand within that of each other over a stretch round the curves they cross
//! along. Four pairs, each crossing its own way: an elliptic shaft of
//! half-axes 5.02 and 4.98, crossed four times on every section, up the whole
//! wall; a cone narrowing from 5.01 to 4.99, crossed up two sides by a
//! cylinder 0.03 off its axis at mid-height; one narrowing from 5.02 to 4.98,
//! crossed once round by a cylinder 0.008 off it, along a loop that climbs a
//! good part of the wall; and a taper from 6 to 4, crossed once round and
//! within a sag of the cylinder on a narrow band alone.
//!
//! The volumes are the arithmetic of each solid alone and a quadrature of
//! what the two share, written apart from the kernel in `posts/mod.rs`: half
//! the square of the nearer wall's distance from the Z axis, over the turn and
//! the height, cut where the walls cross. It is smooth between two cuts, so
//! Gauss's rule and the trapezoids round the turn converge geometrically.
//!
//! Where the body is not built, the reason is the drawing's: asked a second
//! time with the pair let through, the step makes a body that is open, or
//! crossed as well, at a thousandth of its reach, and the gate in
//! `combine/doubt.rs` refuses it. Shut, a shaft of half-axes 5.2 and 5 bored
//! square across, then by a bore of radius 5 leaning a ten-thousandth of a
//! degree, comes out open at both drawings; a cone narrowing from 5.01 to
//! 4.99 bored so, open and crossed. The pins are in
//! `brep/combine/tests/doubt.rs`, each beside the same shaft and bore built
//! where the second bore leans a thousandth or a hundredth of a degree off, which
//! shows the pair is let through.
//!
//! Closes #720.
//! - An elliptic wall and a cylinder nearly parallel closer than a sag are
//!   built, uncrossed and noted unstable, or stay declined by a reason
//!   recorded here —
//!   `an_elliptic_shaft_and_a_leaning_cylinder_crossing_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`;
//!   in `random_walls_at_any_angle.rs`, the two pins that asserted the decline
//!   before, now built,
//!   `seed_214398260937555_a_bar_touching_an_elliptic_shaft_inside_leaning_1e_5_degrees_is_built_uncrossed_and_noted_unstable`
//!   and
//!   `an_elliptic_shaft_bored_round_closer_than_a_sag_at_1e_4_degrees_is_built_uncrossed_and_noted_unstable`;
//!   two elliptic walls, and an elliptic wall and a cone, in
//!   `an_elliptic_wall_or_a_cone_closer_than_a_sag_to_a_cone_or_an_elliptic_wall.rs`,
//!   `two_elliptic_shafts_crossing_four_times_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`
//!   and
//!   `an_elliptic_shaft_and_a_leaning_cone_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`;
//!   declined where the drawing is open, in `brep/combine/tests/doubt.rs`,
//!   `an_elliptic_shaft_and_a_bore_let_through_whose_drawing_crosses_stay_declined_as_unsupported`
//!   beside
//!   `the_same_elliptic_shaft_is_built_where_its_second_bore_leans_ten_times_as_much`
//! - The same for a cone and a wall, `grazing` included — a cone and a
//!   cylinder, in this file,
//!   `a_cone_and_a_leaning_cylinder_crossing_up_two_sides_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`,
//!   `a_cone_and_a_leaning_cylinder_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`
//!   and
//!   `a_taper_and_a_leaning_cylinder_crossing_once_round_hold_their_volume_and_are_noted_unstable`;
//!   two cones, in the file of the pairs above,
//!   `two_cones_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable`,
//!   and two of one slope, which the relation declines whatever the gate says,
//!   `two_cones_of_one_slope_a_hair_off_parallel_stay_declined_as_unsupported`;
//!   declined where the drawing is open and crossed, in
//!   `brep/combine/tests/doubt.rs`,
//!   `a_cone_and_a_bore_let_through_whose_drawing_crosses_stay_declined_as_unsupported`
//!   beside
//!   `the_same_cone_is_built_where_its_second_bore_leans_a_hundred_times_as_much`;
//!   grazing a wall it meets, a frustum and a rod, in
//!   `a_wall_against_a_cone_at_any_angle.rs`,
//!   `a_frustum_joined_to_or_cut_by_a_rod_grazing_its_wall_inside_its_face_holds_its_volume`
//!   and
//!   `a_rod_joined_to_or_cut_by_a_frustum_whose_wall_grazes_it_inside_its_face_holds_its_volume`;
//!   the drawn seed 354000000003156, a shaft cut by a cone grazing it, in
//!   `random_walls_at_any_angle.rs`,
//!   `seed_354000000003156_a_shaft_cut_by_a_cone_grazing_it_1e_5_degrees_off_square_is_built_uncrossed_and_noted_unstable`;
//!   a fillet's round at the foot of a drafted slot, in
//!   `a_chamfer_and_a_fillet_fill_a_concave_edge_up_to_a_curved_end.rs`,
//!   `a_fillet_at_the_foot_of_a_slot_s_drafted_wall_is_trimmed_flush_on_a_drafted_round_end_that_turns_in_by_half_a_degree`
//!   built, and
//!   `a_fillet_near_half_the_slot_s_width_on_a_drafted_round_end_that_turns_in_by_half_a_degree_is_declined_though_its_prism_joins`
//!   declined by the fill's own check; grazing a wall it never meets, a cone
//!   and a rod beside its flank, in `brep/combine/tests/doubt.rs`,
//!   `a_cone_and_a_rod_closer_than_a_chord_s_sag_without_meeting_are_let_through_and_hold_their_volume`
//!   beside
//!   `the_same_rod_further_than_a_chord_s_sag_from_the_cone_is_built_without_being_let_through`.
//!   The rod and the round lean off nothing, and are noted nothing
//! - No draw regresses against `main` — no test: a campaign fails on any
//!   finding, so it is measured by hand, the draws run on `main` and on the
//!   branch over the same seeds and compared seed by seed, the counts on the
//!   pull request

use posts::{LEANS, Meeting, cone, elliptic_shaft, joined_and_cut, leaning_cylinder};

mod posts;

#[test]
fn an_elliptic_shaft_and_a_leaning_cylinder_crossing_closer_than_a_sag_hold_their_volume_and_are_noted_unstable()
 {
    for degrees in LEANS {
        joined_and_cut(
            &elliptic_shaft(5.02, 4.98),
            &leaning_cylinder(5.0, 0.0, degrees),
            Meeting::Upwards,
            degrees,
        );
    }
}

#[test]
fn a_cone_and_a_leaning_cylinder_crossing_up_two_sides_closer_than_a_sag_hold_their_volume_and_are_noted_unstable()
 {
    for degrees in LEANS {
        joined_and_cut(
            &cone(5.01, 4.99),
            &leaning_cylinder(5.0, 0.03, degrees),
            Meeting::Upwards,
            degrees,
        );
    }
}

#[test]
fn a_cone_and_a_leaning_cylinder_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable()
 {
    for degrees in LEANS {
        joined_and_cut(
            &cone(5.02, 4.98),
            &leaning_cylinder(5.0, 0.008, degrees),
            Meeting::Round,
            degrees,
        );
    }
}

#[test]
fn a_taper_and_a_leaning_cylinder_crossing_once_round_hold_their_volume_and_are_noted_unstable() {
    for degrees in LEANS {
        joined_and_cut(
            &cone(6.0, 4.0),
            &leaning_cylinder(5.0, 0.0, degrees),
            Meeting::Round,
            degrees,
        );
    }
}
