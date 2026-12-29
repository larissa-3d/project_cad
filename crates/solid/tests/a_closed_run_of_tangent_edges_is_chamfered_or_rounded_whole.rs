//! A closed run of tangent edges, lines and arcs between a flat face and the
//! walls square to it — the outline of a block with rounded corners, the rim
//! of a pocket — chamfered or rounded whole from any one of its edges. Until
//! #1403 the kernel declined each of its edges `Unsupported`: a line for
//! running on tangentially into the next edge, an arc for being less than a
//! whole circle.
//!
//! Closes #1403.
//! - A block raised from a rounded rectangle, four lines and four arcs of
//!   radius `c`, and a fillet of `r < c` on one of its top edges, line or arc,
//!   gives the block's volume less that of the whole run, summed piece by
//!   piece (Pappus), to the kernel's billionth —
//!   `a_fillet_named_by_one_line_or_one_arc_of_a_rounded_block_s_top_rounds_the_whole_run`,
//!   `a_blend_of_a_rounded_block_is_built_at_every_size_of_block_up_to_just_under_its_corners_radius`
//!   and `a_blend_of_a_rounded_block_is_built_tilted_moved_or_raised_down`.
//!   Each face left is held to its own area besides
//! - A chamfer does the same, with its own closed forms —
//!   `a_chamfer_named_by_one_line_or_one_arc_of_a_rounded_block_s_top_cuts_the_whole_run`,
//!   and the two tests above, which lay both
//! - So does the rim of a pocket of that outline, whose corners are hollow,
//!   and an outline of other tangent lines and arcs: a slot, one with a hollow
//!   arc between two round ones —
//!   `a_blend_named_by_one_edge_of_a_rounded_pocket_s_rim_goes_round_the_whole_rim`,
//!   `a_blend_wider_than_the_hollow_corners_it_goes_round_is_built`,
//!   `a_blend_goes_round_a_slot_a_bracket_and_a_waisted_block_of_arcs_alone`
//!   and `a_blend_goes_round_the_rim_of_a_slot_a_bracket_and_a_waisted_pocket`
//! - The eight edges named together give the same body as one —
//!   `the_edges_of_a_run_named_together_give_the_body_one_of_them_gives`
//! - The step replays by name, also after the height of the block or the
//!   radius of its corners is changed — no test: not in this file, a history
//!   is `larissa_part`'s; held in
//!   `crates/part/tests/a_run_of_tangent_edges_is_replayed_by_the_name_of_one.rs`
//! - Each body is exact, closed and uncrossed, and is written to STEP and read
//!   back; a second step is made on it: a hole in its flat top, a blend of its
//!   bottom edge — every test here, by `Part::blended` of `tangent_runs`, and
//!   `a_rounded_block_blended_along_its_top_is_drilled_in_its_flat_top`,
//!   `a_rounded_block_blended_along_its_top_is_blended_along_its_foot` and
//!   `a_block_blended_along_a_pocket_s_rim_is_drilled_and_blended_again`
//!
//! Beside the criteria, a part that has something else, clear of the run, is
//! the ordinary one —
//! `a_blend_goes_round_a_plate_bored_at_its_corners_or_hollowed_from_below`,
//! and, found in the review of #1431, `a_blend_goes_round_a_plate_a_void_is_shut_in`.
//! What stands in the way of a run, and what stays declined, is held in
//! `a_run_of_tangent_edges_is_declined_rather_than_built_wrong.rs`.

mod step_reader;
mod tangent_runs;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::Contour;
use larissa_solid::{Body, EdgeName};

use tangent_runs::shut_in::VOIDS;
use tangent_runs::{
    BOTH, Blend, EXACT, Part, bracket, carried, ground, rounded, rounded_rectangle, slot, tool,
    waisted,
};

/// The block of the issue: 20 by 16 and 6 high, its corners rounded by 3, and
/// the value its edges are blended at.
const CORNER: f64 = 3.0;
const HIGH: f64 = 6.0;
const VALUE: f64 = 0.8;

