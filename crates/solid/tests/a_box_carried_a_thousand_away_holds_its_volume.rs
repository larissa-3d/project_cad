//! A body of planes alone holds its volume a thousand times its own size away
//! from the origin, square to the axes and leaning: a box of one, and the same
//! box cut at a slant.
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
//! boxes come out up to 3e-8 off, a hundred times the bound.
//!
//! Closes #1316 — the whole transcription is in
//! `crates/solid/tests/a_shallow_cap_of_a_very_large_sphere_holds_its_exact_volume.rs`;
//! this is the part of "What must not break" that planes alone answer for.
//! - from the issue's "What must not break", the volume of a body that holds no
//!   round face at all, carried 1 000 away —
//!   `a_box_carried_a_thousand_away_holds_its_volume_square_and_leaning`,
//!   `a_box_cut_at_a_slant_a_thousand_away_holds_its_volume_square_and_leaning`

mod large_rounds;

use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Frame};

use large_rounds::kernel::{cut, raised};

const AWAY: f64 = 1000.0;

/// Two faces of area one, each a rounding of a coordinate out there off, as far
/// from the origin as the body is carried.
const WITHIN: f64 = 2.0 * AWAY * (512.0 * f64::EPSILON);

/// The slant the box is cut at: it leaves the box under `LOW` and a slope of
/// `RISE` along the first of its sides, half of the box.
const LOW: f64 = 0.3;
const RISE: f64 = 0.4;

fn far_frames() -> Vec<Frame> {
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
                origin: way * AWAY,
                u,
                v,
            })
        })
        .collect()
}

fn block(frame: Frame) -> Body {
    raised(Contour::rectangle(DVec2::ZERO, DVec2::ONE), frame, 1.0)
}

fn slanted(frame: Frame) -> Body {
    let up = frame.u.cross(frame.v);
    let slant = Frame {
        origin: frame.origin + up * LOW,
        u: (frame.u + up * RISE).normalize(),
        v: frame.v,
    };
    let over = Contour::rectangle(DVec2::NEG_ONE, DVec2::new(3.0, 2.0));
    cut(&block(frame), &raised(over, slant, 2.0))
}

fn volumes_off(body: fn(Frame) -> Body, expected: f64) -> String {
    let wrong: Vec<String> = far_frames()
        .into_iter()
        .filter_map(|frame| {
            let read = body(frame).volume();
            let off = read - expected;
            (off.abs() > WITHIN).then(|| {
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
    let wrong = volumes_off(block, 1.0);
    assert!(
        wrong.is_empty(),
        "the volume of a box is not one to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_box_cut_at_a_slant_a_thousand_away_holds_its_volume_square_and_leaning() {
    let wrong = volumes_off(slanted, LOW + RISE / 2.0);
    assert!(
        wrong.is_empty(),
        "the volume of a box cut at a slant is not a half to {WITHIN:e}:\n{wrong}"
    );
}
