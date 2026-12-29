//! A closed run of tangent edges asked for a blend as wide as the least radius
//! of the corners its matter is within, or wider: made at that radius, as any
//! blend is made at the most its faces give. Until #1417 it was declined
//! `Unsupported`, the radius itself with it.
//!
//! Closes #1417.
//! - A plate with four corners of radius `c`, its top edge filleted with `c`
//!   or more: `taken` is `c`, `asked` what was asked, and the volume is the
//!   closed form with four eighths of a ball, to the kernel's billionth. A
//!   chamfer does the same with quarters of a cone —
//!   `a_plate_asked_for_its_corners_radius_or_more_is_blended_at_that_radius`,
//!   the closed form checked against balls and cones added up by
//!   `what_a_blend_takes_off_at_the_corners_radius_is_the_box_less_balls_or_cones`,
//!   and from a sketch's plane anywhere by
//!   `a_plate_tilted_and_3_m_from_the_origin_is_blended_at_its_corners_radius`
//! - Corners of different radii: the smallest decides, the others keep an arc —
//!   `the_smallest_corner_decides_and_the_others_keep_an_arc`
//! - The rim of a pocket has no such limit from corners that turn away from the
//!   matter; an outline with corners of both kinds is limited by those round
//!   the matter alone —
//!   `a_pocket_s_rim_is_not_held_back_by_corners_that_turn_away_from_the_matter`
//!   and `an_outline_with_corners_of_both_kinds_is_held_back_by_those_round_the_matter_alone`
//! - A value a hair under the radius is taken at the radius, or built right, or
//!   declined; never built wrong —
//!   `a_value_a_hair_from_the_corners_radius_is_never_built_wrong`, and corners
//!   a hair apart by `corners_drawn_a_hair_apart_come_to_points_or_are_declined`,
//!   a corner too small for any cut by
//!   `corners_too_small_to_set_a_cut_back_by_decline_the_distance_and_not_the_run`,
//!   and a circle or a round end in several arcs by
//!   `a_round_drawn_as_several_arcs_is_blended_at_its_radius_as_one_or_declined`
//! - Each body is exact, closed and uncrossed, drawn whole, written to STEP and
//!   read back; a second step is made on it: a hole through the point where the
//!   corner ends, a hole in its flat top, a blend of its bottom edge — every
//!   test here, by `Part::reduced` of `tangent_runs`, and
//!   `a_hole_through_the_point_a_corner_ends_at_is_cut`,
//!   `a_hole_whose_rim_touches_the_point_a_corner_ends_at_is_cut_or_declined`,
//!   `a_hole_in_the_flat_top_beside_the_points_its_corners_end_at_is_cut` and
//!   `the_foot_of_a_plate_blended_at_its_corners_radius_is_blended_too`
//! - The step replays by name, the limit read again when the corners change —
//!   no test: not in this file, a history is `larissa_part`'s; held in
//!   `crates/part/tests/a_run_of_tangent_edges_is_replayed_by_the_name_of_one.rs`
//! - What must not break: what stands in the way of the reduced value still
//!   declines the step, and so does another limit that comes first —
//!   `a_run_with_something_in_the_way_of_the_reduced_value_is_declined_or_built_right`,
//!   `a_run_another_limit_of_which_comes_first_is_declined` and
//!   `outlines_values_and_voids_drawn_at_random_are_built_right_or_declined`

mod step_reader;
mod tangent_runs;

use std::f64::consts::{FRAC_PI_3, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Run};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::{Declined, EdgeName};

use tangent_runs::in_the_way::{
    Cut, beside_the_corner, beside_the_front, block_less, declined_or_reduced_right, gone_into,
    on_the_diagonal,
};
use tangent_runs::{
    BOTH, Blend, EXACT, PLACE, Part, bracket, carried, circle, ground, rounded, rounded_rectangle,
    square, tool, waisted,
};

const CORNER: f64 = 3.0;
const HIGH: f64 = 6.0;

fn plate(high: f64) -> Part {
    Part::block(ground(), rounded_rectangle([20.0, 16.0], CORNER), high)
}

