//! A body whose round face is a shallow slice of a torus of a very large tube
//! holds the volume of its arithmetic, and the face its area, however far round
//! the body is turned and on whichever side of it the arc stands.
//!
//! A tube wider than the circle it turns about meets the axis at two poles, and
//! the face of a ring turned part way reaches neither. The chart such a face is
//! read in is one whole turn of the tube, centred on its crest, the place of it
//! furthest from the axis, so that all of the tube on the body's side of the
//! axis stands in it in one piece. Only the chart of a tube that meets no axis
//! is centred on the arc's middle.
//!
//! The day this was written, every chart was. On a very large tube the poles
//! stand all but half a turn from each other, one of them a hair from the arc
//! and the other just past the end of that chart, folded onto its other end,
//! over the arc instead of under it. Every place of the face then read as
//! standing at that pole, and the face was closed along a floor it never
//! reaches. The ring below, 10 to 15 out and 4 high, crowned by a tube of
//! 20 000 and turned half a turn, read 6.906e4 for 785.4 that day, carried by
//! (3, 2, 1), and a millionth off resting on the origin.
//!
//! It is not only for large tubes. The same ring standing on its arc, the tube
//! of 12.6 where the ring's middle is at 12.5, read 299 for 818 turned half a
//! turn, and 113 396 carried 1 000 away. A dome whose arc is highest away from
//! its axis, and reaches the axis at one of the two poles, read 2.4e7 for 177
//! turned a quarter of a turn at a tube of 200.
//!
//! A ring whose top and bottom are both arcs of one circle has two slices of one
//! torus, read in one chart: centred on either arc, it does not hold the other,
//! wherever its poles are put. From 1 to 7 out, its circle of 5 centred 4 out,
//! it read -281 for 706 turned half a turn, and was drawn with no underside,
//! turned whole as well as part way. From 10 to 15 out, at any tube from 12.6 to
//! 200 and turned part way, cutting it in two was declined.
//!
//! But for that ring a whole turn was right, and so were the faces of a sphere,
//! and of a tube whose centre turns far out from the axis, as that of a plate's
//! edge does: they are held here beside the others. The arithmetic of a part turn
//! is its share of the whole turn's, which the file named below holds to decimals.
//!
//! Closes #1316 — the whole transcription is in
//! `crates/solid/tests/a_shallow_cap_of_a_very_large_sphere_holds_its_exact_volume.rs`;
//! these are its second criterion where the body is turned part of a turn, or
//! its arc is not the crown of it. Each is held at tubes of 200, 2 000, 20 000
//! and 200 000, volume and area to 1e-9 relative, resting on the origin, carried
//! 1 000 away and carried by (3, 2, 1).
//! - The same for a shallow slice of a torus of a large tube turned a quarter of
//!   a turn, half a turn, and two angles that are no share of a turn, one on
//!   each side of the half — crowned,
//!   `a_ring_crowned_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top`;
//!   hollowed,
//!   `a_ring_hollowed_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top`;
//!   the arc under the ring, crowned and hollowed,
//!   `a_ring_standing_on_its_arc_turned_part_way_holds_its_volume_and_its_foot`;
//!   the arc reaching the axis at one pole,
//!   `a_dome_highest_away_from_its_axis_turned_part_way_holds_its_volume_and_its_top`;
//!   and the edge of a plate, crowned and hollowed,
//!   `a_plate_whose_edge_is_an_arc_turned_part_way_holds_its_volume_and_its_edge`
//! - the same for the dome of the first criterion, whose face is a sphere's —
//!   `a_dome_of_a_very_large_sphere_turned_part_way_holds_its_volume_and_its_cap`
//! - the same slices turned whole, where only the crowns are held by the other
//!   file —
//!   `each_slice_hollowed_or_standing_on_its_arc_holds_its_volume_and_its_area_turned_whole`
//! - the same where the tube is as wide as the ring's own circle, or a little
//!   narrower or wider, so that the poles come together, or part, or are none —
//!   `a_ring_of_a_tube_as_wide_as_its_circle_holds_its_volume_and_its_area_turned_whole`,
//!   `a_ring_of_a_tube_as_wide_as_its_circle_holds_its_volume_and_its_area_turned_part_way`
//! - the same for a ring whose top and bottom are both arcs of one circle, at
//!   tubes from 12.6 to 20 000, turned whole and part way —
//!   `a_ring_of_one_circle_holds_its_volume_and_its_top_turned_whole_and_part_way`;
//!   at ordinary sizes the triangles it is drawn with hold it too, to a
//!   thousandth —
//!   `a_ring_of_one_circle_is_drawn_whole_turned_whole_and_part_way`
//! - the same for what a cut leaves of a ring of ordinary size turned part way,
//!   at tubes from 12.6 to 200: half of the ring of one circle, cut level, which
//!   was always declined —
//!   `half_a_ring_of_one_circle_cut_level_through_its_middle_holds_half_its_volume`;
//!   and, cut by a plane through the axis, half of that ring, always declined
//!   too, and of the rings standing on their arc, declined or read wrong but for
//!   a few —
//!   `half_a_ring_cut_by_a_plane_through_its_axis_holds_half_its_volume`

