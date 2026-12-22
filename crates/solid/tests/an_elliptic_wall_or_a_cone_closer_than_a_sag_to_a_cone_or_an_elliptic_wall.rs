//! The pairs of #720 that no cylinder is part of: two cones a hair off
//! parallel, an elliptic wall and a cone, two elliptic walls. Each stands
//! closer to the other than a chord's sag where they cross, is declined at the
//! first asking and let through at the second, and is built where its drawing
//! holds, as `an_elliptic_wall_or_a_cone_closer_than_a_sag_to_a_wall.rs` holds
//! them against a cylinder.
//!
//! The wall stands about Z, twenty tall, and the second leans towards X at the
//! leans of [`LEANS`], running past both its ends. Three pairs, each crossing
//! its own way: a cone narrowing from 5.01 to 4.99, crossed once round by a
//! cone 0.008 off its axis at mid-height, of radius 5 there and narrowing by
//! 0.003 for every unit along its axis; an elliptic shaft of half-axes 5.02
//! and 4.98 crossed once round by the same cone on the axis; and that shaft
//! crossed four times on every section, up the whole wall, by an elliptic
//! one of half-axes 5 along Y and 4.98.
//!
//! Two cones of one slope leaning that little are declined by a reason of
//! their own, and stay so at every lean tried, with the gate open and shut:
//! neither one's rulings meet the other in a true quadratic all round, which
//! the relation of two cones reads (`steady` in `meet/kept.rs`), so the pair
//! is unsupported before it is too near to build —
//! `two_cones_of_one_slope_a_hair_off_parallel_stay_declined_as_unsupported`.
//! A second cone narrowing 0.002 more for every unit along its axis is what
//! is built here.
//!
//! The volumes are those of `posts/mod.rs`: the arithmetic of each solid
//! alone and a quadrature of what the two share.

use larissa_solid::Declined;
use posts::{LEANS, Meeting, cone, elliptic_shaft, joined_and_cut, leaning_cone, leaning_ellipse};

mod posts;

#[test]
fn two_cones_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable() {
    for degrees in LEANS {
        joined_and_cut(
            &cone(5.01, 4.99),
            &leaning_cone(5.0, -0.003, 0.008, degrees),
            Meeting::Round,
            degrees,
        );
    }
}

#[test]
fn an_elliptic_shaft_and_a_leaning_cone_crossing_once_round_closer_than_a_sag_hold_their_volume_and_are_noted_unstable()
 {
    for degrees in LEANS {
        joined_and_cut(
            &elliptic_shaft(5.02, 4.98),
            &leaning_cone(5.0, -0.003, 0.0, degrees),
            Meeting::Round,
            degrees,
        );
    }
}

#[test]
fn two_elliptic_shafts_crossing_four_times_closer_than_a_sag_hold_their_volume_and_are_noted_unstable()
 {
    for degrees in LEANS {
        joined_and_cut(
            &elliptic_shaft(5.02, 4.98),
            &leaning_ellipse(5.0, 4.98, 0.0, degrees),
            Meeting::Upwards,
            degrees,
        );
    }
}

#[test]
fn two_cones_of_one_slope_a_hair_off_parallel_stay_declined_as_unsupported() {
    for degrees in LEANS {
        for off in [0.0, 0.008] {
            let (wall, leaning) = (cone(5.01, 4.99), leaning_cone(5.0, -0.001, off, degrees));
            for (what, answered) in [
                ("joined", wall.body.joined(&leaning.body)),
                ("joined the other way", leaning.body.joined(&wall.body)),
                ("cut", wall.body.cut_by(&leaning.body)),
                ("cut the other way", leaning.body.cut_by(&wall.body)),
            ] {
                assert_eq!(
                    answered.err(),
                    Some(Declined::Unsupported),
                    "the cones {what}, leaning {degrees} degrees, {off} off"
                );
            }
        }
    }
}