/// A rectangle 20 by 16, each corner rounded by its own radius.
fn each_corner(radii: [f64; 4]) -> Contour {
    let sharp = Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0));
    rounded(&sharp.corners, &radii)
}

/// Three points 20 apart, a small arc of `corner` about each and, facing it,
/// a large one about it as well: six arcs and no line.
fn bulging(corner: f64) -> Contour {
    let side = 20.0;
    let about = [
        DVec2::ZERO,
        DVec2::new(side, 0.0),
        DVec2::from_angle(FRAC_PI_3) * side,
    ];
    let starts = [(0, 3.0), (0, 4.0), (1, 5.0), (1, 0.0), (2, 1.0), (2, 2.0)];
    let centres = [0, 2, 1, 0, 2, 1];
    Contour {
        corners: starts
            .map(|(rank, sixths)| about[rank] + DVec2::from_angle(sixths * FRAC_PI_3) * corner)
            .to_vec(),
        runs: centres
            .map(|rank| Run::Round {
                center: about[rank],
                turn: FRAC_PI_3,
            })
            .to_vec(),
    }
}

/// Five sides that stand at no right angle, each corner rounded by `corner`.
fn slanted(corner: f64) -> Contour {
    let sharp = [
        [-31.3, 4.7],
        [-3.9, -2.2],
        [6.1, 9.8],
        [-1.4, 21.9],
        [-22.6, 17.3],
    ];
    rounded(&sharp.map(DVec2::from), &[corner; 5])
}

/// Both blends asked `asked` on two edges of the run in turn, a line and an
/// arc where it has both, and made at `value`.
fn both_reduced(part: &Part, asked: &[f64], value: f64, what: &str) {
    for blend in BOTH {
        for (rank, &asked) in asked.iter().enumerate() {
            let edge = [part.edge(rank % 2)];
            part.reduced(&edge, blend, [asked, value], what);
        }
    }
}

#[test]
fn what_a_blend_takes_off_at_the_corners_radius_is_the_box_less_balls_or_cones() {
    let (long, wide) = (20.0 - 2.0 * CORNER, 16.0 - 2.0 * CORNER);
    let part = plate(HIGH);
    for blend in BOTH {
        // Over the top 3 of the plate: the sharp rectangle left on top, what
        // stands under it, a wedge or a quarter of a shaft beside each side of
        // it, and at each corner a quarter of a cone or an eighth of a ball.
        let (beside, corners) = match blend {
            Blend::Chamfer => (CORNER * CORNER / 2.0, PI * CORNER.powi(3) / 3.0),
            Blend::Fillet => (PI * CORNER * CORNER / 4.0, 2.0 * PI * CORNER.powi(3) / 3.0),
        };
        let left = long * wide * CORNER + 2.0 * (long + wide) * beside + corners;
        let under = part.volume * (HIGH - CORNER) / HIGH;
        let expected = part.volume - part.taken_off(blend, CORNER);
        assert!(
            (under + left - expected).abs() <= 1e-12 * expected,
            "{blend:?}: {} piece by piece, {expected} run by run",
            under + left
        );
    }
}

#[test]
fn a_plate_asked_for_its_corners_radius_or_more_is_blended_at_that_radius() {
    let part = plate(HIGH);
    for blend in BOTH {
        for asked in [CORNER, 1.5 * CORNER, 100.0 * CORNER, f64::INFINITY] {
            for (named, edges) in [
                ("a line", vec![part.edge(0)]),
                ("an arc", vec![part.edge(1)]),
                ("all eight", part.every_edge()),
            ] {
                let what = format!("the plate, named by {named}");
                part.reduced(&edges, blend, [asked, CORNER], &what);
            }
        }
    }
}

#[test]
fn a_plate_tilted_and_3_m_from_the_origin_is_blended_at_its_corners_radius() {
    let axis = DVec3::new(1.0, -2.0, 0.5);
    for (what, to) in [
        ("tilted", DVec3::new(40.0, -25.0, 60.0)),
        ("tilted 3 m away", DVec3::new(1800.0, -1900.0, 1450.0)),
    ] {
        for high in [HIGH, -HIGH] {
            let frame = carried(axis, 38.0, to);
            let outline = rounded_rectangle([20.0, 16.0], CORNER);
            let part = Part::block(frame, outline, high);
            both_reduced(&part, &[CORNER, 1.5 * CORNER], CORNER, what);
        }
    }
}