mod large_rounds;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::DVec3;
use larissa_solid::Body;
use larissa_solid::profile::Frame;

use large_rounds::arithmetic::ring_of_one_circle_volume;
use large_rounds::bodies::{later_half, lower_half, ring_of_one_circle};
use large_rounds::kernel::{drawn_volume, upright, upside_down};
use large_rounds::rounds::{
    Round, a_crowned_plate, a_crowned_ring, a_dimpled_dome, a_dome, a_hollowed_plate,
    a_hollowed_ring, a_ring_of_one_circle,
};
use large_rounds::{RADII, WITHIN};

const PART_TURNS: [f64; 4] = [FRAC_PI_2, 2.2, PI, 4.0];

/// About the radius of the ring's middle, 12.5: a ring torus, a horn, and two
/// spindles.
const ABOUT_ITS_CIRCLE: [f64; 4] = [12.0, 12.5, 12.6, 13.0];

/// Wider than the ring's own circle, and no larger than a part anybody draws.
const ORDINARY: [f64; 5] = [12.6, 13.0, 20.0, 50.0, 200.0];
const PAST_ORDINARY: [f64; 2] = [2000.0, 20_000.0];

/// The sides of a ring of one circle and the radius of the circle, the first in
/// whole numbers all through: its corners stand 4 over and under the centre.
const DRAWN: [([f64; 2], f64); 3] = [
    ([1.0, 7.0], 5.0),
    ([10.0, 15.0], 13.0),
    ([10.0, 15.0], 50.0),
];

/// What the triangles of an arc drawn in chords may leave out of the volume.
const DRAWN_WITHIN: f64 = 1e-3;

const AT_REST: DVec3 = DVec3::ZERO;
const FAR: DVec3 = DVec3::new(600.0, 640.0, 480.0);
const NEAR: DVec3 = DVec3::new(3.0, 2.0, 1.0);

