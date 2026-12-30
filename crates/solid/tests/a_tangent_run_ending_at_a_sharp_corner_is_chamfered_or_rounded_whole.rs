//! A run of tangent edges that ends at one sharp corner, where two of its
//! lines meet: the top of a teardrop, or of a plate with one corner left
//! sharp. A blend named by any edge of it goes the whole way round, and its two
//! ends meet on the plane halving the corner.
//!
//! Closes #1467.
//! - The top edge of the teardrop above is rounded and chamfered along the
//!   whole run, its two ends meeting at the tip, with the volume of a closed
//!   form —
//!   `a_teardrop_is_blended_the_whole_way_round_by_the_name_of_any_edge_of_its_top`,
//!   turned and far by
//!   `a_teardrop_turned_and_moved_in_space_is_blended_as_on_the_ground`, the
//!   edge at the tip by `the_two_ends_of_the_run_meet_in_one_edge_at_the_tip`,
//!   and what follows it by `a_hole_and_a_blend_of_its_foot_follow_a_blended_teardrop`.
//!   The closed form is held to a grid over the plan by
//!   `the_matter_a_run_with_a_tip_gives_is_what_a_grid_over_the_plan_measures`;
//!   the replay is in
//!   `crates/part/tests/a_tangent_run_ending_at_a_sharp_corner_is_replayed_by_name.rs`
//! - The same for a rounded rectangle with one corner left sharp —
//!   `a_plate_with_one_corner_left_sharp_is_blended_the_whole_way_round`, and
//!   sharper and blunter tips by `a_run_ending_at_a_sharper_or_a_blunter_tip_is_blended`
//!   and `outlines_with_one_tip_drawn_at_random_are_built_right_or_declined`
//! - A bore standing in the tip is declined by its name; a plain box and an
//!   outline with two sharp corners answer as before —
//!   `a_run_with_something_in_the_matter_its_tip_gives_is_declined`,
//!   `a_run_with_something_clear_of_its_tip_is_blended`,
//!   `a_run_with_a_post_standing_just_past_its_tip_is_blended`,
//!   `a_hollow_a_chamfer_of_the_tip_reaches_and_a_fillet_does_not_declines_the_chamfer_alone`,
//!   `an_outline_with_no_run_or_with_two_sharp_corners_answers_as_before`; and
//!   the corners that are no such tip by
//!   `a_run_ending_at_a_corner_that_is_no_tip_of_two_lines_is_declined`
//! - A value too large is reduced or declined by its name — reduced to the
//!   height of the walls by
//!   `a_teardrop_asked_for_its_height_or_more_is_blended_down_to_its_foot`,
//!   declined where its flat face comes to nothing by
//!   `a_teardrop_asked_for_its_round_s_radius_is_declined`, and where a line is
//!   too short for what the tip takes of it by
//!   `a_line_shorter_than_what_its_tip_takes_of_it_is_never_blended_crossed`
//!   and `a_line_in_two_pieces_the_one_at_the_tip_too_short_is_never_blended_crossed`;
//!   what the tip takes of a line is not read against the rest by
//!   `a_run_whose_back_is_near_only_what_its_tip_takes_of_a_line_is_blended`;
//!   an arc all but gone is held by
//!   `a_run_with_a_tip_is_blended_though_an_arc_all_but_as_tight_as_the_least_is_left`

mod step_reader;
mod tangent_runs;

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::soundness::Random;
use larissa_solid::{Declined, EdgeName};

use tangent_runs::at_random::built_right;
use tangent_runs::in_the_way::measured;
use tangent_runs::shut_in::Void;
use tangent_runs::tip::{rounded_or_sharp, set_back, teardrop};
use tangent_runs::{BOTH, Blend, Part, carried, circle, ground, square, tool};

const HIGH: f64 = 6.0;

fn a_teardrop() -> Part {
    Part::block(ground(), teardrop(), HIGH)
}

/// A plate 20 by 16, its corners rounded by 3 but the one at the origin.
fn one_corner_sharp() -> Contour {
    let sharp = Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0));
    rounded_or_sharp(&sharp.corners, &[0.0, 3.0, 3.0, 3.0])
}

/// A plate with a tip of `degrees` at the origin, its front 24 long and its other
/// side `side` long, its three other corners rounded.
fn with_a_tip_of(degrees: f64, side: f64, radii: [f64; 3]) -> Contour {
    let up = DVec2::from_angle(degrees.to_radians());
    let polygon = [
        DVec2::ZERO,
        DVec2::X * 24.0,
        DVec2::new(30.0, 8.0),
        up * side,
    ];
    rounded_or_sharp(&polygon, &[0.0, radii[0], radii[1], radii[2]])
}