#[test]
fn the_smallest_corner_decides_and_the_others_keep_an_arc() {
    for (what, outline, least) in [
        (
            "each corner its own",
            each_corner([3.0, 1.0, 5.5, 2.25]),
            1.0,
        ),
        ("two corners alike", each_corner([3.0, 1.5, 5.0, 1.5]), 1.5),
        ("a small corner", each_corner([3.0, 3.0, 3.0, 0.5]), 0.5),
        ("no right angle", slanted(CORNER), CORNER),
        ("arcs alone", bulging(CORNER), CORNER),
        (
            "a top all but used up",
            rounded_rectangle([20.0, 6.1], 3.0),
            3.0,
        ),
    ] {
        let part = Part::block(ground(), outline, HIGH);
        assert!((part.least_corner() - least).abs() < 1e-9, "{what}");
        both_reduced(&part, &[least, 1.5 * least, 100.0 * least], least, what);
    }
}

#[test]
fn a_pocket_s_rim_is_not_held_back_by_corners_that_turn_away_from_the_matter() {
    for (corner, value) in [(CORNER, CORNER), (CORNER, 4.5), (0.5, 4.0)] {
        let outline = rounded_rectangle([20.0, 16.0], corner);
        let part = Part::pocketed(ground(), outline, 10.0);
        let what = format!("a pocket's corners of {corner}");
        both_reduced(&part, &[value, value], value, &what);
    }
}

#[test]
fn an_outline_with_corners_of_both_kinds_is_held_back_by_those_round_the_matter_alone() {
    let block = Part::block(ground(), bracket(0.5), HIGH);
    both_reduced(&block, &[2.0, 3.0, 200.0], 2.0, "a bracket");
    let pocket = Part::pocketed(ground(), bracket(4.0), 5.0);
    both_reduced(&pocket, &[4.0, 4.5, 400.0], 4.0, "a bracket's pocket");
}

#[test]
fn a_value_a_hair_from_the_corners_radius_is_never_built_wrong() {
    // Built, of those asked for less than the radius: at the value, at the radius.
    let mut under = [0; 2];
    let axis = DVec3::new(1.0, -2.0, 0.5);
    for (stands, frame) in [
        ("on the ground", ground()),
        (
            "tilted 3 m away",
            carried(axis, 38.0, DVec3::new(1800.0, -1900.0, 1450.0)),
        ),
    ] {
        let part = Part::block(frame, rounded_rectangle([20.0, 16.0], CORNER), HIGH);
        for blend in BOTH {
            for power in 4..=13 {
                let hair = 10f64.powi(-power);
                for asked in [CORNER - hair, CORNER + hair] {
                    let what = format!("{blend:?} of {asked}, {stands}");
                    let laid = match blend.on(&part.body, &[part.edge(0)], asked) {
                        Err(declined) => {
                            assert_eq!(declined, Declined::Unsupported, "{what}");
                            assert!(asked < CORNER, "{what}: declined past the radius");
                            continue;
                        }
                        Ok(laid) => laid,
                    };
                    if asked < CORNER {
                        under[usize::from(laid.taken != asked)] += 1;
                    }
                    assert!(
                        laid.asked == asked && part.may_take(asked, laid.taken),
                        "{what}: asked {}, taken at {}",
                        laid.asked,
                        laid.taken
                    );
                    let left = part.volume - part.taken_off(blend, laid.taken);
                    let volume = laid.body.volume();
                    let within = if laid.taken == asked { 1e-7 } else { EXACT };
                    assert!(
                        (volume - left).abs() <= within * left,
                        "{what}: it holds {volume}, where the arithmetic gives {left}"
                    );
                    let triangles = laid.body.triangles();
                    assert_eq!(closed(&triangles), Ok(()), "{what}");
                    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
                }
            }
        }
    }
    assert!(
        under.iter().all(|&built| built > 0),
        "both ways under the radius are held: {under:?}"
    );
}

