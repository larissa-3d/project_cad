//! What a chamfer or a fillet of a run of tangent edges must not break
//! (#1403): a run with something else of the part in its way is declined, or
//! built at the volume the arithmetic leaves, never built wrong; and a value
//! as large as a corner it takes matter from, a run that does not close, one
//! to be filled, and an edge ending where a sharp third edge ends or more than
//! three edges do stay declined `Unsupported`. The criteria are transcribed in
//! `a_closed_run_of_tangent_edges_is_chamfered_or_rounded_whole.rs`.

mod step_reader;
mod tangent_runs;

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::{Declined, EdgeName};

use tangent_runs::in_the_way::{
    Cut, beside_the_corner, beside_the_front, block_less, bossed, declined_or_built_right,
    measured, never_wrong, on_the_diagonal,
};
use tangent_runs::{
    BOTH, Part, bracket, circle, ground, rounded, rounded_rectangle, slot, square, tool, waisted,
};

const VALUE: f64 = 0.8;
const HIGH: f64 = 6.0;

fn cut(outline: Contour, span: [f64; 2]) -> Cut {
    Cut { outline, span }
}

/// Holds both blends of `value` declined `Unsupported` on `edges`, named in
/// one step.
fn both_declined(part: &Part, edges: &[EdgeName], value: f64, what: &str) {
    for blend in BOTH {
        let laid = blend.on(&part.body, edges, value);
        assert!(
            matches!(laid, Err(Declined::Unsupported)),
            "{what}, {blend:?} of {value}: {}",
            match laid {
                Ok(laid) => format!(
                    "built at {}, holding {} of {}",
                    laid.taken,
                    laid.body.volume(),
                    part.body.volume()
                ),
                Err(declined) => format!("declined {declined:?}"),
            }
        );
    }
}

/// Holds both blends of `value` declined on every edge of the run alone, and
/// on all of them together.
fn no_edge_blended(part: &Part, value: f64, what: &str) {
    for run in 0..part.runs() {
        both_declined(
            part,
            &[part.edge(run)],
            value,
            &format!("{what}, run {run}"),
        );
    }
    both_declined(
        part,
        &part.every_edge(),
        value,
        &format!("{what}, every run"),
    );
}

#[test]
fn the_matter_a_run_gives_piece_by_piece_is_what_a_grid_over_the_plan_measures() {
    for (what, outline) in [
        ("a rounded rectangle", rounded_rectangle([20.0, 16.0], 3.0)),
        ("a slot", slot()),
        ("a bracket", bracket(4.0)),
        ("a waisted outline", waisted()),
    ] {
        for part in [
            Part::block(ground(), outline.clone(), HIGH),
            Part::pocketed(ground(), outline, 4.0),
        ] {
            for blend in BOTH {
                let (summed, grid) = (part.taken_off(blend, 1.6), measured(&part, blend, 1.6));
                assert!(
                    (summed - grid).abs() <= 1e-3 * summed,
                    "{what}, inside {}, {blend:?}: {summed} run by run, {grid} off the grid",
                    part.inside
                );
            }
        }
    }
}

#[test]
fn a_run_a_bore_bites_into_or_touches_is_declined_or_built_right() {
    let through = [-1.0, HIGH + 1.0];
    for (what, centre, radius) in [
        (
            "a bore over the front's set-back",
            DVec2::new(8.3, 1.0),
            0.5,
        ),
        ("a bore over a corner's set-back", on_the_diagonal(1.0), 0.5),
        (
            "a bore touching the front's set-back",
            DVec2::new(8.3, 1.3),
            0.5,
        ),
        (
            "a bore touching a corner's set-back",
            on_the_diagonal(1.3),
            0.5,
        ),
        (
            "a bore a hair from the front's set-back",
            DVec2::new(8.3, 1.3 + 1e-8),
            0.5,
        ),
        (
            "a bore over a corner and both sides beside it",
            DVec2::splat(3.0),
            2.5,
        ),
        (
            "a bore within the front's set-back",
            DVec2::new(8.3, 0.4),
            0.2,
        ),
    ] {
        declined_or_built_right(what, &[cut(circle(centre, radius), through)]);
    }
}

