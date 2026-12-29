//! A closed run of tangent edges asked for a blend as wide as its walls are
//! high, or wider: made at that height, the walls gone and the faces laid
//! ending on the edges of the flat foot. Until #1423 it was declined
//! `Unsupported`, the height itself with it.
//!
//! Closes #1423.
//! - A plate of height `h` with corners wider than `h`, filleted or chamfered
//!   with `h` or more: `taken` is `h`, the volume is the closed form, no wall
//!   is left, and the blend's edges are the foot's —
//!   `a_plate_asked_for_its_height_or_more_is_blended_down_to_its_foot`, and
//!   tilted and far by
//!   `a_plate_tilted_and_3_m_from_the_origin_is_blended_down_to_its_foot`
//! - The same with corners of `h` exactly; with corners of several radii, some
//!   under `h`; on a pocket's rim whose floor is flat, and on a boss standing
//!   on a wider face, where the kernel can hold them, or declined — it holds
//!   them all, written by hand through STEP:
//!   `a_plate_as_high_as_its_corners_is_blended_to_balls_or_cones_on_its_foot`,
//!   `the_least_of_the_corners_and_the_height_decides`,
//!   `a_pocket_s_rim_is_blended_down_to_its_flat_floor`,
//!   `a_boss_is_blended_down_to_the_wider_face_it_stands_on`, and by
//!   `a_run_whose_foot_is_no_flat_face_apart_is_built_right_or_declined` where
//!   the foot is not one flat face
//! - A value a hair under the height is taken at it, or built right, or
//!   declined; never built wrong —
//!   `a_value_a_hair_from_the_height_is_never_built_wrong`, and corners a hair
//!   from the height by
//!   `corners_a_hair_from_the_height_are_blended_at_the_lesser_or_declined`
//! - Each body is exact, closed and uncrossed, written to STEP and read back; a
//!   hole through it and a sketch on its flat top follow — every test here, by
//!   `Part::reduced` of `tangent_runs`, with
//!   `a_hole_is_cut_through_a_plate_blended_down_to_its_foot`; the sketch in
//!   `crates/part/tests/a_run_of_tangent_edges_is_replayed_by_the_name_of_one.rs`
//! - The faces after the step keep their numbers, though the walls are gone,
//!   and the step replays when the height changes, both ways across the limit —
//!   the numbers by `Part::reduced`; the replay, no test: not in this file, a
//!   history is `larissa_part`'s, held in the file named above
//! - What must not break: what stands in the way of the value taken still
//!   declines the step, and walls of uneven height or a foot already blended
//!   too — `a_run_with_something_in_the_way_down_to_its_foot_is_declined_or_built_right`,
//!   `a_run_whose_walls_are_of_uneven_height_is_declined`,
//!   `a_run_whose_foot_is_blended_already_is_declined` and
//!   `outlines_heights_values_and_voids_drawn_at_random_are_built_right_or_declined`

mod step_reader;
mod tangent_runs;

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::Declined;
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::soundness::{Random, closed, uncrossed};

use tangent_runs::at_random::{built_right, drawn, void};
use tangent_runs::in_the_way::{gone_into, never_wrong};
use tangent_runs::{
    BOTH, Blend, EXACT, Part, bracket, carried, circle, ground, rounded, rounded_rectangle, slot,
    square, tool, waisted,
};

const HIGH: f64 = 3.0;
const WIDER: f64 = 5.0;

/// The box round a part of 20 by 16 a pocket is cut in, or a boss stands on.
const AROUND: [DVec2; 2] = [DVec2::new(-6.0, -6.0), DVec2::new(30.0, 26.0)];
/// How thick the plate a boss stands on is.
const UNDER: f64 = 4.0;

fn plate(corner: f64, high: f64) -> Part {
    Part::block(ground(), rounded_rectangle([20.0, 16.0], corner), high)
}

fn each_corner(radii: [f64; 4]) -> Contour {
    let sharp = Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0));
    rounded(&sharp.corners, &radii)
}

fn tilted(to: DVec3) -> Frame {
    carried(DVec3::new(1.0, -2.0, 0.5), 38.0, to)
}

const FAR: DVec3 = DVec3::new(1800.0, -1900.0, 1450.0);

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