#[test]
fn corners_drawn_a_hair_apart_come_to_points_or_are_declined() {
    for power in 5..=12 {
        let hair = 10f64.powi(-power);
        let radii = [CORNER, CORNER + hair, CORNER - hair, CORNER];
        let part = Part::block(ground(), each_corner(radii), HIGH);
        for blend in BOTH {
            let what = format!("{blend:?} of 5 on corners {hair:e} apart");
            let laid = match blend.on(&part.body, &[part.edge(0)], 5.0) {
                Err(declined) => {
                    assert_eq!(declined, Declined::Unsupported, "{what}");
                    // What a sketch's solver leaves between corners drawn alike.
                    assert!(hair > 1e-10, "{what}: declined");
                    continue;
                }
                Ok(laid) => laid,
            };
            // The radius is read off corners some 20 from the origin: a few
            // last bits of that, which 1e-12 under 3 already shows.
            let bits = 4.0 * f64::EPSILON * 20.0;
            let least = part.least_corner();
            assert!(
                (least - (CORNER - hair)).abs() <= bits && (laid.taken - least).abs() <= bits,
                "{what}: taken at {}, where the least corner drawn is {least}",
                laid.taken
            );
            let left = part.volume - part.taken_off(blend, laid.taken);
            assert!(
                (laid.body.volume() - left).abs() <= EXACT * left,
                "{what}: it holds {}, where the arithmetic gives {left}",
                laid.body.volume()
            );
            let triangles = laid.body.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
        }
    }
}

/// The edges a part shows at the height of its flat top.
fn at_the_top(part: &Part) -> Vec<EdgeName> {
    let level = |point: &DVec3| (point.z - part.rim).abs() < PLACE;
    (part.body.drawn_edges().into_iter())
        .filter(|edge| edge.points.iter().all(level))
        .map(|edge| edge.name)
        .collect()
}

#[test]
fn corners_too_small_to_set_a_cut_back_by_decline_the_distance_and_not_the_run() {
    for (corner, built) in [(1e-7, false), (1e-6, false), (1e-5, true), (1e-4, true)] {
        let part = Part::block(ground(), each_corner([3.0, 3.0, corner, 3.0]), HIGH);
        let edges = at_the_top(&part);
        for blend in BOTH {
            for asked in [0.8, CORNER, 5.0] {
                let what = format!("{blend:?} of {asked} on a corner of {corner:e}");
                let taken = blend
                    .on(&part.body, &edges[..1], asked)
                    .map(|laid| laid.taken);
                match taken {
                    Ok(taken) => assert!(
                        built && (taken - corner).abs() <= PLACE,
                        "{what}: taken at {taken}"
                    ),
                    Err(declined) => {
                        assert!(!built, "{what}: declined, {declined:?}");
                        assert_eq!(declined, Declined::Distance, "{what}");
                    }
                }
            }
        }
    }
}

/// An arc about `centre` from the angle `from`, drawn as `count` arcs whose
/// middles stand `stray` off it, one way and the other by turns.
fn in_arcs(
    outline: &mut Contour,
    (centre, radius): (DVec2, f64),
    [from, turn]: [f64; 2],
    (count, stray): (usize, f64),
) {
    let each = turn / count as f64;
    for rank in 0..count {
        let start = from + each * rank as f64;
        let across = DVec2::from_angle(start + each / 2.0).perp();
        let stray = if rank % 2 == 0 { stray } else { -stray };
        outline
            .corners
            .push(centre + DVec2::from_angle(start) * radius);
        outline.runs.push(Run::Round {
            center: centre + across * stray,
            turn: each,
        });
    }
}

const NOTHING: Contour = Contour {
    corners: Vec::new(),
    runs: Vec::new(),
};

/// A circle of the corners' radius, drawn as several arcs.
fn round_boss(arcs: (usize, f64)) -> Contour {
    let mut outline = NOTHING;
    in_arcs(&mut outline, (DVec2::ZERO, CORNER), [0.3, TAU], arcs);
    outline
}

const FAR: DVec2 = DVec2::new(15.0, 0.0);
const LARGE: f64 = 8.0;

