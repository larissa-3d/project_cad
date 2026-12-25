//! A body of planes alone holds its volume far from the origin, square to the
//! axes and leaning: a box of one a thousand away, the same box cut at a slant,
//! and a box of a hundredth 230 away and again 3.9 away.
//!
//! The volume is a flux through the faces, each counted with its distance from
//! the origin. A double between 512 and 1 024 is a multiple of 1.1e-13, so out
//! there the edges of a face of area one say its area no better than that, and
//! the volume takes it a thousand times over: 1.1e-10 for a face, and twice as
//! much for two faces that stand against each other. That is the bound, and not
//! the 1e-12 the issue asks of a body near the origin. Over four hundred places
//! and leanings drawn at random the day this was written, half read within
//! 2e-11 and the worst 1.2e-10 off.
//!
//! What is held is that a plane's face is read from the face itself. A plane
//! says its places from the point of it nearest to the origin, which out here
//! may be hundreds of times the size of the face away: read from there, both
//! boxes of one come out up to 3e-8 off, a hundred times the bound.
//!
//! Where a face is read from turns on its size against its distance from that
//! point, and not on the distance alone, so a face a hundredth across is tried
//! at a distance of a few hundred, and again at one of about four. A double
//! between 128 and 256 is a multiple of 2.8e-14, so out there the edges of a
//! face of side 0.01 say its area to 2.8e-16, and the volume takes it 230 times
//! over: 6.5e-14 for a face, and 1.3e-13 for two faces that stand against each
//! other, which is 1.3e-7 of the millionth the box holds. That is the bound.
//! Over five hundred places and leanings drawn at random the day this was
//! written, half read within a thirtieth of it and the worst a little over a
//! third; the twelve held here read within a seventh.
//!
//! Some faces of that box stand sixteen thousand times their size from their
//! plane's foot. A face is read from the foot only when it stands within a few
//! times its own size of it, and a rule that took four over its size for that
//! distance, rather than four times it, would call 283 near for a face of this
//! box and read it from the foot: the box comes out two thousand times the
//! bound off.
//!
//! Near the origin a face is read from itself all the same as soon as it stands
//! more than a few of its own sizes from its plane's foot, which for a face of
//! this box is a few hundredths. A double between 2 and 4 is a multiple of
//! 4.4e-16, so at 3.9 the bound is 3.5e-17, which is 3.5e-11 of the millionth
//! the box holds. A rule that took four more than its size for that distance,
//! rather than four times it, would read from the foot every face of the box,
//! out to 4.01 away: the box comes out ninety times the bound off. Over five
//! hundred places and leanings drawn at random the day this was written, half
//! read within a twenty-fifth of the bound and the worst a little under four
//! tenths; the twelve held here read within a fifth.
//!
//! Closes #1316 — the whole transcription is in
//! `crates/solid/tests/a_shallow_cap_of_a_very_large_sphere_holds_its_exact_volume.rs`;
//! this is the part of "What must not break" that planes alone answer for.
//! - from the issue's "What must not break", the volume of a body that holds no
//!   round face at all, carried 1 000 away —
//!   `a_box_carried_a_thousand_away_holds_its_volume_square_and_leaning`,
//!   `a_box_cut_at_a_slant_a_thousand_away_holds_its_volume_square_and_leaning`
//! - from the same criterion, a body of planes alone a hundredth across,
//!   carried 230 away, where some faces stand thousands of times their size from
//!   their plane's foot, and carried 3.9 away, where a face is read from itself
//!   all the same as soon as it stands more than a few of its own sizes from
//!   its plane's foot —
//!   `a_box_of_a_hundredth_carried_a_few_hundred_away_holds_its_volume_square_and_leaning`,
//!   `a_box_of_a_hundredth_carried_about_four_away_holds_its_volume_square_and_leaning`

mod large_rounds;

use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Frame};

use large_rounds::kernel::{cut, raised};

const AWAY: f64 = 1000.0;
const SMALL_AWAY: f64 = 230.0;
const SMALL_NEAR_AWAY: f64 = 3.9;
const SMALL_SIDE: f64 = 0.01;

/// Two faces of area one, each a rounding of a coordinate out there off, as far
/// from the origin as the body is carried.
const WITHIN: f64 = 2.0 * AWAY * (512.0 * f64::EPSILON);

