//! A key — two parallel lines and a half circle at each end — asked for a blend
//! of half its width or more: made at half its width, its flat top gone. Until
//! #1431 it was declined `Unsupported`, half the width itself with it.
//!
//! Closes #1431.
//! - A key asked for half its width, or more, is built by a fillet and by a
//!   chamfer, its volume the closed form, its mesh closed —
//!   `a_key_asked_for_half_its_width_or_more_is_blended_until_its_top_is_gone`,
//!   on a wider face by
//!   `a_key_standing_on_a_wider_face_is_blended_until_its_top_is_gone`
//! - The value applied is half the width, and the step says so —
//!   `a_key_asked_for_half_its_width_or_more_is_blended_until_its_top_is_gone`,
//!   as every test here that reads what a step took
//! - A hair either side of half the width gives a right body or a decline,
//!   never a wrong one —
//!   `a_value_a_hair_from_half_the_width_is_never_built_wrong`, and ends drawn a
//!   hair apart by
//!   `a_key_whose_ends_are_a_hair_apart_is_built_right_or_declined`
//! - A key as high as half its width is built, or declined with a follow-up
//!   issue — built, since the kernel holds the body written by hand:
//!   `a_key_as_high_as_half_its_width_is_blended_down_to_its_foot`, and a hair
//!   either side by
//!   `a_key_a_hair_from_as_high_as_half_its_width_is_never_built_wrong`
//! - The step replays when the width changes across the limit, both ways; a
//!   sketch on the top that is gone is told adrift — no test: not in this
//!   file, a history is `larissa_part`'s, held in
//!   `crates/part/tests/a_run_of_tangent_edges_is_replayed_by_the_name_of_one.rs`
//! - A cut through the blended key, and its STEP file, give a right body or a
//!   decline — `a_cut_through_a_key_whose_top_is_gone_takes_what_it_meets`; the
//!   STEP file of every body here is read back
//! - Keys drawn at random, tilted and metres from the origin, give no wrong
//!   body — `keys_drawn_at_random_tilted_and_far_are_built_right_or_declined`
//! - What must not break: under half the width and on walls lower than it, as
//!   before — `a_key_under_half_its_width_or_on_lower_walls_is_blended_as_before`;
//!   the rim of a pocket, which no width holds back, and its floor, a run to be
//!   filled — `a_slot_cut_as_a_pocket_is_blended_as_before`; and what stands in
//!   the way — `a_key_with_something_in_the_way_is_declined_or_built_right`; and,
//!   found in review, what is shut in clear of the blend stays —
//!   `a_key_a_void_is_shut_in_keeps_it_under_half_its_width_and_over`

mod step_reader;
mod tangent_runs;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::{Declined, step};

use step_reader::held;
use tangent_runs::at_random::{built_right, void};
use tangent_runs::in_the_way::gone_into;
use tangent_runs::key::{key, left_of_a_key};
use tangent_runs::shut_in::VOIDS;
use tangent_runs::{BOTH, Blend, EXACT, Part, carried, circle, ground, square, tool};

const LONG: f64 = 12.0;
const HALF: f64 = 4.0;
const HIGH: f64 = 6.0;

fn tilted(to: DVec3) -> Frame {
    carried(DVec3::new(1.0, -2.0, 0.5), 38.0, to)
}

const NEAR_BY: DVec3 = DVec3::new(4.0, -5.0, 6.0);
const FAR: DVec3 = DVec3::new(1800.0, -1900.0, 1450.0);