#[test]
fn a_run_a_pocket_bites_into_is_declined_or_built_right() {
    for (what, outline) in [
        ("beside the front", beside_the_front(0.3)),
        ("beside a corner", beside_the_corner(0.3)),
    ] {
        for (deep, floor) in [("2 deep", 4.0), ("shallower than the blend", 5.8)] {
            let what = format!("a pocket {deep} {what}");
            declined_or_built_right(&what, &[cut(outline.clone(), [floor, HIGH + 1.0])]);
        }
    }
}

#[test]
fn a_run_a_tunnel_crosses_is_declined_or_built_right() {
    let along_the_front =
        |low: f64, high: f64| Contour::rectangle(DVec2::new(-1.0, low), DVec2::new(21.0, high));
    let across_the_front =
        |low: f64, high: f64| Contour::rectangle(DVec2::new(low, -1.0), DVec2::new(high, 17.0));
    for (what, outline, span) in [
        (
            "a tunnel behind the front, out through the corners",
            along_the_front(0.1, 0.3),
            [5.4, 5.8],
        ),
        (
            "a tunnel through the front, under the top",
            across_the_front(8.0, 9.0),
            [4.5, 5.7],
        ),
        (
            "a tunnel through two corners, under the top",
            across_the_front(0.9, 1.7),
            [4.5, 5.7],
        ),
        (
            "a tunnel its roof touching the blend's edge on the walls",
            across_the_front(8.0, 9.0),
            [4.0, 5.2],
        ),
    ] {
        declined_or_built_right(what, &[cut(outline, span)]);
    }
}

#[test]
fn a_run_over_a_hollow_no_edge_of_which_it_meets_is_declined_or_built_right() {
    for (what, outline, span) in [
        (
            "a blind hole from below ending behind the front",
            square(DVec2::new(8.3, 0.2), 0.1),
            [-1.0, 5.8],
        ),
        (
            "a blind hole from below ending behind a corner",
            square(on_the_diagonal(0.2), 0.07),
            [-1.0, 5.8],
        ),
        (
            "a void shut in behind the front",
            square(DVec2::new(8.3, 0.2), 0.1),
            [5.6, 5.8],
        ),
        (
            "a void shut in behind a corner",
            square(on_the_diagonal(0.2), 0.07),
            [5.6, 5.8],
        ),
        (
            "a lid hollowed from below, its walls and its top 0.2 thick",
            rounded(
                &Contour::rectangle(DVec2::splat(0.2), DVec2::new(19.8, 15.8)).corners,
                &[2.8; 4],
            ),
            [-1.0, 5.8],
        ),
        (
            "a lid thinner in one corner alone",
            Contour::rectangle(DVec2::new(0.95, 0.95), DVec2::new(10.0, 8.0)),
            [-1.0, 5.9],
        ),
    ] {
        declined_or_built_right(what, &[cut(outline, span)]);
    }
}

#[test]
fn a_run_with_a_boss_standing_in_its_set_back_is_declined() {
    for (what, outline) in [
        ("a boss beside the front", beside_the_front(0.3)),
        ("a boss beside a corner", beside_the_corner(0.3)),
    ] {
        let part = bossed(outline);
        for run in [0, 1, 4, 5] {
            both_declined(
                &part,
                &[part.edge(run)],
                VALUE,
                &format!("{what}, run {run}"),
            );
        }
    }
    let part = bossed(beside_the_front(VALUE));
    for blend in BOTH {
        let taken_off = part.taken_off(blend, VALUE);
        let what = "a boss standing where the front's set-back ends";
        never_wrong(
            &part,
            &[part.edge(0)],
            (blend, VALUE),
            [taken_off, 0.0],
            what,
        );
    }
}