fn block() -> Part {
    Part::block(ground(), rounded_rectangle([20.0, 16.0], CORNER), HIGH)
}

fn pocket(deep: f64) -> Part {
    Part::pocketed(ground(), rounded_rectangle([20.0, 16.0], CORNER), deep)
}

/// A blend of the whole run, named by each of its edges in turn.
fn named_by_each_edge(part: &Part, blend: Blend, value: f64, what: &str) {
    for run in 0..part.runs() {
        let what = format!("{what}, named by run {run}");
        part.blended(&[part.edge(run)], blend, value, &what);
    }
}

#[test]
fn a_fillet_named_by_one_line_or_one_arc_of_a_rounded_block_s_top_rounds_the_whole_run() {
    named_by_each_edge(&block(), Blend::Fillet, VALUE, "the rounded block");
}

#[test]
fn a_chamfer_named_by_one_line_or_one_arc_of_a_rounded_block_s_top_cuts_the_whole_run() {
    named_by_each_edge(&block(), Blend::Chamfer, VALUE, "the rounded block");
}

#[test]
fn a_blend_of_a_rounded_block_is_built_at_every_size_of_block_up_to_just_under_its_corners_radius()
{
    let each_its_own = rounded(
        &Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0)).corners,
        &[3.0, 1.0, 5.5, 2.25],
    );
    for (what, outline, high, value) in [
        (
            "200 by 120",
            rounded_rectangle([200.0, 120.0], 10.0),
            12.0,
            2.0,
        ),
        ("2 by 1.5", rounded_rectangle([2.0, 1.5], 0.3), 0.5, 0.1),
        (
            "20 by 16, a hair of a blend",
            rounded_rectangle([20.0, 16.0], CORNER),
            HIGH,
            0.01,
        ),
        (
            "20 by 16, almost its corners",
            rounded_rectangle([20.0, 16.0], CORNER),
            HIGH,
            2.99,
        ),
        (
            "33.3 by 21.7, corners of 0.7",
            rounded_rectangle([33.3, 21.7], 0.7),
            4.1,
            0.3,
        ),
        ("20 by 16, each corner its own", each_its_own, HIGH, VALUE),
    ] {
        let part = Part::block(ground(), outline, high);
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    value,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn a_blend_of_a_rounded_block_is_built_tilted_moved_or_raised_down() {
    let outline = rounded_rectangle([20.0, 16.0], CORNER);
    for (what, frame, high) in [
        (
            "turned 17° on the ground",
            carried(DVec3::Z, 17.0, DVec3::ZERO),
            HIGH,
        ),
        (
            "moved",
            carried(DVec3::Z, 0.0, DVec3::new(100.0, -40.0, 7.0)),
            HIGH,
        ),
        (
            "tilted",
            carried(DVec3::new(1.0, -2.0, 0.5), 38.0, DVec3::ZERO),
            HIGH,
        ),
        (
            "tilted and moved",
            carried(
                DVec3::new(-0.3, 1.0, 2.0),
                71.0,
                DVec3::new(-60.0, 25.0, 40.0),
            ),
            HIGH,
        ),
        ("raised down", ground(), -HIGH),
        (
            "tilted and raised down",
            carried(DVec3::new(2.0, 0.4, 1.0), 53.0, DVec3::new(3.0, 5.0, -8.0)),
            -HIGH,
        ),
    ] {
        let part = Part::block(frame, outline.clone(), high);
        for blend in BOTH {
            part.blended(&[part.edge(0)], blend, VALUE, &format!("{what}, a line"));
            let foot = part.turned_over();
            foot.blended(
                &[foot.edge(3)],
                blend,
                VALUE,
                &format!("{what}, an arc of its foot"),
            );
        }
    }
}

#[test]
fn a_blend_named_by_one_edge_of_a_rounded_pocket_s_rim_goes_round_the_whole_rim() {
    for (what, deep) in [("a pocket 4 deep", 4.0), ("a pocket through", 10.0)] {
        let part = pocket(deep);
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    VALUE,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn a_blend_wider_than_the_hollow_corners_it_goes_round_is_built() {
    let square = |radius: f64| rounded_rectangle([20.0, 16.0], radius);
    for (what, part, value) in [
        (
            "a pocket's corners of 1",
            Part::pocketed(ground(), square(1.0), 4.0),
            1.5,
        ),
        (
            "a pocket's corners of 1, as wide",
            Part::pocketed(ground(), square(1.0), 4.0),
            1.0,
        ),
        (
            "a bracket's hollow corner of 0.5",
            Part::block(ground(), bracket(0.5), HIGH),
            VALUE,
        ),
    ] {
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    value,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn a_blend_goes_round_a_slot_a_bracket_and_a_waisted_block_of_arcs_alone() {
    for (what, outline) in [
        ("a slot", slot()),
        ("a bracket", bracket(4.0)),
        ("a waisted block", waisted()),
    ] {
        let part = Part::block(ground(), outline, HIGH);
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    VALUE,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn a_blend_goes_round_the_rim_of_a_slot_a_bracket_and_a_waisted_pocket() {
    for (what, outline) in [
        ("a slot", slot()),
        ("a bracket", bracket(4.0)),
        ("a waisted pocket", waisted()),
    ] {
        let part = Part::pocketed(ground(), outline, 4.0);
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    VALUE,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn the_edges_of_a_run_named_together_give_the_body_one_of_them_gives() {
    for (what, part) in [("the block", block()), ("the pocket", pocket(4.0))] {
        for blend in BOTH {
            let alone = blend
                .on(&part.body, &[part.edge(0)], VALUE)
                .unwrap_or_else(|declined| panic!("{what}, {blend:?}: declined, {declined:?}"));
            let alone_drawn = drawn(&alone.body);
            let every = part.every_edge();
            let backwards: Vec<EdgeName> = every.iter().rev().cloned().collect();
            for (order, names) in [("in order", every), ("backwards", backwards)] {
                let what = format!("{what}, {blend:?} of its eight edges named {order}");
                let laid = blend
                    .on(&part.body, &names, VALUE)
                    .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
                assert_eq!((laid.asked, laid.taken), (VALUE, VALUE), "{what}");
                let volume = part.volume - part.taken_off(blend, VALUE);
                assert!(
                    (laid.body.volume() - volume).abs() <= EXACT * volume,
                    "{what}: it holds {}, where the arithmetic gives {volume}",
                    laid.body.volume()
                );
                let together = drawn(&laid.body);
                assert_eq!(together.len(), alone_drawn.len(), "{what}: its edges");
                for &[from, middle, to] in &together {
                    let at = |one: DVec3, other: DVec3| one.distance(other) < 1e-9;
                    assert!(
                        (alone_drawn.iter()).any(|&[start, half, end]| {
                            at(middle, half)
                                && (at(from, start) && at(to, end)
                                    || at(from, end) && at(to, start))
                        }),
                        "{what}: an edge from {from} by {middle} to {to}, which the body one \
                         name gives has not"
                    );
                }
                assert_eq!(
                    part.numbers_made(&laid.body).len(),
                    1,
                    "{what}: the faces laid answer to one number"
                );
            }
        }
    }
}

/// Where each edge of a body is drawn from, by its middle and to.
fn drawn(body: &Body) -> Vec<[DVec3; 3]> {
    (body.drawn_edges().into_iter())
        .map(|edge| {
            let middle = body.middle_of(&edge.name).expect("the edge has a middle");
            [edge.points[0], middle, edge.points[edge.points.len() - 1]]
        })
        .collect()
}

#[test]
fn a_rounded_block_blended_along_its_top_is_drilled_in_its_flat_top() {
    let part = block();
    for blend in BOTH {
        let blended = part.blended(&[part.edge(0)], blend, VALUE, "the block");
        for (where_, centre, radius) in [
            ("in the middle", DVec2::new(10.0, 8.0), 2.5),
            ("off the middle", DVec2::new(6.3, 9.1), 1.0),
            ("about a corner's axis", DVec2::splat(3.0), 1.0),
        ] {
            let what = format!("{blend:?} of the block, then a hole of {radius} {where_}");
            let drilled = blended.drilled(centre, radius);
            drilled.is_sound(&what);
            drilled.written(&what);
        }
    }
}

#[test]
fn a_rounded_block_blended_along_its_top_is_blended_along_its_foot() {
    let part = block();
    for first in BOTH {
        let blended = part.blended(&[part.edge(1)], first, VALUE, "the top");
        for second in BOTH {
            let foot = blended.turned_over();
            for (run, value) in [(0, VALUE), (5, 1.7)] {
                let what = format!("the top blended first, {first:?}, then its foot by run {run}");
                foot.blended(&[foot.edge(run)], second, value, &what);
            }
        }
    }
}

#[test]
fn a_block_blended_along_a_pocket_s_rim_is_drilled_and_blended_again() {
    let through = pocket(10.0);
    for blend in BOTH {
        let what = "the rim of a pocket through";
        let rimmed = through.blended(&[through.edge(0)], blend, VALUE, what);
        let drilled = rimmed.drilled(DVec2::new(-3.0, 8.0), 1.0);
        let what = format!("{blend:?} of {what}, then a hole beside it");
        drilled.is_sound(&what);
        drilled.written(&what);
        let far = drilled.turned_over();
        far.blended(
            &[far.edge(3)],
            blend,
            VALUE,
            &format!("{what}, its far rim"),
        );
    }
}

#[test]
fn a_blend_goes_round_a_plate_bored_at_its_corners_or_hollowed_from_below() {
    let bored = [
        [3.0, 3.0],
        [17.0, 3.0],
        [17.0, 13.0],
        [3.0, 13.0],
        [10.0, 8.0],
    ]
    .iter()
    .fold(block(), |part, &centre| part.drilled(centre.into(), 1.0));
    let mut hollowed = block();
    let within = rounded(
        &Contour::rectangle(DVec2::splat(1.0), DVec2::new(19.0, 15.0)).corners,
        &[2.0; 4],
    );
    let hollow = tool(&hollowed.body, ground(), within, [-1.0, 5.0]);
    hollowed.body = (hollowed.body.difference(&hollow)).expect("the block is hollowed");
    let (area, corners) = (18.0 * 14.0, (4.0 - PI) * 4.0);
    hollowed.volume -= (area - corners) * 5.0;
    hollowed.curved += TAU * 2.0 * 5.0;
    hollowed.holds_its_volume("the block hollowed from below");

    for (what, part) in [
        ("a plate bored at its corners and its middle", bored),
        (
            "a lid hollowed from below, its walls and its top 1 thick",
            hollowed,
        ),
    ] {
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(
                    &[part.edge(run)],
                    blend,
                    VALUE,
                    &format!("{what}, run {run}"),
                );
            }
        }
    }
}

#[test]
fn a_blend_goes_round_a_plate_a_void_is_shut_in() {
    let plate = Part::block(ground(), rounded_rectangle([40.0, 30.0], CORNER), 20.0);
    for void in VOIDS {
        let part = plate.around(void, DVec3::new(15.0, 6.0, 5.0));
        for blend in BOTH {
            part.blended(&[part.edge(0)], blend, 1.0, &format!("{void:?} shut in"));
        }
    }
}

#[test]
fn a_chamfered_run_whose_flats_answer_to_one_number_offers_a_drawing_no_plane() {
    for (what, part) in [("the block", block()), ("the pocket", pocket(4.0))] {
        for blend in BOTH {
            let laid = blend
                .on(&part.body, &[part.edge(0)], VALUE)
                .unwrap_or_else(|declined| panic!("{what}, {blend:?}: declined, {declined:?}"));
            let [run] = part.numbers_made(&laid.body)[..] else {
                panic!("{what}, {blend:?}: the faces laid answer to one number");
            };
            assert!(!laid.body.is_flat(run), "{what}, {blend:?}: it is not flat");
            assert_eq!(
                laid.body.plane_of(run),
                None,
                "{what}, {blend:?}: face {run} is not flat, and offers a plane"
            );
        }
    }
}