/// Two faces of side a hundredth, each a rounding of a coordinate out there off
/// along one of its edges, as far from the origin as the box is carried.
const SMALL_WITHIN: f64 = 2.0 * SMALL_AWAY * (128.0 * f64::EPSILON) * SMALL_SIDE;

/// The same, between 2 and 4, where a double is a multiple of 4.4e-16.
const SMALL_NEAR_WITHIN: f64 = 2.0 * SMALL_NEAR_AWAY * (2.0 * f64::EPSILON) * SMALL_SIDE;

const SMALL_VOLUME: f64 = SMALL_SIDE * SMALL_SIDE * SMALL_SIDE;

/// The slant the box is cut at: it leaves the box under `LOW` and a slope of
/// `RISE` along the first of its sides, half of the box.
const LOW: f64 = 0.3;
const RISE: f64 = 0.4;

fn far_frames(away: f64) -> Vec<Frame> {
    let ways = [
        DVec3::X,
        DVec3::Y,
        DVec3::Z,
        DVec3::new(0.6, 0.64, 0.48),
        DVec3::new(-0.48, 0.6, -0.64),
        DVec3::new(0.64, -0.48, 0.6),
    ];
    let sides = [
        (DVec3::X, DVec3::Y),
        (
            DVec3::new(2.0, 1.0, -2.0) / 3.0,
            DVec3::new(1.0, 2.0, 2.0) / 3.0,
        ),
    ];
    ways.into_iter()
        .flat_map(|way| {
            sides.map(|(u, v)| Frame {
                origin: way * away,
                u,
                v,
            })
        })
        .collect()
}

fn block(frame: Frame, side: f64) -> Body {
    raised(
        Contour::rectangle(DVec2::ZERO, DVec2::splat(side)),
        frame,
        side,
    )
}

fn slanted(frame: Frame) -> Body {
    let up = frame.u.cross(frame.v);
    let slant = Frame {
        origin: frame.origin + up * LOW,
        u: (frame.u + up * RISE).normalize(),
        v: frame.v,
    };
    let over = Contour::rectangle(DVec2::NEG_ONE, DVec2::new(3.0, 2.0));
    cut(&block(frame, 1.0), &raised(over, slant, 2.0))
}

fn volumes_off(body: impl Fn(Frame) -> Body, expected: f64, away: f64, within: f64) -> String {
    let wrong: Vec<String> = far_frames(away)
        .into_iter()
        .filter_map(|frame| {
            let read = body(frame).volume();
            let off = read - expected;
            (off.abs() > within).then(|| {
                format!(
                    "carried to {}, its first side along {}: {read} for {expected}, {off:+.3e} off",
                    frame.origin, frame.u
                )
            })
        })
        .collect();
    wrong.join("\n")
}

#[test]
fn a_box_carried_a_thousand_away_holds_its_volume_square_and_leaning() {
    let wrong = volumes_off(|frame| block(frame, 1.0), 1.0, AWAY, WITHIN);
    assert!(
        wrong.is_empty(),
        "the volume of a box is not one to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_box_cut_at_a_slant_a_thousand_away_holds_its_volume_square_and_leaning() {
    let wrong = volumes_off(slanted, LOW + RISE / 2.0, AWAY, WITHIN);
    assert!(
        wrong.is_empty(),
        "the volume of a box cut at a slant is not a half to {WITHIN:e}:\n{wrong}"
    );
}

fn small_box_off(away: f64, within: f64) -> String {
    volumes_off(|frame| block(frame, SMALL_SIDE), SMALL_VOLUME, away, within)
}

#[test]
fn a_box_of_a_hundredth_carried_a_few_hundred_away_holds_its_volume_square_and_leaning() {
    let wrong = small_box_off(SMALL_AWAY, SMALL_WITHIN);
    assert!(
        wrong.is_empty(),
        "the volume of a box of a hundredth is not {SMALL_VOLUME:e} to {SMALL_WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_box_of_a_hundredth_carried_about_four_away_holds_its_volume_square_and_leaning() {
    let wrong = small_box_off(SMALL_NEAR_AWAY, SMALL_NEAR_WITHIN);
    assert!(
        wrong.is_empty(),
        "the volume of a box of a hundredth is not {SMALL_VOLUME:e} to {SMALL_NEAR_WITHIN:e}:\n{wrong}"
    );
}