#[test]
fn a_run_with_another_part_of_the_outline_s_own_room_taken_is_declined() {
    let near_the_side = Part::pocketed_in(
        ground(),
        [DVec2::new(-1.0, -6.0), DVec2::new(26.0, 22.0)],
        rounded_rectangle([20.0, 16.0], 3.0),
        4.0,
    );
    for value in [1.0, 1.5] {
        no_edge_blended(&near_the_side, value, "a pocket 1 from the block's side");
    }
    let low = Part::block(ground(), rounded_rectangle([20.0, 16.0], 3.0), 1.0);
    for value in [1.0, 1.5] {
        no_edge_blended(&low, value, "a block 1 high");
    }
    let shallow = Part::pocketed(ground(), rounded_rectangle([20.0, 16.0], 3.0), 1.0);
    for value in [1.0, 1.5] {
        no_edge_blended(&shallow, value, "a pocket 1 deep");
    }
    let waist = Part::block(ground(), waisted(), HIGH);
    for value in [2.0, 2.5] {
        no_edge_blended(&waist, value, "a block 4 wide at its waist");
    }
}

#[test]
fn a_blend_as_large_as_a_corner_it_takes_matter_from_or_larger_is_declined() {
    let block = Part::block(ground(), rounded_rectangle([20.0, 16.0], 3.0), HIGH);
    let one_small = Part::block(
        ground(),
        rounded(
            &Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0)).corners,
            &[3.0, 3.0, 0.5, 3.0],
        ),
        HIGH,
    );
    let slotted = Part::block(ground(), slot(), HIGH);
    let bracket_pocket = Part::pocketed(ground(), bracket(4.0), 5.0);
    for (what, part, values) in [
        ("corners of 3", &block, [3.0, 5.0]),
        ("one corner of 0.5", &one_small, [0.5, 0.8]),
        ("a slot 8 wide", &slotted, [4.0, 5.0]),
        ("a pocket round a corner of 4", &bracket_pocket, [4.0, 4.5]),
    ] {
        for value in values {
            no_edge_blended(part, value, what);
        }
    }
    for blend in BOTH {
        let value = 3.0 - 1e-10;
        never_wrong(
            &block,
            &[block.edge(1)],
            (blend, value),
            [block.taken_off(blend, value), 0.0],
            "corners of 3, a blend a hair under them",
        );
    }
}

#[test]
fn a_run_that_does_not_close_is_declined_whichever_of_its_edges_is_named() {
    let quarter = |x: f64, y: f64| Run::Round {
        center: DVec2::new(x, y),
        turn: FRAC_PI_2,
    };
    let one_round = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(17.0, 0.0),
            DVec2::new(20.0, 3.0),
            DVec2::new(20.0, 16.0),
            DVec2::new(0.0, 16.0),
        ],
        runs: vec![
            Run::Straight,
            quarter(17.0, 3.0),
            Run::Straight,
            Run::Straight,
            Run::Straight,
        ],
    };
    let mut three_rounds = rounded_rectangle([20.0, 16.0], 3.0);
    three_rounds.runs[7] = Run::Straight;
    let d = Contour {
        corners: vec![DVec2::new(-5.0, 0.0), DVec2::new(5.0, 0.0)],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
        ],
    };
    for (what, outline, tangent) in [
        ("one round corner", one_round, vec![0, 1, 2]),
        ("a D", d, vec![1]),
        (
            "a rounded block with one corner cut off",
            three_rounds,
            (0..7).collect(),
        ),
    ] {
        let part = Part::block(ground(), outline, HIGH);
        for run in tangent {
            both_declined(
                &part,
                &[part.edge(run)],
                VALUE,
                &format!("{what}, run {run}"),
            );
        }
    }
}