/// A large end about the origin and a small one of the corners' radius, two
/// lines tangent to both between them; the small end drawn as several arcs.
fn round_ended(arcs: (usize, f64)) -> Contour {
    let lean = ((LARGE - CORNER) / FAR.x).acos();
    let mut outline = NOTHING;
    in_arcs(&mut outline, (FAR, CORNER), [-lean, 2.0 * lean], arcs);
    for (corner, after) in [(FAR, CORNER), (DVec2::ZERO, LARGE)]
        .into_iter()
        .zip([1.0, -1.0])
    {
        let (centre, radius) = corner;
        let end = centre + DVec2::from_angle(after * lean) * radius;
        if after < 0.0 {
            in_arcs(&mut outline, corner, [lean, TAU - 2.0 * lean], (2, 0.0));
        }
        outline.corners.push(end);
        outline.runs.push(Run::Straight);
    }
    outline
}

/// The same, its small end two arcs of radii `wider` apart, tangent where they
/// meet on the axis.
fn ended_by_two_radii(wider: f64) -> Contour {
    let near = FAR - DVec2::X * wider;
    let [low, high] = [(CORNER, FAR.x), (CORNER + wider, near.x)]
        .map(|(radius, off)| ((LARGE - radius) / off).acos());
    let at = |centre: DVec2, radius: f64, angle: f64| centre + DVec2::from_angle(angle) * radius;
    let round = |center, turn| Run::Round { center, turn };
    Contour {
        corners: vec![
            at(FAR, CORNER, -low),
            at(FAR, CORNER, 0.0),
            at(near, CORNER + wider, high),
            at(DVec2::ZERO, LARGE, high),
            at(DVec2::ZERO, LARGE, -low),
        ],
        runs: vec![
            round(FAR, low),
            round(near, high),
            Run::Straight,
            round(DVec2::ZERO, TAU - high - low),
            Run::Straight,
        ],
    }
}

#[test]
fn a_round_drawn_as_several_arcs_is_blended_at_its_radius_as_one_or_declined() {
    let mut drawn = Vec::new();
    for count in [2, 3, 6] {
        // What a solver may leave between arcs drawn on one circle.
        for stray in [0.0, 1e-9] {
            let what = format!("{count} arcs {stray:e} off one circle");
            drawn.push((
                format!("a boss of {what}"),
                round_boss((count, stray)),
                true,
            ));
            drawn.push((
                format!("an end of {what}"),
                round_ended((count, stray)),
                true,
            ));
        }
    }
    for (wider, built) in [(1e-9, true), (1e-7, false), (1e-3, true), (0.1, true)] {
        let what = format!("an end of two radii {wider:e} apart");
        drawn.push((what, ended_by_two_radii(wider), built));
    }
    for (rank, (what, outline, built)) in drawn.into_iter().enumerate() {
        let part = Part::block(ground(), outline, 8.0);
        let edges = at_the_top(&part);
        let asked_of = BOTH.map(|blend| [CORNER, 1.5 * CORNER].map(|asked| (blend, asked)));
        for (turn, (blend, asked)) in asked_of.into_iter().flatten().enumerate() {
            let named = &edges[(rank + turn) % edges.len()];
            let what = format!("{what}, {blend:?} of {asked} by {named:?}");
            let laid = match blend.on(&part.body, std::slice::from_ref(named), asked) {
                Err(declined) => {
                    assert_eq!(declined, Declined::Unsupported, "{what}");
                    assert!(!built, "{what}: declined");
                    continue;
                }
                Ok(laid) => laid,
            };
            assert!(
                (laid.taken - CORNER).abs() <= 2.0 * PLACE,
                "{what}: taken at {}",
                laid.taken
            );
            let left = part.volume - part.taken_off(blend, laid.taken);
            assert!(
                (laid.body.volume() - left).abs() <= EXACT * left,
                "{what}: it holds {}, where the arithmetic gives {left}",
                laid.body.volume()
            );
            let triangles = laid.body.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
        }
    }
}