fn upright_places() -> [(&'static str, Frame); 3] {
    [
        ("resting on the origin", upright(AT_REST)),
        ("carried 1000 away", upright(FAR)),
        ("carried by (3, 2, 1)", upright(NEAR)),
    ]
}

fn upside_down_places() -> [(&'static str, Frame); 3] {
    [
        ("upside down on the origin", upside_down(AT_REST)),
        ("upside down 1000 away", upside_down(FAR)),
        ("upside down by (3, 2, 1)", upside_down(NEAR)),
    ]
}

fn every_place() -> Vec<(&'static str, Frame)> {
    [upright_places(), upside_down_places()].concat()
}

#[track_caller]
fn held(rounds: &[Round], tubes: &[f64], turns: &[f64], places: &[(&str, Frame)]) {
    let wrong: Vec<String> = rounds
        .iter()
        .flat_map(|round| round.off(tubes, turns, places))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of the volumes and the areas are not their arithmetic's to {WITHIN:e}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[track_caller]
fn halved(rounds: &[Round], places: &[(&str, Frame)], half: fn(&Body, Frame, f64) -> Body) {
    let mut wrong = Vec::new();
    for round in rounds {
        for (place, frame) in places {
            for tube in ORDINARY {
                for turn in PART_TURNS {
                    let read = half(&(round.body)(tube, *frame, turn), *frame, turn).volume();
                    let expected = (round.volume)(tube) * turn / TAU / 2.0;
                    let off = (read - expected) / expected;
                    if off.is_nan() || off.abs() > WITHIN {
                        wrong.push(format!(
                            "half of {} of radius {tube}, turned by {turn:.4}, {place}: \
                             {read} for {expected}, {off:+.3e} off",
                            round.what
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of the halves do not hold half the volume to {WITHIN:e}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_dome_of_a_very_large_sphere_turned_part_way_holds_its_volume_and_its_cap() {
    held(&[a_dome()], &RADII, &PART_TURNS, &every_place());
}

#[test]
fn a_ring_crowned_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top() {
    held(&[a_crowned_ring()], &RADII, &PART_TURNS, &upright_places());
}

#[test]
fn a_ring_hollowed_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top() {
    held(&[a_hollowed_ring()], &RADII, &PART_TURNS, &upright_places());
}

#[test]
fn a_ring_standing_on_its_arc_turned_part_way_holds_its_volume_and_its_foot() {
    held(
        &[a_crowned_ring(), a_hollowed_ring()],
        &RADII,
        &PART_TURNS,
        &upside_down_places(),
    );
}

#[test]
fn a_dome_highest_away_from_its_axis_turned_part_way_holds_its_volume_and_its_top() {
    held(&[a_dimpled_dome()], &RADII, &PART_TURNS, &every_place());
}

#[test]
fn a_plate_whose_edge_is_an_arc_turned_part_way_holds_its_volume_and_its_edge() {
    held(
        &[a_crowned_plate(), a_hollowed_plate()],
        &RADII,
        &PART_TURNS,
        &upright_places(),
    );
}

#[test]
fn each_slice_hollowed_or_standing_on_its_arc_holds_its_volume_and_its_area_turned_whole() {
    held(
        &[a_hollowed_ring(), a_hollowed_plate(), a_dimpled_dome()],
        &RADII,
        &[TAU],
        &upright_places(),
    );
    held(
        &[a_crowned_ring(), a_hollowed_ring(), a_dimpled_dome()],
        &RADII,
        &[TAU],
        &upside_down_places(),
    );
}

#[test]
fn a_ring_of_a_tube_as_wide_as_its_circle_holds_its_volume_and_its_area_turned_whole() {
    held(
        &[a_crowned_ring(), a_hollowed_ring()],
        &ABOUT_ITS_CIRCLE,
        &[TAU],
        &every_place(),
    );
}

#[test]
fn a_ring_of_a_tube_as_wide_as_its_circle_holds_its_volume_and_its_area_turned_part_way() {
    held(
        &[a_crowned_ring(), a_hollowed_ring()],
        &ABOUT_ITS_CIRCLE,
        &PART_TURNS,
        &every_place(),
    );
}

#[test]
fn a_ring_of_one_circle_holds_its_volume_and_its_top_turned_whole_and_part_way() {
    let turns = [&PART_TURNS[..], &[TAU]].concat();
    let tubes = [&ORDINARY[..], &PAST_ORDINARY].concat();
    held(&[a_ring_of_one_circle()], &tubes, &turns, &every_place());
}

#[test]
fn a_ring_of_one_circle_is_drawn_whole_turned_whole_and_part_way() {
    let mut wrong = Vec::new();
    for (sides, tube) in DRAWN {
        for turn in [&PART_TURNS[..], &[TAU]].concat() {
            let read = drawn_volume(&ring_of_one_circle(sides, tube, upright(AT_REST), turn));
            let expected = ring_of_one_circle_volume(sides, tube) * turn / TAU;
            let off = (read - expected) / expected;
            if off.is_nan() || off.abs() > DRAWN_WITHIN {
                wrong.push(format!(
                    "from {} to {} out, its circle of {tube}, turned by {turn:.4}: \
                     {read} for {expected}, {off:+.3e} off",
                    sides[0], sides[1]
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the triangles of a ring of one circle do not hold its volume to {DRAWN_WITHIN:e}:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn half_a_ring_of_one_circle_cut_level_through_its_middle_holds_half_its_volume() {
    halved(
        &[a_ring_of_one_circle()],
        &every_place(),
        |body, frame, _| lower_half(body, frame),
    );
}

#[test]
fn half_a_ring_cut_by_a_plane_through_its_axis_holds_half_its_volume() {
    halved(&[a_ring_of_one_circle()], &upright_places(), later_half);
    halved(
        &[a_crowned_ring(), a_hollowed_ring()],
        &upside_down_places(),
        later_half,
    );
}