/// The names a run may be asked by: each edge alone, two of them, then all.
fn each_way(part: &Part) -> Vec<Vec<EdgeName>> {
    let every = part.every_edge();
    let alone = every.iter().map(|edge| vec![edge.clone()]);
    alone
        .chain([vec![every[0].clone(), every[every.len() - 1].clone()]])
        .chain([vec![every[1].clone(), every[0].clone()], every.clone()])
        .collect()
}

/// Both blends of `asked` made at `value` whatever the run is named by, the
/// same body each time.
fn blended_each_way(part: &Part, [asked, value]: [f64; 2], what: &str) {
    for blend in BOTH {
        let laid: Vec<Part> = (each_way(part).iter())
            .map(|names| {
                let what = format!("{what}, named by {} edges", names.len());
                part.reduced(names, blend, [asked, value], &what)
            })
            .collect();
        for other in &laid[1..] {
            let same = other.body.edge_names() == laid[0].body.edge_names()
                && other.body.faces() == laid[0].body.faces()
                && (other.body.volume() - laid[0].body.volume()).abs() <= part.slack();
            assert!(same, "{what}, {blend:?}: another body by another name");
        }
    }
}

fn declined(part: &Part, edges: &[EdgeName], value: f64, what: &str) {
    for blend in BOTH {
        let laid = blend.on(&part.body, edges, value);
        assert_eq!(
            laid.map(|laid| (laid.taken, laid.body.volume())).err(),
            Some(Declined::Unsupported),
            "{what}, {blend:?} of {value}"
        );
    }
}

fn each_edge_declined(part: &Part, value: f64, what: &str) {
    for run in 0..part.runs() {
        declined(
            part,
            &[part.edge(run)],
            value,
            &format!("{what}, run {run}"),
        );
    }
}

/// `part` with `outline` joined to it, or cut out of it, between two heights.
fn joined(mut part: Part, outline: Contour, span: [f64; 2]) -> Part {
    let more = tool(&part.body, part.frame, outline, span);
    part.body = part.body.union(&more).expect("joined");
    part.volume = part.body.volume();
    part
}

fn less(mut part: Part, outline: Contour, span: [f64; 2]) -> Part {
    let cut = tool(&part.body, part.frame, outline, span);
    part.body = part.body.difference(&cut).expect("cut");
    part.volume = part.body.volume();
    part
}

/// What a blend of the teardrop takes off, worked out by hand: `40·A` for its
/// two lines, `t·(15·A − M)` for its arc, less `2·(4/3)·M` where they meet, `A`
/// the section's area and `M` its moment about the wall.
const TAKEN_OFF: [(Blend, f64, f64); 6] = [
    (Blend::Chamfer, 0.5, 13.1557974),
    (Blend::Fillet, 0.5, 5.6674465),
    (Blend::Chamfer, 5.9, 1609.5257861),
    (Blend::Fillet, 5.9, 725.2029335),
    (Blend::Chamfer, HIGH, 1660.2911999),
    (Blend::Fillet, HIGH, 748.7700103),
];

#[test]
fn the_matter_a_run_with_a_tip_gives_is_what_a_grid_over_the_plan_measures() {
    let drop = a_teardrop();
    assert!((drop.volume - 4789.3015380).abs() < 1e-6, "{}", drop.volume);
    for (blend, value, expected) in TAKEN_OFF {
        let summed = drop.taken_off(blend, value);
        assert!(
            (summed - expected).abs() < 1e-6,
            "{blend:?} of {value}: {summed}"
        );
    }
    for (what, outline) in [
        ("a teardrop", teardrop()),
        ("a plate with one corner sharp", one_corner_sharp()),
        ("a tip of 40", with_a_tip_of(40.0, 24.0, [3.0; 3])),
        ("a tip of 150", with_a_tip_of(150.0, 12.0, [3.0; 3])),
    ] {
        let part = Part::block(ground(), outline, HIGH);
        for blend in BOTH {
            for value in [1.6, 2.9] {
                let (summed, grid) = (part.taken_off(blend, value), measured(&part, blend, value));
                assert!(
                    (summed - grid).abs() <= 1e-3 * summed,
                    "{what}, {blend:?} of {value}: {summed} run by run, {grid} off the grid"
                );
            }
        }
    }
    for blend in BOTH {
        let (summed, grid) = (drop.taken_off(blend, HIGH), measured(&drop, blend, HIGH));
        assert!(
            (summed - grid).abs() <= 1e-3 * summed,
            "down to the foot, {blend:?}: {summed} run by run, {grid} off the grid"
        );
    }
}