#[test]
fn a_run_to_be_filled_is_declined() {
    let pocket = Part::pocketed(ground(), rounded_rectangle([20.0, 16.0], 3.0), 4.0);
    no_edge_blended(
        &pocket.turned_over(),
        VALUE,
        "the floor of a rounded pocket",
    );

    let plate = Contour::rectangle(DVec2::splat(-6.0), DVec2::new(26.0, 22.0));
    let mut bossed = Part::block(ground(), plate, 5.0);
    let outline = rounded_rectangle([20.0, 16.0], 3.0);
    let boss = tool(&bossed.body, ground(), outline.clone(), [5.0, 9.0]);
    bossed.body = bossed.body.union(&boss).expect("the boss is joined");
    bossed.outline = outline;
    no_edge_blended(&bossed, VALUE, "the foot of a rounded boss");
}

/// The front is cut back by a plane through its top edge, so that a sharp
/// edge ends at each end of it. The cut grazes the round at the origin and
/// leaves its top edge some 5e-8 short of the front's: that one is not named.
#[test]
fn a_run_one_of_whose_walls_leans_is_declined() {
    let mut part = Part::block(ground(), rounded_rectangle([20.0, 16.0], 3.0), HIGH);
    let across = Frame {
        origin: DVec3::new(-1.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let under_the_front = Contour::straight(vec![
        DVec2::new(-3.0, -1.0),
        DVec2::new(0.7, -1.0),
        DVec2::new(0.0, 6.0),
        DVec2::new(-3.0, 6.0),
    ]);
    let wedge = tool(&part.body, across, under_the_front, [0.0, 22.0]);
    part.body = part.body.difference(&wedge).expect("the front is cut back");

    for run in 0..7 {
        let what = format!("the front leaning in from the top's edge, run {run}");
        both_declined(&part, &[part.edge(run)], VALUE, &what);
    }
}

#[test]
fn a_run_past_a_vertex_where_more_than_three_edges_end_is_declined() {
    let mut part = Part::block(ground(), rounded_rectangle([20.0, 16.0], 3.0), HIGH);
    let from_the_vertex = Contour::straight(vec![
        DVec2::new(3.0, 0.0),
        DVec2::new(7.0, 5.0),
        DVec2::new(4.0, 7.0),
    ]);
    let boss = tool(&part.body, ground(), from_the_vertex, [HIGH, HIGH + 2.0]);
    part.body = part.body.union(&boss).expect("the boss is joined");

    for run in 0..part.runs() {
        let what = format!("a boss from the vertex at (3, 0), run {run}");
        both_declined(&part, &[part.edge(run)], VALUE, &what);
    }
}

#[test]
fn a_run_named_in_part_or_beside_other_edges_is_never_built_wrong() {
    let block = block_less(&[]);
    let foot = block.turned_over();
    let whole = [0, 1].map(|rank| block.taken_off(BOTH[rank], VALUE));
    for (blend, whole) in BOTH.into_iter().zip(whole) {
        for (what, edges, taken_off) in [
            ("two neighbours", vec![block.edge(0), block.edge(1)], whole),
            ("two far apart", vec![block.edge(0), block.edge(5)], whole),
            (
                "its top and its foot",
                vec![block.edge(0), foot.edge(3)],
                2.0 * whole,
            ),
        ] {
            never_wrong(&block, &edges, (blend, VALUE), [taken_off, 0.0], what);
        }
    }
}

#[test]
fn a_run_whose_rounds_are_a_hair_off_tangent_is_never_built_wrong() {
    for off in [1e-10, -1e-10, 1e-8, -1e-8, 1e-6, -1e-6] {
        let mut outline = rounded_rectangle([20.0, 16.0], 3.0);
        for run in &mut outline.runs {
            if let Run::Round { center, turn } = run {
                let out = (*center - DVec2::new(10.0, 8.0)).signum();
                *center += out * off;
                *turn = 2.0 * (3.0 / (3.0 - 2.0 * off)).atan();
            }
        }
        let part = Part::block(ground(), outline, HIGH);
        for blend in BOTH {
            for run in [0, 1] {
                never_wrong(
                    &part,
                    &[part.edge(run)],
                    (blend, VALUE),
                    [part.taken_off(blend, VALUE), 0.0],
                    &format!("the rounds {off} off tangent, run {run}"),
                );
            }
        }
    }
}