/// Holds both blends declined `Unsupported`, asked by a line and by an arc.
fn both_declined(part: &Part, asked: &[f64], what: &str) {
    for blend in BOTH {
        for &asked in asked {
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
}

/// `part` with `outline` joined to it, from a height to another.
fn joined(mut part: Part, outline: Contour, span: [f64; 2]) -> Part {
    let more = tool(&part.body, part.frame, outline, span);
    part.body = part.body.union(&more).expect("the block is joined");
    part.volume = part.body.volume();
    part
}

/// `part` less `outline`, from a height to another.
fn less(mut part: Part, outline: Contour, span: [f64; 2]) -> Part {
    let round: f64 = (outline.corners.iter().zip(&outline.runs))
        .filter_map(|(corner, run)| match run {
            Run::Round { center, turn } => Some(corner.distance(*center) * turn.abs()),
            _ => None,
        })
        .sum();
    part.curved += round * (span[1] - span[0]);
    let cut = tool(&part.body, part.frame, outline, span);
    part.body = part.body.difference(&cut).expect("the block is cut");
    part.volume = part.body.volume();
    part
}

/// A boss of `outline` standing on a face 36 by 32.
fn on_a_wider_face(frame: Frame, outline: Contour, high: f64) -> Part {
    let boss = Part::block(frame, outline, high);
    let expected = boss.volume + 36.0 * 32.0 * UNDER;
    let part = joined(
        boss,
        Contour::rectangle(AROUND[0], AROUND[1]),
        [-UNDER, 0.0],
    );
    assert!((part.volume - expected).abs() <= EXACT * expected);
    part
}

#[test]
fn a_plate_asked_for_its_height_or_more_is_blended_down_to_its_foot() {
    let part = plate(WIDER, HIGH);
    for blend in BOTH {
        for asked in [HIGH, 1.5 * HIGH, 100.0 * HIGH, f64::INFINITY] {
            for (named, edges) in [
                ("a line", vec![part.edge(0)]),
                ("an arc", vec![part.edge(1)]),
                ("all eight", part.every_edge()),
            ] {
                let what = format!("the plate, named by {named}");
                part.reduced(&edges, blend, [asked, HIGH], &what);
            }
        }
    }
    for (what, outline, high) in [
        ("a thin sheet", each_corner([WIDER; 4]), 0.25),
        ("a bracket with a hollow corner", bracket(4.0), 1.5),
        ("a low slot", slot(), 2.5),
        ("a low waist", waisted(), 1.5),
    ] {
        let part = Part::block(ground(), outline, high);
        both_reduced(&part, &[high, 1.5 * high], high, what);
    }
}

#[test]
fn a_plate_tilted_and_3_m_from_the_origin_is_blended_down_to_its_foot() {
    for (what, to) in [
        ("tilted", DVec3::new(4.0, -5.0, 6.0)),
        ("tilted 3 m away", FAR),
    ] {
        for corner in [WIDER, HIGH] {
            for high in [HIGH, -HIGH] {
                let outline = rounded_rectangle([20.0, 16.0], corner);
                let part = Part::block(tilted(to), outline, high);
                let what = format!("a plate {what}, its corners {corner}");
                both_reduced(&part, &[HIGH, 1.5 * HIGH], HIGH, &what);
            }
        }
    }
}

#[test]
fn a_plate_as_high_as_its_corners_is_blended_to_balls_or_cones_on_its_foot() {
    let part = plate(HIGH, HIGH);
    // The sharp rectangle left on top and what stands under it, a wedge or a
    // quarter of a shaft beside each of its sides, a quarter of a cone or an
    // eighth of a ball at each corner.
    let (long, wide) = (20.0 - 2.0 * HIGH, 16.0 - 2.0 * HIGH);
    for blend in BOTH {
        let (beside, corners) = match blend {
            Blend::Chamfer => (HIGH * HIGH / 2.0, PI * HIGH.powi(3) / 3.0),
            Blend::Fillet => (PI * HIGH * HIGH / 4.0, 2.0 * PI * HIGH.powi(3) / 3.0),
        };
        let expected = long * wide * HIGH + 2.0 * (long + wide) * beside + corners;
        for asked in [HIGH, 1.5 * HIGH, 100.0 * HIGH] {
            for run in [0, 1] {
                let blended = part.reduced(&[part.edge(run)], blend, [asked, HIGH], "the plate");
                let volume = blended.body.volume();
                assert!(
                    (volume - expected).abs() <= EXACT * expected,
                    "{blend:?}: it holds {volume}, where the pieces add up to {expected}"
                );
            }
        }
    }
}

#[test]
fn the_least_of_the_corners_and_the_height_decides() {
    for (what, radii, most) in [
        (
            "two corners as high, two wider",
            [HIGH, 5.0, HIGH, 6.5],
            HIGH,
        ),
        ("one corner as high", [4.0, 5.0, HIGH, 6.5], HIGH),
        ("one corner lower", [4.0, 5.0, 1.5, 6.5], 1.5),
        ("one corner lower, one as high", [HIGH, 5.0, 1.5, 6.5], 1.5),
    ] {
        let part = Part::block(ground(), each_corner(radii), HIGH);
        both_reduced(&part, &[most, HIGH, 5.0], most, what);
    }
}

#[test]
fn a_pocket_s_rim_is_blended_down_to_its_flat_floor() {
    for (what, outline) in [
        ("wide corners", rounded_rectangle([20.0, 16.0], WIDER)),
        (
            "corners smaller than it is deep",
            rounded_rectangle([20.0, 16.0], 1.0),
        ),
        ("a hollow corner", bracket(4.0)),
        ("a hollow corner as wide as it is deep", bracket(HIGH)),
    ] {
        for (stands, frame) in [("", ground()), (", 3 m away", tilted(FAR))] {
            let part = Part::pocketed_in(frame, AROUND, outline.clone(), HIGH);
            let what = format!("a pocket, {what}{stands}");
            both_reduced(&part, &[HIGH, 1.5 * HIGH], HIGH, &what);
        }
    }
}

#[test]
fn a_boss_is_blended_down_to_the_wider_face_it_stands_on() {
    for (what, outline) in [
        ("wide corners", rounded_rectangle([20.0, 16.0], WIDER)),
        (
            "corners as wide as it is high",
            rounded_rectangle([20.0, 16.0], HIGH),
        ),
        ("a hollow corner", {
            let sharp = [
                DVec2::ZERO,
                DVec2::new(24.0, 0.0),
                DVec2::new(24.0, 10.0),
                DVec2::new(10.0, 10.0),
                DVec2::new(10.0, 20.0),
                DVec2::new(0.0, 20.0),
            ];
            rounded(&sharp, &[4.0, 4.0, 4.0, 3.5, 4.0, 4.0])
        }),
    ] {
        for (stands, frame) in [("", ground()), (", 3 m away", tilted(FAR))] {
            let part = on_a_wider_face(frame, outline.clone(), HIGH);
            let what = format!("a boss, {what}{stands}");
            both_reduced(&part, &[HIGH, 1.5 * HIGH], HIGH, &what);
        }
    }
}

#[test]
fn a_run_whose_foot_is_no_flat_face_apart_is_built_right_or_declined() {
    let wide = |low: DVec2, high: DVec2| Contour::rectangle(low, high);
    let through = Part::pocketed_in(ground(), AROUND, bracket(4.0), 10.0);
    let half_on = joined(
        plate(WIDER, HIGH),
        wide(DVec2::new(-6.0, -6.0), DVec2::new(10.0, 26.0)),
        [-UNDER, 0.0],
    );
    let on_a_stem = joined(
        plate(WIDER, HIGH),
        square(DVec2::splat(8.0), 2.0),
        [-UNDER, 0.0],
    );
    for (what, part, asked) in [
        ("a hole of the run's outline", through, [10.0, 12.0]),
        ("half of it on a wider face", half_on, [HIGH, 5.0]),
        ("on a stem", on_a_stem, [HIGH, 5.0]),
    ] {
        for blend in BOTH {
            for (run, asked) in asked.into_iter().enumerate() {
                let what = format!("{what}, {blend:?} of {asked}");
                let gone = [part.taken_off(blend, part.most()), 0.0];
                never_wrong(&part, &[part.edge(run)], (blend, asked), gone, &what);
            }
        }
    }
}

#[test]
fn a_value_a_hair_from_the_height_is_never_built_wrong() {
    // Built, of those asked for less than the height: at the value, at it.
    let mut under = [0; 2];
    for (stands, frame) in [
        ("on the ground", ground()),
        ("tilted 3 m away", tilted(FAR)),
    ] {
        for corner in [WIDER, HIGH] {
            let part = Part::block(frame, rounded_rectangle([20.0, 16.0], corner), HIGH);
            for blend in BOTH {
                for power in [4, 5, 6, 7, 8, 9, 10, 12, 13] {
                    let hair = 10f64.powi(-power);
                    for asked in [HIGH - hair, HIGH + hair] {
                        let what = format!("{blend:?} of {asked}, corners {corner}, {stands}");
                        let laid = match blend.on(&part.body, &[part.edge(0)], asked) {
                            Err(declined) => {
                                assert_eq!(declined, Declined::Unsupported, "{what}");
                                assert!(asked < HIGH, "{what}: declined past the height");
                                continue;
                            }
                            Ok(laid) => laid,
                        };
                        if asked < HIGH {
                            under[usize::from(laid.taken != asked)] += 1;
                        }
                        assert!(
                            laid.asked == asked && part.may_take(asked, laid.taken),
                            "{what}: taken at {}",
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
    }
    assert!(under[1] > 0, "some a hair under it are made at the height");
}

#[test]
fn corners_a_hair_from_the_height_are_blended_at_the_lesser_or_declined() {
    for power in [4, 5, 6, 7, 8, 9, 10, 11, 12, 13] {
        let hair = 10f64.powi(-power);
        for corner in [HIGH - hair, HIGH + hair] {
            let part = plate(corner, HIGH);
            let most = part.most();
            for blend in BOTH {
                let what = format!("{blend:?} of 5 on corners of {corner}, {HIGH} high");
                let laid = match blend.on(&part.body, &[part.edge(0)], 5.0) {
                    Err(declined) => {
                        assert_eq!(declined, Declined::Unsupported, "{what}");
                        // What a sketch's solver leaves between a corner and a
                        // height drawn alike.
                        assert!(hair > 1e-10, "{what}: declined");
                        continue;
                    }
                    Ok(laid) => laid,
                };
                assert!(
                    (laid.taken - most).abs() <= hair.min(1e-9),
                    "{what}: taken at {}, where {most} is the least",
                    laid.taken
                );
                let left = part.volume - part.taken_off(blend, laid.taken);
                let volume = laid.body.volume();
                assert!(
                    (volume - left).abs() <= 2.0 * EXACT * left,
                    "{what}: it holds {volume}, where the arithmetic gives {left}"
                );
                let triangles = laid.body.triangles();
                assert_eq!(closed(&triangles), Ok(()), "{what}");
                assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
            }
        }
    }
}

/// The matter a hole of `radius` takes through the plate blended down to its
/// foot, its middle `back` from the front and the whole of it nearer the front
/// than any corner: across the front, the hole's chord times what is left.
fn drilled_out_of_the_front(blend: Blend, back: f64, radius: f64) -> f64 {
    let steps = 400;
    let summed: f64 = (0..=steps)
        .map(|step| {
            let weight = match step {
                0 => 1.0,
                _ if step == steps => 1.0,
                _ if step % 2 == 1 => 4.0,
                _ => 2.0,
            };
            let (sin, cos) = (f64::from(step) / f64::from(steps) * PI - FRAC_PI_2).sin_cos();
            let left = HIGH - blend.depth(HIGH, back + radius * sin);
            weight * 2.0 * radius * radius * cos * cos * left
        })
        .sum();
    summed * PI / (3.0 * f64::from(steps))
}

#[test]
fn a_hole_is_cut_through_a_plate_blended_down_to_its_foot() {
    let sound = |drilled: Part, what: &str| {
        drilled.is_sound(what);
        drilled.written(what);
    };
    for (stands, frame) in [
        ("on the ground", ground()),
        ("tilted", tilted(DVec3::new(4.0, -5.0, 6.0))),
    ] {
        for corner in [HIGH, WIDER] {
            for blend in BOTH {
                let part = Part::block(frame, rounded_rectangle([20.0, 16.0], corner), HIGH);
                let what = format!("a plate {stands}, its corners {corner}, {blend:?}");
                let blended = part.reduced(&[part.edge(0)], blend, [5.0, HIGH], &what);

                // Through the flat top and through the front's slope. The
                // kernel declines the first where a ring's axis leans off the
                // axes, whatever the blend's width.
                let ring_leans = corner > HIGH && matches!(blend, Blend::Fillet);
                if !(ring_leans && stands == "tilted") {
                    let middle = blended.drilled(DVec2::new(10.0, 8.0), 2.0);
                    sound(middle, &format!("{what}, a hole in its middle"));
                    let near = blended.drilled(DVec2::new(10.0, 4.5), 1.0);
                    sound(near, &format!("{what}, a hole near the top's rim"));
                }
                let (back, radius) = (1.0, 0.6);
                let drill = circle(DVec2::new(10.0, back), radius);
                let cut = less(
                    blended.turned_over().turned_over(),
                    drill,
                    [-1.0, HIGH + 1.0],
                );
                let gone = blended.volume - cut.volume;
                let expected = drilled_out_of_the_front(blend, back, radius);
                assert!(
                    (gone - expected).abs() <= 2.0 * EXACT * blended.volume,
                    "{what}: a hole in its front takes {gone}, where the arithmetic gives {expected}"
                );
                sound(cut, &format!("{what}, a hole in its front"));

                if corner == HIGH {
                    let point = DVec2::splat(HIGH);
                    for hole in [(point, 1.0), (point + DVec2::new(0.5, 0.4), 1.0)] {
                        let what = format!("{what}, a hole over a corner's point");
                        let drilled = blended
                            .drilled_through_a_point(&part, (blend, HIGH), point, hole)
                            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
                        sound(drilled, &what);
                    }
                }
            }
        }
    }
}

#[test]
fn a_run_whose_walls_are_of_uneven_height_is_declined() {
    let half = Contour::rectangle(DVec2::new(10.0, -1.0), DVec2::new(21.0, 17.0));
    let stepped = less(plate(WIDER, HIGH), half, [-1.0, 1.0]);
    let slab = Contour::rectangle(DVec2::new(-20.0, -20.0), DVec2::new(40.0, 40.0));
    let mut leaning = plate(WIDER, HIGH + 1.0);
    let under = tool(
        &leaning.body,
        carried(DVec3::Y, -3.0, DVec3::ZERO),
        slab,
        [-10.0, 0.0],
    );
    leaning.body = (leaning.body.difference(&under)).expect("the foot is cut at a slant");
    leaning.volume = leaning.body.volume();
    let flush = joined(
        plate(WIDER, HIGH),
        Contour::rectangle(DVec2::new(-6.0, 0.0), DVec2::new(30.0, 26.0)),
        [-UNDER, 0.0],
    );
    for (what, part, asked) in [
        ("a foot in two steps", stepped, [2.0, HIGH, 5.0]),
        ("a foot that leans", leaning, [3.5, 4.0, 5.0]),
        (
            "a front flush with what it stands on",
            flush,
            [HIGH, 4.0, 5.0],
        ),
    ] {
        both_declined(&part, &asked, what);
    }
}

#[test]
fn a_run_whose_foot_is_blended_already_is_declined() {
    let part = plate(WIDER, 5.5).turned_over();
    for first in BOTH {
        let foot = part.blended(&[part.edge(0)], first, 2.0, "the foot");
        let top = foot.turned_over();
        both_declined(
            &top,
            &[3.5, 4.0, 5.5],
            &format!("a plate whose foot has a {first:?} of 2"),
        );
    }
}

#[test]
fn a_run_with_something_in_the_way_down_to_its_foot_is_declined_or_built_right() {
    let through = [-1.0, HIGH + 1.0];
    let across = Contour::rectangle(DVec2::new(8.0, -1.0), DVec2::new(9.0, 17.0));
    let at = |x: f64, back: f64, half: f64| square(DVec2::new(x, back), half);
    for (what, outline, span, clear) in [
        (
            "a bore beside the front",
            circle(DVec2::new(10.0, 3.0), 1.0),
            through,
            false,
        ),
        (
            "a bore clear of the blend",
            circle(DVec2::new(10.0, 5.0), 1.0),
            through,
            true,
        ),
        ("a tunnel under the top", across.clone(), [1.0, 2.0], false),
        ("a groove across the foot", across, [-1.0, 0.5], false),
        (
            "a void under the slope",
            at(10.0, 2.5, 0.25),
            [0.3, 0.8],
            true,
        ),
        (
            "a void over the slope",
            at(10.0, 0.6, 0.25),
            [1.5, 2.5],
            false,
        ),
        (
            "a pit in the foot, under the slope",
            at(10.0, 2.0, 0.5),
            [-1.0, 0.4],
            true,
        ),
        (
            "a pit in the foot, by its edge",
            at(10.0, 0.2, 0.1),
            [-1.0, 2.0],
            false,
        ),
        (
            "a pocket in the top, clear",
            at(10.0, 8.0, 2.0),
            [1.0, HIGH + 1.0],
            true,
        ),
    ] {
        let part = less(plate(WIDER, HIGH), outline, span);
        for blend in BOTH {
            for (run, asked) in [HIGH, 5.0].into_iter().enumerate() {
                let what = format!("{what}, {blend:?} of {asked}");
                let edge = part.edge(run + 1);
                let laid = blend.on(&part.body, &[edge], asked);
                if !clear {
                    assert_eq!(
                        laid.map(|laid| (laid.taken, laid.body.volume())).err(),
                        Some(Declined::Unsupported),
                        "{what}"
                    );
                    continue;
                }
                let laid = laid.unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
                assert!(part.may_take(asked, laid.taken), "{what}: {}", laid.taken);
                let blended = part.less_a_blend(laid.body, (blend, HIGH));
                blended.is_sound(&what);
                blended.written(&what);
            }
        }
    }
    let beside = less(
        on_a_wider_face(ground(), rounded_rectangle([20.0, 16.0], WIDER), HIGH),
        square(DVec2::new(10.0, -2.0), 1.0),
        [-1.0, 1.0],
    );
    both_reduced(&beside, &[HIGH, 5.0], HIGH, "a pit beside a boss");
}

#[test]
fn outlines_heights_values_and_voids_drawn_at_random_are_built_right_or_declined() {
    let mut random = Random::seeded(1423);
    // Of the blends asked for less than the most, then for that much or more:
    // how many the height holds back, and how many of them were built.
    let mut counted = [[0; 2]; 2];
    let mut in_the_way = 0;
    for rank in 0..120 {
        let outline = drawn(&mut random);
        let least = Part::block(ground(), outline.clone(), 5.0).least_corner();
        let mut part = Part::block(ground(), outline, least * random.between(0.3, 3.0));
        let most = part.most();
        let asked = most * random.between(0.5, 2.0);
        let value = asked.min(most);
        let hollow = match rank % 2 {
            0 => None,
            _ => (0..100).find_map(|_| void(&mut random, &part, value)),
        };
        if let Some(cut) = &hollow {
            let shut_in = tool(&part.body, ground(), cut.outline.clone(), cut.span);
            part.body = (part.body.difference(&shut_in)).expect("the void is cut");
            part.volume = part.body.volume();
        }
        let named = part.edge(random.below(part.runs()));
        for blend in BOTH {
            let what = format!(
                "part {rank}, corners of {least} at least, {} high, {blend:?} of {asked}, {}",
                part.high(),
                hollow.as_ref().map_or("no void".into(), |cut| {
                    format!("a void at {} from {:?}", cut.outline.corners[0], cut.span)
                })
            );
            let gone = hollow
                .as_ref()
                .map_or(0.0, |cut| gone_into(cut, &part, (blend, value)));
            let built = built_right(&part, &named, (blend, asked), gone, &what);
            in_the_way += usize::from(!built);
            if part.high() < least {
                let count = &mut counted[usize::from(asked >= most)];
                count[0] += 1;
                count[1] += usize::from(built);
            }
        }
    }
    println!(
        "lower than their corners, [asked, built] under the height and at it: {counted:?}; \
         {in_the_way} declined, with the void in the matter taken off"
    );
    assert!(
        counted[1][1] > 20 && in_the_way > 5,
        "enough reach the foot, and enough voids are in the way"
    );
}