#[test]
fn a_teardrop_is_blended_the_whole_way_round_by_the_name_of_any_edge_of_its_top() {
    for value in [0.5, 5.9] {
        blended_each_way(&a_teardrop(), [value; 2], "a teardrop");
    }
}

#[test]
fn a_teardrop_turned_and_moved_in_space_is_blended_as_on_the_ground() {
    let axis = DVec3::new(1.0, -2.0, 0.5);
    for (degrees, to) in [
        (38.0, DVec3::new(-12.0, 7.0, 31.0)),
        (113.0, DVec3::new(1800.0, -1900.0, 1450.0)),
    ] {
        let part = Part::block(carried(axis, degrees, to), teardrop(), HIGH);
        for blend in BOTH {
            for (value, run) in [(0.5, 0), (0.5, 1), (5.9, 2)] {
                let what = format!("turned by {degrees}, run {run}");
                part.blended(&[part.edge(run)], blend, value, &what);
            }
        }
    }
}

#[test]
fn the_two_ends_of_the_run_meet_in_one_edge_at_the_tip() {
    let part = a_teardrop();
    let (top, low) = (
        DVec3::new(35.0 - 0.5 / 0.6, 20.0, HIGH),
        DVec3::new(35.0, 20.0, HIGH - 0.5),
    );
    for blend in BOTH {
        let laid = blend
            .on(&part.body, &[part.edge(0)], 0.5)
            .unwrap_or_else(|why| panic!("{blend:?}: declined, {why:?}"));
        let edges = laid.body.edges();
        let ending = |at: DVec3| {
            let ends = edges.iter().flat_map(|edge| edge.ends);
            ends.filter(|end| end.distance(at) < 1e-9).count()
        };
        let between = edges.iter().filter(|edge| {
            let [one, other] = edge.ends;
            one.distance(top).min(other.distance(top)) < 1e-9
                && one.distance(low).min(other.distance(low)) < 1e-9
        });
        assert_eq!(
            between.count(),
            1,
            "{blend:?}: one edge from {top} to {low}"
        );
        assert_eq!(
            [ending(top), ending(low)],
            [3, 4],
            "{blend:?}: the edges there"
        );
        let corners: Vec<DVec3> = (edges.iter().flat_map(|edge| edge.ends))
            .filter(|end| end.distance(low) < 2.0)
            .filter(|end| end.distance(top) > 1e-9 && end.distance(low) > 1e-9)
            .collect();
        assert_eq!(corners, [], "{blend:?}: no other corner about the tip");
    }
}

#[test]
fn every_edge_of_a_blended_teardrop_is_found_by_its_name_and_later_faces_count_on() {
    let by_two = Part::block(
        ground(),
        Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0)),
        HIGH,
    );
    let part = a_teardrop();
    for blend in BOTH {
        let alone = blend
            .on(&by_two.body, &[by_two.edge(0)], 0.5)
            .expect("an edge alone is blended");
        let laid = blend
            .on(&part.body, &[part.edge(1)], 0.5)
            .unwrap_or_else(|why| panic!("{blend:?}: declined, {why:?}"));
        assert_eq!(
            laid.body.faces_end() - part.body.faces_end(),
            alone.body.faces_end() - by_two.body.faces_end(),
            "{blend:?}: the numbers the run takes, for those of an edge alone"
        );
        let edges = laid.body.edges();
        assert_eq!(edges.len(), 15, "{blend:?}");
        for (rank, edge) in edges.iter().enumerate() {
            let twice = edges[..rank].iter().any(|other| other.name == edge.name);
            let length = laid.body.length_of(&edge.name);
            assert!(
                !twice
                    && laid.body.lost(&edge.name).is_none()
                    && length.is_some_and(|length| (length - edge.length).abs() < 1e-9),
                "{blend:?}: {:?} is {length:?} long by its name, {} laid",
                edge.name,
                edge.length
            );
        }
    }
}

#[test]
fn a_hole_and_a_blend_of_its_foot_follow_a_blended_teardrop() {
    let part = a_teardrop();
    for blend in BOTH {
        let laid = part.blended(&[part.edge(1)], blend, 1.5, "a teardrop");
        let drilled = laid.drilled(DVec2::new(10.0, 20.0), 4.0);
        drilled.is_sound("a hole in its flat top");
        drilled.written("a hole in its flat top");
        let foot = laid.turned_over();
        for run in [0, 1] {
            foot.blended(&[foot.edge(run)], blend, 1.5, "its foot after its top");
        }
    }
}