fn standing() -> [(&'static str, Frame); 3] {
    [
        ("on the ground", ground()),
        ("tilted", tilted(NEAR_BY)),
        ("tilted 3 m away", tilted(FAR)),
    ]
}

/// `part` less `outline`, from a height to another; or why it is declined.
fn less(part: &Part, outline: Contour, span: [f64; 2]) -> Result<Part, Declined> {
    let round: f64 = (outline.corners.iter().zip(&outline.runs))
        .filter_map(|(corner, run)| match run {
            Run::Round { center, turn } => Some(corner.distance(*center) * turn.abs()),
            _ => None,
        })
        .sum();
    let cut = tool(&part.body, part.frame, outline, span);
    let body = part.body.difference(&cut)?;
    Ok(Part {
        volume: body.volume(),
        curved: part.curved + round * (span[1] - span[0]),
        outline: part.outline.clone(),
        body,
        ..*part
    })
}

#[test]
fn a_key_asked_for_half_its_width_or_more_is_blended_until_its_top_is_gone() {
    for [long, half, high] in [[LONG, HALF, HIGH], [1.0, HALF, 7.0], [30.0, 2.5, 5.0]] {
        for (stands, frame) in standing() {
            let part = Part::block(frame, key(long, half), high);
            for blend in BOTH {
                let expected = left_of_a_key(blend, [long, half, high]);
                for (rank, asked) in [half, 1.5 * half, 100.0 * half, f64::INFINITY]
                    .into_iter()
                    .enumerate()
                {
                    let edges = match rank {
                        2 => part.every_edge(),
                        _ => vec![part.edge(rank)],
                    };
                    let what = format!("a key {long} by {half}, {stands}");
                    let blended = part.spent(&edges, blend, asked, &what);
                    let volume = blended.body.volume();
                    assert!(
                        (volume - expected).abs() <= part.slack(),
                        "{what}, {blend:?}: it holds {volume}, where the pieces add up to \
                         {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_key_as_high_as_half_its_width_is_blended_down_to_its_foot() {
    for (stands, frame) in standing() {
        for high in [HALF, -HALF] {
            let part = Part::block(frame, key(LONG, HALF), high);
            for blend in BOTH {
                let expected = left_of_a_key(blend, [LONG, HALF, HALF]);
                for (run, asked) in [HALF, 1.5 * HALF].into_iter().enumerate() {
                    let what = format!("a key as high as half its width, {stands}");
                    let blended = part.spent(&[part.edge(run)], blend, asked, &what);
                    let volume = blended.body.volume();
                    assert!(
                        (volume - expected).abs() <= part.slack(),
                        "{what}, {blend:?}: it holds {volume}, where the pieces add up to \
                         {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_key_standing_on_a_wider_face_is_blended_until_its_top_is_gone() {
    for (stands, frame) in standing() {
        for high in [HIGH, HALF] {
            let mut part = Part::block(frame, key(LONG, HALF), high);
            let wider = Contour::rectangle(DVec2::new(-9.0, -5.0), DVec2::new(21.0, 13.0));
            let under = tool(&part.body, frame, wider, [-3.0, 0.0]);
            part.body = part.body.union(&under).expect("the base is joined");
            part.volume += 30.0 * 18.0 * 3.0;
            for blend in BOTH {
                for (run, asked) in [HALF, 1.5 * HALF].into_iter().enumerate() {
                    let what = format!("a key {high} high on a wider face, {stands}");
                    part.spent(&[part.edge(run)], blend, asked, &what);
                }
            }
        }
    }
}

#[test]
fn a_key_under_half_its_width_or_on_lower_walls_is_blended_as_before() {
    for (stands, frame) in standing() {
        let part = Part::block(frame, key(LONG, HALF), HIGH);
        let low = Part::block(frame, key(LONG, HALF), 2.5);
        for blend in BOTH {
            for (run, value) in [0.8, 0.5 * HALF, 0.99 * HALF].into_iter().enumerate() {
                part.blended(&[part.edge(run)], blend, value, &format!("a key {stands}"));
            }
            for (run, asked) in [2.5, HALF, 1.5 * HALF].into_iter().enumerate() {
                let what = format!("a key 2.5 high {stands}");
                low.reduced(&[low.edge(run)], blend, [asked, 2.5], &what);
            }
        }
    }
}

#[test]
fn a_slot_cut_as_a_pocket_is_blended_as_before() {
    let around = [DVec2::new(-12.0, -8.0), DVec2::new(24.0, 16.0)];
    let slot = Part::pocketed_in(ground(), around, key(LONG, HALF), 7.0);
    let floor = slot.turned_over();
    for blend in BOTH {
        for (run, asked) in [0.8, HALF, 1.5 * HALF].into_iter().enumerate() {
            let what = "a slot 8 wide in a face";
            slot.blended(&[slot.edge(run)], blend, asked, what);
            let filled = blend.on(&floor.body, &[floor.edge(run)], asked);
            assert_eq!(
                filled.map(|laid| laid.taken).err(),
                Some(Declined::Unsupported),
                "the floor of {what}, {blend:?} of {asked}"
            );
        }
    }
}

/// Holds a blend of the run declined `Unsupported`, or built right: at the most
/// the part gives, or at the value asked where that is less, its volume within
/// `within` of the closed form, closed and uncrossed. The value it was made at.
fn right_or_declined(
    part: &Part,
    (blend, asked): (Blend, f64),
    within: f64,
    what: &str,
) -> Option<f64> {
    let laid = match blend.on(&part.body, &[part.edge(0)], asked) {
        Err(declined) => {
            assert_eq!(declined, Declined::Unsupported, "{what}");
            return None;
        }
        Ok(laid) => laid,
    };
    assert!(
        laid.asked == asked && part.may_take(asked, laid.taken),
        "{what}: taken at {}, where {} is the most",
        laid.taken,
        part.most()
    );
    let left = part.volume - part.taken_off(blend, laid.taken);
    let volume = laid.body.volume();
    assert!(
        (volume - left).abs() <= within * left + part.slack(),
        "{what}: it holds {volume}, where the arithmetic gives {left}"
    );
    let triangles = laid.body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    Some(laid.taken)
}

const HAIRS: [i32; 10] = [4, 5, 6, 7, 8, 9, 10, 11, 12, 13];

/// What a sketch's solver leaves between lengths drawn alike: a decline there
/// would be one of the very key this is about.
const SOLVED: f64 = 1e-10;

#[test]
fn a_value_a_hair_from_half_the_width_is_never_built_wrong() {
    for (stands, frame) in standing() {
        for high in [HIGH, HALF] {
            let part = Part::block(frame, key(LONG, HALF), high);
            for blend in BOTH {
                for hair in HAIRS.map(|power| 10f64.powi(-power)) {
                    for asked in [HALF - hair, HALF + hair] {
                        let what = format!("{blend:?} of {asked} on a key {high} high {stands}");
                        let within = if asked < HALF { 1e-7 } else { EXACT };
                        let taken = right_or_declined(&part, (blend, asked), within, &what);
                        assert!(
                            taken.is_some() || (asked < HALF && hair > SOLVED),
                            "{what}: declined"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_key_a_hair_from_as_high_as_half_its_width_is_never_built_wrong() {
    for (stands, frame) in standing() {
        for hair in HAIRS.map(|power| 10f64.powi(-power)) {
            for high in [HALF - hair, HALF + hair] {
                let part = Part::block(frame, key(LONG, HALF), high);
                for blend in BOTH {
                    let what = format!("{blend:?} of 5 on a key {high} high {stands}");
                    let taken = right_or_declined(&part, (blend, 5.0), 2.0 * EXACT, &what);
                    assert!(taken.is_some() || hair > SOLVED, "{what}: declined");
                }
            }
        }
    }
}

/// A key whose far end is `wider` in radius, its two lines tangent to both.
fn ends_apart(wider: f64) -> Contour {
    let far = DVec2::new(LONG, 0.0);
    // The angle at which both ends face the same way.
    let lean = (-wider / LONG).acos();
    let at = |centre: DVec2, radius: f64, angle: f64| centre + DVec2::from_angle(angle) * radius;
    let round = |center, turn| Run::Round { center, turn };
    Contour {
        corners: vec![
            at(DVec2::ZERO, HALF, -lean),
            at(far, HALF + wider, -lean),
            at(far, HALF + wider, lean),
            at(DVec2::ZERO, HALF, lean),
        ],
        runs: vec![
            Run::Straight,
            round(far, 2.0 * lean),
            Run::Straight,
            round(DVec2::ZERO, TAU - 2.0 * lean),
        ],
    }
}

#[test]
fn a_key_whose_ends_are_a_hair_apart_is_built_right_or_declined() {
    for (stands, frame) in standing() {
        for hair in HAIRS.map(|power| 10f64.powi(-power)) {
            for wider in [-hair, hair] {
                let part = Part::block(frame, ends_apart(wider), HIGH);
                for blend in BOTH {
                    let what = format!("{blend:?} of 5, an end {wider:e} wider, {stands}");
                    let taken = right_or_declined(&part, (blend, 5.0), 2.0 * EXACT, &what);
                    assert!(taken.is_some() || hair > SOLVED, "{what}: declined");
                }
            }
        }
    }
}

/// The middles and the areas of cells a disc is cut in, by rings and by rays.
fn cells_of_a_disc(centre: DVec2, radius: f64) -> impl Iterator<Item = (DVec2, f64)> {
    let count = 500;
    let share = move |rank: usize| (rank as f64 + 0.5) / count as f64;
    (0..count * count).map(move |cell| {
        let out = radius * share(cell / count);
        let at = centre + DVec2::from_angle(TAU * share(cell % count)) * out;
        (at, out * radius * TAU / (count * count) as f64)
    })
}

fn cells_of_a_box(low: DVec2, high: DVec2) -> impl Iterator<Item = (DVec2, f64)> {
    let count = 500;
    let cell = (high - low) / count as f64;
    (0..count * count).map(move |rank| {
        let place = DVec2::new((rank / count) as f64 + 0.5, (rank % count) as f64 + 0.5);
        (low + cell * place, cell.x * cell.y)
    })
}

/// How near a sum over cells comes to what it is summed for.
const SUMMED: f64 = 1e-4;

#[test]
fn a_cut_through_a_key_whose_top_is_gone_takes_what_it_meets() {
    let at = DVec2::new;
    for (stands, frame) in standing() {
        let is_far = stands == "tilted 3 m away";
        for high in [HIGH, HALF] {
            for blend in BOTH {
                let part = Part::block(frame, key(LONG, HALF), high);
                let what = format!("a key {high} high {stands}, {blend:?}");
                let blended = part.spent(&[part.edge(0)], blend, 5.0, &what);
                let through = [-1.0, high + 1.0];
                let cut = |named: &str, outline: Contour, span: [f64; 2], gone: f64, near: f64| {
                    let what = format!("{what}, {named}");
                    let after = less(&blended, outline, span)
                        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
                    let taken = blended.volume - after.volume;
                    assert!(
                        (taken - gone).abs() <= near * gone + blended.slack(),
                        "{what}: it takes {taken}, where the arithmetic gives {gone}"
                    );
                    after.is_sound(&what);
                    if is_far {
                        // Metres away the kernel weighs a ball a bore cuts to
                        // some 1e-7, on the body and on what its file gives.
                        let text = step::of(&after.body, 1.0).expect("the cut key is written");
                        let read = held::alone(&what, &text).volume();
                        assert!(
                            (read - after.volume).abs() <= 1e-6 * after.volume,
                            "{what}: {read} read back, where it holds {}",
                            after.volume
                        );
                    } else {
                        after.written(&what);
                    }
                };

                for (named, centre, radius) in [
                    ("a bore on the ridge", at(6.0, 4.0), 1.0),
                    ("a wide bore on the ridge", at(6.0, 4.0), 2.5),
                    ("a bore beside the ridge", at(6.0, 2.0), 1.0),
                    ("a bore over the ridge", at(6.0, 3.5), 1.0),
                    ("a bore where the ridge ends", at(0.0, 4.0), 1.0),
                    ("a wide bore where it ends", at(0.0, 4.0), 2.5),
                    ("a bore astride its end", at(0.7, 4.0), 1.0),
                    ("a bore in the round end", at(-2.0, 4.0), 1.0),
                ] {
                    // Far from the origin the volume of a cone an upright bore
                    // cuts is misread, by hundredths of what it takes, whatever
                    // laid the cone.
                    if is_far && matches!(blend, Blend::Chamfer) && centre.x < 1.0 {
                        continue;
                    }
                    let cells = cells_of_a_disc(centre, radius);
                    let gone = part.found_in_a_ridge(blend, cells, through);
                    cut(named, circle(centre, radius), through, gone, SUMMED);
                }
                for (named, low, top, span) in [
                    ("a groove across", at(5.0, -1.0), at(7.0, 9.0), high - 1.5),
                    ("a groove along", at(-9.0, 3.5), at(21.0, 4.5), high - 1.5),
                    ("a window on the ridge", at(5.0, 3.0), at(7.0, 5.0), -1.0),
                    ("its crest off", at(-9.0, -5.0), at(21.0, 13.0), high - 1.5),
                ] {
                    let span = [span, high + 1.0];
                    let gone = part.found_in_a_ridge(blend, cells_of_a_box(low, top), span);
                    cut(named, Contour::rectangle(low, top), span, gone, SUMMED);
                }
                let left = |long: f64| left_of_a_key(blend, [long, HALF, high]);
                for (named, low, gone) in [
                    ("cut in two across", at(6.0, -5.0), left(LONG) / 2.0),
                    (
                        "cut in two along its ridge",
                        at(-9.0, 4.0),
                        left(LONG) / 2.0,
                    ),
                    (
                        "cut where its ridge ends",
                        at(0.0, -5.0),
                        left(LONG) - left(0.0) / 2.0,
                    ),
                ] {
                    let half = Contour::rectangle(low, at(21.0, 13.0));
                    cut(named, half, through, gone, 0.0);
                }
            }
        }
    }
}

#[test]
fn a_key_with_something_in_the_way_is_declined_or_built_right() {
    let at = DVec2::new;
    let through = [-1.0, HIGH + 1.0];
    let across = Contour::rectangle(at(5.0, -1.0), at(6.0, 9.0));
    for (what, outline, span, clear) in [
        (
            "a bore in its middle",
            circle(at(6.0, 4.0), 1.0),
            through,
            false,
        ),
        (
            "a bore where its end comes to a point",
            circle(at(0.0, 4.0), 1.0),
            through,
            false,
        ),
        (
            "a pocket in its top",
            square(at(6.0, 4.0), 1.0),
            [5.0, 7.0],
            false,
        ),
        (
            "a tunnel under the slope",
            across.clone(),
            [3.0, 4.0],
            false,
        ),
        ("a tunnel under the blend", across, [0.5, 1.5], true),
        (
            "a void over the slope",
            square(at(6.0, 1.0), 0.3),
            [4.6, 5.6],
            false,
        ),
        (
            "a void under the ridge",
            square(at(6.0, 4.0), 0.5),
            [3.0, 4.0],
            true,
        ),
        (
            "a pit in its foot",
            square(at(6.0, 4.0), 1.0),
            [-1.0, 1.0],
            true,
        ),
        (
            "a hollow in its foot up to the slope",
            square(at(6.0, 1.0), 0.5),
            [-1.0, 5.0],
            false,
        ),
    ] {
        let part = Part::block(ground(), key(LONG, HALF), HIGH);
        let part = less(&part, outline, span).expect("the key is cut");
        for blend in BOTH {
            for asked in [HALF, 5.0] {
                let what = format!("{what}, {blend:?} of {asked}");
                let laid = blend.on(&part.body, &[part.edge(3)], asked);
                if clear {
                    let laid =
                        laid.unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
                    assert!(part.may_take(asked, laid.taken), "{what}: {}", laid.taken);
                    let blended = part.less_a_blend(laid.body, (blend, HALF));
                    blended.is_sound(&what);
                    blended.written(&what);
                } else {
                    assert_eq!(
                        laid.map(|laid| (laid.taken, laid.body.volume())).err(),
                        Some(Declined::Unsupported),
                        "{what}"
                    );
                }
            }
        }
    }
    let part = Part::block(ground(), key(LONG, HALF), HIGH);
    let boss = tool(&part.body, ground(), square(at(6.0, 4.0), 1.0), [HIGH, 8.0]);
    let bossed = part.body.union(&boss).expect("the boss is joined");
    for blend in BOTH {
        let laid = blend.on(&bossed, &[part.edge(0)], HALF);
        assert_eq!(
            laid.map(|laid| laid.taken).err(),
            Some(Declined::Unsupported),
            "a boss on its top, {blend:?}"
        );
    }
}

#[test]
fn a_key_a_void_is_shut_in_keeps_it_under_half_its_width_and_over() {
    let whole = Part::block(ground(), key(30.0, 6.0), 20.0);
    for void in VOIDS {
        let part = whole.around(void, DVec3::new(15.0, 6.0, 5.0));
        let what = format!("{void:?} shut in");
        for blend in BOTH {
            part.blended(&[part.edge(0)], blend, 2.0, &what);
            part.spent(&[part.edge(0)], blend, 9.0, &what);
        }
    }
}

#[test]
fn keys_drawn_at_random_tilted_and_far_are_built_right_or_declined() {
    let mut random = Random::seeded(1431);
    // Of the keys the width holds back, asked for half of it or more: how many
    // blends, and how many of them were built.
    let mut spent = [0; 2];
    let mut in_the_way = 0;
    for rank in 0..120 {
        let half = random.between(1.0, 6.0);
        let outline = key(half * random.between(0.2, 6.0), half);
        let [x, y, z] = [0; 3].map(|_| random.between(-1.0, 1.0));
        let far = [30.0, 300.0, 1700.0][random.below(3)];
        let to = DVec3::from_array([0; 3].map(|_| random.between(-far, far)));
        let frame = carried(DVec3::new(x, y, z + 1.5), random.between(0.0, 180.0), to);
        let mut part = Part::block(frame, outline, half * random.between(0.3, 3.0));
        let most = part.most();
        let asked = most * random.between(0.5, 2.0);
        let value = asked.min(most);
        let hollow = match rank % 2 {
            0 => None,
            _ => (0..100).find_map(|_| void(&mut random, &part, value)),
        };
        if let Some(cut) = &hollow {
            let shut_in = tool(&part.body, frame, cut.outline.clone(), cut.span);
            part.body = (part.body.difference(&shut_in)).expect("the void is cut");
            part.volume = part.body.volume();
        }
        let named = part.edge(random.below(part.runs()));
        for blend in BOTH {
            let what = format!(
                "key {rank} of {half}, {} long, {} high, at {to}, {blend:?} of {asked}, {}",
                part.length(0),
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
            if asked >= half && part.high() > half {
                spent[0] += 1;
                spent[1] += usize::from(built);
            }
        }
    }
    println!(
        "at half the width, [asked, built]: {spent:?}; {in_the_way} declined, with the void in \
         the matter taken off"
    );
    assert!(
        spent[1] > 30 && in_the_way > 5,
        "enough lose their top, and enough voids are in the way"
    );
}

#[test]
fn what_a_blend_leaves_of_a_key_is_the_same_piece_by_piece_and_run_by_run() {
    let part = Part::block(ground(), key(LONG, HALF), HIGH);
    let whole = (2.0 * HALF * LONG + PI * HALF * HALF) * HIGH;
    assert!((part.volume - whole).abs() <= 1e-12 * whole);
    for blend in BOTH {
        let by_runs = part.volume - part.taken_off(blend, HALF);
        let by_pieces = left_of_a_key(blend, [LONG, HALF, HIGH]);
        assert!(
            (by_runs - by_pieces).abs() <= 1e-12 * whole,
            "{blend:?}: {by_pieces} piece by piece, {by_runs} run by run"
        );
    }
}