/// The plate 8 high, on the ground and tilted, blended by both at its corners'
/// radius: with the part before the blend.
fn blended_plates() -> Vec<(String, Part, Blend, Part)> {
    let axis = DVec3::new(1.0, -2.0, 0.5);
    let tilted = carried(axis, 38.0, DVec3::new(4.0, -5.0, 6.0));
    let mut found = Vec::new();
    for (stands, frame) in [("on the ground", ground()), ("tilted", tilted)] {
        for blend in BOTH {
            let part = Part::block(frame, rounded_rectangle([20.0, 16.0], CORNER), 8.0);
            let what = format!("the plate {stands}");
            let blended = part.reduced(&[part.edge(0)], blend, [5.0, CORNER], &what);
            found.push((format!("{what}, {blend:?}"), part, blend, blended));
        }
    }
    found
}

/// The point the plate's corner at the origin ends at.
const POINT: DVec2 = DVec2::splat(CORNER);

#[test]
fn a_hole_through_the_point_a_corner_ends_at_is_cut() {
    for (what, part, blend, blended) in blended_plates() {
        for (where_, off, radius) in [
            ("centred on it", DVec2::ZERO, 0.5),
            ("centred on it", DVec2::ZERO, 2.0),
            ("centred on it, as wide as the corner", DVec2::ZERO, CORNER),
            ("beside it, over it", DVec2::new(0.5, 0.4), 1.0),
            ("outside it, over it", DVec2::new(-0.5, -0.4), 1.0),
            ("along a side from it, over it", DVec2::new(0.5, 0.0), 1.0),
            ("on its diagonal, over it", DVec2::splat(0.4), 1.0),
        ] {
            let what = format!("{what}, then a hole of {radius} {where_}");
            let hole = (POINT + off, radius);
            let drilled = blended
                .drilled_through_a_point(&part, (blend, CORNER), POINT, hole)
                .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
            drilled.is_sound(&what);
            drilled.written(&what);
        }
    }
}

#[test]
fn a_hole_whose_rim_touches_the_point_a_corner_ends_at_is_cut_or_declined() {
    for (what, part, blend, blended) in blended_plates() {
        for way in [DVec2::X, DVec2::Y, DVec2::NEG_X] {
            let what = format!("{what}, then a hole touching the point from {way}");
            let hole = (POINT + way, 1.0);
            match blended.drilled_through_a_point(&part, (blend, CORNER), POINT, hole) {
                Ok(drilled) => {
                    drilled.is_sound(&what);
                    drilled.written(&what);
                }
                Err(declined) => {
                    assert_eq!(declined, Declined::Unsupported, "{what}");
                    println!("{what}: declined");
                }
            }
        }
    }
}

#[test]
fn a_hole_in_the_flat_top_beside_the_points_its_corners_end_at_is_cut() {
    for (what, _, _, blended) in blended_plates() {
        for (centre, radius) in [
            (DVec2::new(10.0, 8.0), 2.5),
            (DVec2::new(4.5, 4.3), 1.0),
            (DVec2::new(10.0, 8.0), 4.9),
        ] {
            let what = format!("{what}, then a hole of {radius} at {centre}");
            let drilled = blended.drilled(centre, radius);
            drilled.is_sound(&what);
            drilled.written(&what);
        }
    }
}

#[test]
fn the_foot_of_a_plate_blended_at_its_corners_radius_is_blended_too() {
    for (what, _, _, blended) in blended_plates() {
        let foot = blended.turned_over();
        for second in BOTH {
            for (asked, value) in [(0.8, 0.8), (CORNER, CORNER), (5.0, CORNER)] {
                let what = format!("{what}, then its foot");
                foot.reduced(&[foot.edge(1)], second, [asked, value], &what);
            }
        }
    }
}

/// Holds both blends declined `Unsupported`, asked by a line and by an arc.
fn both_declined(part: &Part, asked: f64, what: &str) {
    for blend in BOTH {
        for run in [0, 1] {
            let laid = blend.on(&part.body, &[part.edge(run)], asked);
            assert_eq!(
                laid.map(|laid| (laid.taken, laid.body.volume())).err(),
                Some(Declined::Unsupported),
                "{what}, {blend:?} of {asked} by run {run}"
            );
        }
    }
}