/// At the walls' height they are gone, and the blend ends on the edges of the
/// foot; past it the value is reduced to that height, as a closed run's is.
#[test]
fn a_teardrop_asked_for_its_height_or_more_is_blended_down_to_its_foot() {
    let part = a_teardrop();
    blended_each_way(&part, [HIGH; 2], "a teardrop");
    for blend in BOTH {
        for (asked, run) in [(6.5, 0), (14.0, 1), (40.0, 2)] {
            part.reduced(&[part.edge(run)], blend, [asked, HIGH], "a teardrop");
        }
        for under in [1e-10, 1e-8, 1e-6, 1e-3] {
            let what = format!("a teardrop, {blend:?}, {under} under its height");
            built_right(&part, &part.edge(1), (blend, HIGH - under), 0.0, &what);
        }
    }
}

/// Every line and the arc of a teardrop touch one circle, the arc's own: set
/// back by its radius, the flat face is a point. Under it, it is blended.
#[test]
fn a_teardrop_asked_for_its_round_s_radius_is_declined() {
    let part = Part::block(ground(), teardrop(), 20.0);
    for blend in BOTH {
        part.blended(&[part.edge(0)], blend, 14.0, "a high teardrop");
    }
    for asked in [15.0, 16.0, 20.0, 40.0] {
        each_edge_declined(&part, asked, "a teardrop higher than its round is wide");
    }
}

#[test]
fn a_plate_with_one_corner_left_sharp_is_blended_the_whole_way_round() {
    let part = Part::block(ground(), one_corner_sharp(), HIGH);
    assert_eq!(part.runs(), 7, "four lines and three arcs");
    for value in [0.5, 2.6] {
        blended_each_way(&part, [value; 2], "one corner sharp");
    }
    for blend in BOTH {
        for (asked, run) in [(3.0, 0), (5.0, 1), (40.0, 6)] {
            part.reduced(&[part.edge(run)], blend, [asked, 3.0], "one corner sharp");
        }
    }
}

#[test]
fn a_run_ending_at_a_sharper_or_a_blunter_tip_is_blended() {
    for (degrees, side) in [(25.0, 30.0), (40.0, 24.0), (120.0, 12.0), (165.0, 12.0)] {
        let outline = with_a_tip_of(degrees, side, [2.5, 3.0, 2.0]);
        let part = Part::block(ground(), outline, HIGH);
        for blend in BOTH {
            for (value, run) in [(0.5, 0), (1.5, 1)] {
                let what = format!("a tip of {degrees}, run {run}");
                part.blended(&[part.edge(run)], blend, value, &what);
            }
        }
    }
}

/// A plate with a tip of `degrees` at the origin whose side is a line `short`
/// long, before a round of `radius`; its other corners are rounded as much.
fn with_a_short_side(degrees: f64, radius: f64, short: f64) -> Contour {
    let up = DVec2::from_angle(degrees.to_radians());
    let far = DVec2::new(50.0, 40.0);
    let mut side = short;
    for _ in 0..100 {
        let turn = (up * side - far).angle_to(-up);
        side = short + radius * (turn / 2.0).tan();
    }
    let polygon = [DVec2::ZERO, DVec2::X * 50.0, far, up * side];
    rounded_or_sharp(&polygon, &[0.0, radius, radius, radius])
}

/// A tip takes `v·cot(θ/2)` of each of its two lines. Where one is shorter than
/// that at a value its round would still give, the run is blended under it,
/// and past it declined, or made at no more than the line gives.
#[test]
fn a_line_shorter_than_what_its_tip_takes_of_it_is_never_blended_crossed() {
    for (degrees, radius, short) in [(90.0, 5.0, 2.0), (45.0, 4.0, 5.0), (140.0, 8.0, 2.0)] {
        let part = Part::block(ground(), with_a_short_side(degrees, radius, short), 12.0);
        let side = part.runs() - 1;
        assert!((part.length(side) - short).abs() < 1e-9, "the short side");
        let most = short * (f64::to_radians(degrees) / 2.0).tan();
        assert!(most < 0.8 * radius, "the line binds before the round");
        for blend in BOTH {
            for run in [0, side - 1, side] {
                let what = format!("a tip of {degrees} beside a line of {short}, run {run}");
                let edge = [part.edge(run)];
                part.blended(&edge, blend, 0.9 * most, &what);
                for asked in [1.02 * most, (most + radius) / 2.0, radius, 11.0, 30.0] {
                    let what = format!("{what}, {blend:?} of {asked}");
                    never_crossed(&part, &edge, (blend, asked), most, &what);
                }
            }
        }
    }
}

/// The teardrop's first line in two, a piece of `first` at the tip and the rest
/// all but straight on: 6e-8 out where they meet, enough for a raise to keep
/// two walls there, and few enough for the run to go on. The tip takes 4/3 of
/// the value off that piece alone.
#[test]
fn a_line_in_two_pieces_the_one_at_the_tip_too_short_is_never_blended_crossed() {
    for first in [0.4, 2.0] {
        let mut outline = teardrop();
        let way = (outline.corners[1] - outline.corners[0]).normalize();
        outline
            .corners
            .insert(1, outline.corners[0] + way * first - way.perp() * 6e-8);
        outline.runs.insert(0, Run::Straight);
        let part = Part::block(ground(), outline, HIGH);
        let most = first * 0.75;
        for blend in BOTH {
            for run in 0..4 {
                let edge = [part.edge(run)];
                let what = format!("a first piece of {first}, run {run}");
                part.blended(&edge, blend, 0.9 * most, &what);
                for asked in [1.02 * most, 1.5 * most, 4.0 * most, 40.0] {
                    let what = format!("{what}, {blend:?} of {asked}");
                    never_crossed(&part, &edge, (blend, asked), most, &what);
                }
            }
        }
    }
}

/// Holds a blend of more than a line of the run gives declined by its name,
/// or made at no more than that.
fn never_crossed(
    part: &Part,
    edge: &[EdgeName],
    (blend, asked): (Blend, f64),
    most: f64,
    what: &str,
) {
    match blend.on(&part.body, edge, asked) {
        Err(declined) => assert_eq!(declined, Declined::Unsupported, "{what}"),
        Ok(laid) => {
            assert!(laid.taken <= most + 1e-6, "{what}: at {}", laid.taken);
            let after = part.less_a_blend(laid.body, (blend, laid.taken));
            after.is_sound(what);
            after.written(what);
        }
    }
}

/// Made at the radius of its least round, a blend leaves the next one, wider
/// by a hair, an arc that short: the kernel holds it down to four of the
/// lengths it tells two cuts apart by, some 2e-6 of a plate this size.
#[test]
fn a_run_with_a_tip_is_blended_though_an_arc_all_but_as_tight_as_the_least_is_left() {
    let plate = Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0)).corners;
    for wider in [1e-2, 5e-4, 1e-5, 3e-6] {
        let outline = rounded_or_sharp(&plate, &[0.0, 1.0, 1.0 + wider, 2.0]);
        assert!(set_back(&outline, 1.0).is_some(), "{wider}: room");
        let part = Part::block(ground(), outline, HIGH);
        for blend in BOTH {
            for run in [0, 3] {
                let what = format!("a round wider by {wider}, {blend:?}");
                built_right(&part, &part.edge(run), (blend, 1.7), 0.0, &what);
            }
        }
    }
}

/// An outline drawn at random, one of its corners sharp and the others round.
fn drawn_with_a_tip(random: &mut Random) -> Contour {
    let count = 3 + random.below(4);
    let reach = random.between(18.0, 30.0);
    let turned = random.between(0.0, 1.0);
    let polygon: Vec<DVec2> = (0..count)
        .map(|rank| {
            let step = 2.0 * PI / count as f64;
            let off = random.between(-0.3, 0.3) * step;
            DVec2::from_angle(turned + rank as f64 * step + off) * reach
        })
        .collect();
    let sharp = random.below(count);
    let radii: Vec<f64> = (0..count)
        .map(|rank| match rank == sharp {
            true => 0.0,
            false => random.between(0.5, 2.5),
        })
        .collect();
    rounded_or_sharp(&polygon, &radii)
}

/// Never wrong; and built wherever the outline set back is a whole outline,
/// but for the few a guard may decline out of doubt.
#[test]
fn outlines_with_one_tip_drawn_at_random_are_built_right_or_declined() {
    let mut random = Random::seeded(1467);
    let (mut roomy, mut built) = (0, 0);
    for draw in 0..60 {
        let outline = drawn_with_a_tip(&mut random);
        let part = Part::block(ground(), outline, random.between(2.0, 8.0));
        let asked = random.between(0.1, 2.5);
        let named = part.edge(random.below(part.runs()));
        let room = set_back(&part.outline, asked.min(part.most())).is_some();
        for blend in BOTH {
            let what = format!("draw {draw}, {blend:?} of {asked}");
            let doubt = f64::MIN_POSITIVE;
            let is_built = built_right(&part, &named, (blend, asked), doubt, &what);
            assert!(room || !is_built, "{what}: built where its set-backs cross");
            roomy += usize::from(room);
            built += usize::from(is_built);
        }
    }
    assert!(roomy >= 60, "only {roomy} of 120 have the room");
    assert!(
        10 * built >= 9 * roomy,
        "{built} built, of {roomy} that have the room"
    );
}