#[test]
fn a_run_another_limit_of_which_comes_first_is_declined() {
    let near_the_side = Part::pocketed_in(
        ground(),
        [DVec2::new(-1.0, -6.0), DVec2::new(30.0, 26.0)],
        bracket(4.0),
        5.0,
    );
    let bored = plate(HIGH).drilled(POINT, 1.0);
    for (what, part, asked) in [
        ("walls 2 high", plate(2.0), [CORNER, 5.0]),
        ("walls as high as the corners", plate(3.0), [CORNER, 5.0]),
        (
            "a waist 4 wide between ends of 4",
            Part::block(ground(), waisted(), HIGH),
            [4.0, 5.0],
        ),
        ("a pocket 1 from a side", near_the_side, [4.0, 5.0]),
        ("a bore about a corner's axis", bored, [CORNER, 5.0]),
    ] {
        for asked in asked {
            both_declined(&part, asked, what);
        }
    }
}

#[test]
fn a_run_with_something_in_the_way_of_the_reduced_value_is_declined_or_built_right() {
    let through = [-1.0, HIGH + 1.0];
    let cut = |outline: Contour, span: [f64; 2]| Cut { outline, span };
    let across = Contour::rectangle(DVec2::new(8.0, -1.0), DVec2::new(9.0, 17.0));
    for (what, cut) in [
        (
            "a bore beside the front",
            cut(circle(DVec2::new(10.0, 3.0), 1.0), through),
        ),
        (
            "a pocket beside a corner",
            cut(beside_the_corner(1.0), [4.0, HIGH + 1.0]),
        ),
        ("a tunnel under the top", cut(across.clone(), [3.5, 5.0])),
        (
            "a void shut in behind the front",
            cut(beside_the_front(0.5), [4.6, 5.6]),
        ),
        (
            "a void shut in behind a corner",
            cut(square(on_the_diagonal(0.6), 0.2), [5.0, 5.6]),
        ),
        (
            "a void over the point a corner ends at",
            cut(square(POINT, 0.3), [5.5, 5.9]),
        ),
    ] {
        declined_or_reduced_right(what, &[cut], [5.0, CORNER]);
    }

    let clear = [
        cut(circle(DVec2::new(10.0, 4.5), 1.0), through),
        cut(across, [1.0, 2.5]),
    ];
    let part = block_less(&clear[..1]);
    both_reduced(&part, &[5.0, 5.0], CORNER, "a bore clear of the blend");
    declined_or_reduced_right("a tunnel under the blend", &clear[1..], [5.0, CORNER]);
}

/// A rounded outline drawn at random: a rectangle, a bracket or a polygon of
/// unequal sides, each corner its own radius or all alike. None is under
/// twice its widest corner across.
fn drawn(random: &mut Random) -> Contour {
    let (sharp, widest) = match random.below(3) {
        0 => {
            let [long, wide] = [0; 2].map(|_| random.between(12.0, 40.0));
            let sharp = Contour::rectangle(DVec2::ZERO, DVec2::new(long, wide));
            (sharp.corners, 4.0)
        }
        1 => {
            let [long, wide, arm] = [24.0, 20.0, 10.0].map(|side| side * random.between(1.0, 1.5));
            let corners = [
                [0.0, 0.0],
                [long, 0.0],
                [long, arm],
                [arm, arm],
                [arm, wide],
                [0.0, wide],
            ];
            (corners.map(DVec2::from).to_vec(), 3.0)
        }
        _ => {
            let (count, reach) = (5 + random.below(4), random.between(12.0, 25.0));
            let corner = |rank: usize| {
                let turned = (rank as f64 + random.between(-0.15, 0.15)) * TAU / count as f64;
                DVec2::from_angle(turned) * reach
            };
            ((0..count).map(corner).collect(), 3.0)
        }
    };
    let alike = random.chance(0.5).then(|| random.between(0.5, widest));
    let radii: Vec<f64> = (sharp.iter())
        .map(|_| alike.unwrap_or_else(|| random.between(0.5, widest)))
        .collect();
    rounded(&sharp, &radii)
}