/// In the matter either blend of 0.5 takes at the tip: a bore, upright or
/// leaning, a hollow or a ball shut in, and matter raised on the top or against
/// a wall.
#[test]
fn a_run_with_something_in_the_matter_its_tip_gives_is_declined() {
    let at_the_tip = |back: f64| DVec2::new(35.0 - back, 20.0);
    let drop = a_teardrop;
    let against = |span| {
        // Across the lower wall, 5 from the tip along it.
        let middle = at_the_tip(4.0) - DVec2::Y * 3.0;
        joined(drop(), square(middle, 0.8), span)
    };
    for (what, part) in [
        (
            "a bore",
            less(drop(), circle(at_the_tip(0.7), 0.2), [-1.0, 7.0]),
        ),
        (
            "a bore over both set-backs",
            less(drop(), circle(at_the_tip(1.5), 0.8), [-1.0, 7.0]),
        ),
        (
            "a hollow shut in",
            less(drop(), square(at_the_tip(0.3), 0.04), [5.7, 5.95]),
        ),
        (
            "a blind hole from below",
            less(drop(), square(at_the_tip(0.3), 0.04), [-1.0, 5.95]),
        ),
        (
            "a raise on the top",
            joined(drop(), square(at_the_tip(0.8), 0.1), [HIGH, HIGH + 2.0]),
        ),
        (
            "a raise against a wall, up past the top",
            against([0.0, 8.0]),
        ),
        (
            "a raise against a wall, up to the blend",
            against([0.0, 5.8]),
        ),
        (
            "a ball shut in",
            drop().around(
                Void::Ball { radius: 0.08 },
                at_the_tip(0.4).extend(HIGH - 0.12),
            ),
        ),
        (
            "a leaning bore",
            bored_leaning(at_the_tip(0.5).extend(HIGH - 0.1), 0.08),
        ),
    ] {
        // The third run is the one the raise against a wall cuts in two.
        for run in [0, 1] {
            declined(&part, &[part.edge(run)], 0.5, &format!("{what}, run {run}"));
        }
    }
}

/// The teardrop less a bore through `at`, leaning by 0.4 for 1 away from the
/// tip as it goes down.
fn bored_leaning(at: DVec3, radius: f64) -> Part {
    let part = a_teardrop();
    let across = Frame {
        origin: at,
        u: DVec3::Y,
        v: DVec3::new(-1.0, 0.0, 0.4).normalize(),
    };
    let bore = tool(
        &part.body,
        across,
        circle(DVec2::ZERO, radius),
        [-20.0, 20.0],
    );
    // Cut by two level planes, it holds a cylinder's matter all the same.
    let long = HIGH * 1.0f64.hypot(0.4);
    Part {
        body: part.body.difference(&bore).expect("bored"),
        volume: part.volume - PI * radius * radius * long,
        curved: part.curved + 2.0 * PI * radius * long,
        ..part
    }
}

/// Its top 0.1 or 0.2 down and its nearest corner 0.248 back from the wall,
/// where a chamfer of 0.5 goes 0.252 deep and a fillet no more than 0.068.
#[test]
fn a_hollow_a_chamfer_of_the_tip_reaches_and_a_fillet_does_not_declines_the_chamfer_alone() {
    for span in [[5.7, 5.9], [-1.0, 5.8]] {
        let part = less(a_teardrop(), square(DVec2::new(34.4, 20.0), 0.08), span);
        for run in 0..3 {
            let (edge, what) = ([part.edge(run)], format!("a hollow at {span:?}, run {run}"));
            let laid = Blend::Chamfer.on(&part.body, &edge, 0.5);
            let taken = laid.map(|laid| laid.taken).err();
            assert_eq!(taken, Some(Declined::Unsupported), "{what}: the chamfer");
            part.blended(&edge, Blend::Fillet, 0.5, &what);
        }
    }
}

#[test]
fn a_run_with_something_clear_of_its_tip_is_blended() {
    let part = a_teardrop();
    let bored = part.drilled(DVec2::new(33.4, 20.0), 0.2);
    let hollowed = {
        let body = less(
            a_teardrop(),
            circle(DVec2::new(33.4, 20.0), 0.2),
            [-1.0, 5.3],
        );
        Part {
            curved: body.curved + PI * 0.4 * 5.3,
            ..body
        }
    };
    let ball = a_teardrop().around(Void::Ball { radius: 0.3 }, DVec3::new(32.5, 20.0, 5.0));
    let leaning = bored_leaning(DVec3::new(32.5, 20.0, 5.0), 0.3);
    for (what, part) in [
        ("a bore clear of it", bored),
        ("a blind hole", hollowed),
        ("a ball shut in", ball),
        ("a leaning bore", leaning),
    ] {
        for blend in BOTH {
            for run in [0, 1] {
                part.blended(&[part.edge(run)], blend, 0.5, &format!("{what}, run {run}"));
            }
        }
    }
}

/// A post apart from the part, 0.3 past the tip and nearest to it, yet on the
/// matter's side of one of its two lines carried on.
#[test]
fn a_run_with_a_post_standing_just_past_its_tip_is_blended() {
    let sharper = Part::block(ground(), with_a_tip_of(40.0, 24.0, [3.0; 3]), HIGH);
    for (what, part, tip, ways) in [
        (
            "a teardrop",
            a_teardrop(),
            DVec2::new(35.0, 20.0),
            [45.0, -45.0],
        ),
        ("a tip of 40", sharper, DVec2::ZERO, [160.0, 240.0]),
    ] {
        for way in ways {
            let at = tip + DVec2::from_angle(f64::to_radians(way)) * 0.3;
            let part = joined(
                Part::block(ground(), part.outline.clone(), HIGH),
                square(at, 0.01),
                [-1.0, HIGH + 1.0],
            );
            for blend in BOTH {
                for run in [0, 1, part.runs() - 1] {
                    let what = format!("{what}, a post towards {way}, run {run}, {blend:?}");
                    built_right(&part, &part.edge(run), (blend, 0.5), 0.0, &what);
                }
            }
        }
    }
}

/// A plate square at the origin, its front a line, its back one arc of 80
/// degrees from a round of `value` at the front's far end to another at the top
/// of a side 1.06 times the value long. At that value the rounds come to points,
/// and the back stands nearer than that to the front set back whole, but only
/// where the tip takes it.
fn a_low_arch(value: f64) -> Contour {
    let turn = 80f64.to_radians();
    let [far, near] = [DVec2::new(11.0, 1.0), DVec2::new(1.0, 1.06)].map(|at| at * value);
    let chord = near - far;
    let radius = chord.length() / (2.0 * (turn / 2.0).sin());
    let starts = chord.to_angle() - turn / 2.0;
    let out = |heading: f64| -DVec2::from_angle(heading).perp();
    let center = far - out(starts) * radius;
    let ends = starts + turn;
    Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::X * far.x,
            far + out(starts) * value,
            near + out(ends) * value,
            DVec2::Y * near.y,
        ],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: far,
                turn: starts,
            },
            Run::Round { center, turn },
            Run::Round {
                center: near,
                turn: 1.5 * PI - ends,
            },
            Run::Straight,
        ],
    }
}

#[test]
fn a_run_whose_back_is_near_only_what_its_tip_takes_of_a_line_is_blended() {
    let part = Part::block(ground(), a_low_arch(2.0), HIGH);
    assert!(set_back(&part.outline, 2.0).is_some(), "it has the room");
    let ends = part.outline.corners[3];
    let [lost, kept] = [0.0, 2.0].map(|along| ends.distance(DVec2::new(along, 2.0)));
    assert!(
        lost < 1.9 && kept > 2.05,
        "the back ends {lost} from where the front set back whole would, {kept} from where it does"
    );
    for blend in BOTH {
        for run in 0..5 {
            for asked in [2.0, 3.0] {
                let what = format!("a low arch, run {run}");
                part.reduced(&[part.edge(run)], blend, [asked, 2.0], &what);
            }
        }
    }
}

/// The matter a section of `value` takes off an edge `long` at each distance
/// back from its wall, by Simpson's rule along the sine of an angle, over which
/// a round's depth runs smoothly.
fn under_the_section(blend: Blend, value: f64, long: impl Fn(f64) -> f64) -> f64 {
    let steps = 400;
    let slice = |step: u32| {
        let (sin, cos) = (f64::from(step) * FRAC_PI_2 / f64::from(steps)).sin_cos();
        let back = value * (1.0 - cos);
        blend.depth(value, back) * long(back) * value * sin
    };
    let summed: f64 = (1..steps)
        .map(|step| slice(step) * f64::from(2 + 2 * (step % 2)))
        .sum();
    (slice(0) + summed + slice(steps)) * FRAC_PI_2 / f64::from(3 * steps)
}