/// A square void behind a corner of the outline, its middle no further back
/// from it than twice `value`, and wholly in the matter of a part `high`; none
/// where the draw is not.
fn void(random: &mut Random, part: &Part, value: f64) -> Option<Cut> {
    let arcs: Vec<_> = (0..part.runs()).filter_map(|run| part.arc(run)).collect();
    let run = random.below(part.runs());
    let (centre, radius, turn) = part.arc(run).unwrap_or(arcs[0]);
    let from = part.outline.corners[run] - centre;
    let out = match part.arc(run) {
        Some(_) => DVec2::from_angle(turn / 2.0).rotate(from).normalize(),
        None => DVec2::from_angle(random.between(0.0, TAU)),
    };
    let back = random.between(0.1, 2.0) * value;
    let middle = centre + out * (radius - back * turn.signum());
    let half = random.between(0.03, 0.3) * value;
    let top = part.rim - random.between(0.05, 1.5) * value;
    let span = [(top - 2.0 * half).max(0.2), top];
    let outline = square(middle, half);
    let shut_in = span[0] < span[1]
        && (outline.corners.iter()).all(|&corner| {
            let (off, inside) = tangent_runs::off_the_outline(&part.outline, corner);
            inside && off > 0.02 * value
        });
    shut_in.then_some(Cut { outline, span })
}

#[test]
fn outlines_values_and_voids_drawn_at_random_are_built_right_or_declined() {
    let mut random = Random::seeded(1417);
    // Of the parts with no void, then those with one: how many blends asked
    // for less than the least corner, and for that much or more, were built.
    let mut counted = [[[0; 2]; 2]; 2];
    let mut in_the_way = 0;
    for rank in 0..80 {
        let outline = drawn(&mut random);
        let mut part = Part::block(ground(), outline, random.between(5.0, 9.0));
        let least = part.least_corner();
        let asked = least * random.between(0.5, 2.0);
        let value = asked.min(least);
        let hollow = match rank % 2 {
            0 => None,
            _ => (0..100).find_map(|_| void(&mut random, &part, value)),
        };
        if let Some(cut) = &hollow {
            let shut_in = tool(&part.body, ground(), cut.outline.clone(), cut.span);
            part.body = (part.body.difference(&shut_in)).expect("the void is cut");
            part.volume = part.body.volume();
        }
        let named: EdgeName = part.edge(random.below(part.runs()));
        for blend in BOTH {
            let what = format!(
                "part {rank}, corners of {least} at least, {blend:?} of {asked}, {}",
                hollow.as_ref().map_or("no void".into(), |cut| {
                    format!("a void at {} from {:?}", cut.outline.corners[0], cut.span)
                })
            );
            let kind = [usize::from(hollow.is_some()), usize::from(asked >= least)];
            let count = &mut counted[kind[0]][kind[1]];
            count[1] += 1;
            let gone = hollow
                .as_ref()
                .map_or(0.0, |cut| gone_into(cut, &part, (blend, value)));
            let laid = match blend.on(&part.body, std::slice::from_ref(&named), asked) {
                Err(declined) => {
                    assert_eq!(declined, Declined::Unsupported, "{what}");
                    assert!(gone > 0.0, "{what}: declined, with nothing in the way");
                    in_the_way += 1;
                    continue;
                }
                Ok(laid) => laid,
            };
            count[0] += 1;
            assert!(
                laid.asked == asked && part.may_take(asked, laid.taken),
                "{what}: asked {}, taken at {}",
                laid.asked,
                laid.taken
            );
            let left = part.volume - part.taken_off(blend, laid.taken) + gone;
            let volume = laid.body.volume();
            assert!(
                (volume - left).abs() <= 0.05 * gone + EXACT * left,
                "{what}: it holds {volume}, where the arithmetic leaves {left}, {gone} of the \
                 void in the matter taken off"
            );
            let triangles = laid.body.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
        }
    }
    let [[under, over], [under_a_void, over_a_void]] = counted;
    println!(
        "built, of those asked: {under:?} under the least corner and {over:?} at it with no \
         void, {under_a_void:?} and {over_a_void:?} with one"
    );
    assert!(
        over[1] > 20 && over_a_void[1] > 20,
        "enough reach the limit"
    );
    assert!(
        in_the_way > 5,
        "{in_the_way} declined, with the void in the matter taken off"
    );
}