/// A plain box, a D, and a plate with two corners left sharp, or cut off: each
/// edge blended alone where it was, over its own length, and declined where it
/// runs on smoothly.
#[test]
fn an_outline_with_no_run_or_with_two_sharp_corners_answers_as_before() {
    let plate = Contour::rectangle(DVec2::ZERO, DVec2::new(20.0, 16.0)).corners;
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
    let beside = rounded_or_sharp(&plate, &[0.0, 0.0, 3.0, 3.0]);
    let across = rounded_or_sharp(&plate, &[0.0, 3.0, 0.0, 3.0]);
    for (what, outline, alone) in [
        ("a box", Contour::straight(plate), vec![0, 1, 2, 3]),
        ("a D", d, vec![0]),
        ("two corners sharp, one beside the other", beside, vec![0]),
        (
            "two corners sharp, one across from the other",
            across,
            vec![],
        ),
    ] {
        let part = Part::block(ground(), outline, HIGH);
        for run in 0..part.runs() {
            let what = format!("{what}, run {run}");
            let edge = [part.edge(run)];
            if !alone.contains(&run) {
                declined(&part, &edge, 0.8, &what);
                continue;
            }
            for blend in BOTH {
                let laid = blend
                    .on(&part.body, &edge, 0.8)
                    .unwrap_or_else(|why| panic!("{what}: declined, {why:?}"));
                let gone = part.volume - laid.body.volume();
                // Over the length the outline leaves it at each depth: between
                // its two square ends, or, on the D, the two sides of its round.
                let long = |back: f64| match part.runs() {
                    2 => 2.0 * (25.0 - back * back).sqrt(),
                    _ => part.length(run),
                };
                let expected = under_the_section(blend, 0.8, long);
                assert!(
                    (gone - expected).abs() <= part.slack(),
                    "{what}, {blend:?}: {gone} gone, for {expected} along that edge alone"
                );
            }
        }
    }
}

#[test]
fn a_run_ending_at_a_corner_that_is_no_tip_of_two_lines_is_declined() {
    // A quarter turn about (10, 0) arriving square on a line at the origin.
    let of_an_arc = Contour {
        corners: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0]]
            .map(DVec2::from)
            .to_vec(),
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::new(20.0, 5.0),
                turn: PI,
            },
            Run::Straight,
            Run::Round {
                center: DVec2::X * 10.0,
                turn: FRAC_PI_2,
            },
        ],
    };
    let part = Part::block(ground(), of_an_arc, HIGH);
    each_edge_declined(&part, 0.8, "a tip of a line and an arc");

    let pocket = Part::pocketed(ground(), teardrop(), 4.0);
    each_edge_declined(
        &pocket,
        0.5,
        "a pocket's rim, its corner hollow in the matter",
    );

    let bracket = [
        [0.0, 0.0],
        [24.0, 0.0],
        [24.0, 10.0],
        [10.0, 10.0],
        [10.0, 20.0],
        [0.0, 20.0],
    ];
    let hollow = rounded_or_sharp(&bracket.map(DVec2::from), &[3.0, 2.0, 3.5, 0.0, 2.5, 3.0]);
    let part = Part::block(ground(), hollow, HIGH);
    each_edge_declined(&part, 0.8, "a bracket whose hollow corner alone is sharp");

    let from_the_tip = [[35.0, 20.0], [30.0, 21.0], [30.0, 19.0]];
    let boss = Contour::straight(from_the_tip.map(DVec2::from).to_vec());
    let part = joined(a_teardrop(), boss, [HIGH, HIGH + 2.0]);
    each_edge_declined(
        &part,
        0.5,
        "a raise from the tip, more than three edges there",
    );

    let mut part = Part::block(ground(), one_corner_sharp(), HIGH);
    let across = Frame {
        origin: DVec3::new(-1.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let under_the_front = [[-3.0, -1.0], [0.7, -1.0], [0.0, 6.0], [-3.0, 6.0]];
    let wedge = Contour::straight(under_the_front.map(DVec2::from).to_vec());
    let wedge = tool(&part.body, across, wedge, [0.0, 22.0]);
    part.body = part.body.difference(&wedge).expect("the front is cut back");
    for run in 0..part.runs() {
        let what = format!("the tip's front leaning, run {run}");
        declined(&part, &[part.edge(run)], 0.8, &what);
    }
}
