//! A pointed cone 8 high less a cylinder or a cone that touches its flank from
//! inside at one place, near the origin and metres from it.
//!
//! Found by the review of #1419, whose transcription is in
//! `the_volume_of_a_bored_cone_is_right_wherever_it_stands.rs`. The curve the two
//! walls meet along comes to a corner where they touch, and an edge starts there:
//! its speed was read off places on both sides of the corner, and the volume was
//! off by a hundred times what the tolerance lets, silently.
//!
//! - the volume and the area of such bodies, drawn with a fixed seed, are the
//!   arithmetic's at the origin, at 300 mm and at 3 m —
//!   `a_cone_a_wall_touches_from_inside_holds_what_is_left_of_it`
//! - written to STEP and read back, such a body holds what was written, or is
//!   refused; and never refused where the kernel read it right before #1419 —
//!   `a_cone_a_wall_touches_from_inside_is_read_back_from_step_as_it_was_written`
//!
//! The speed itself is held in `brep/meet/tests/speeds.rs`.

mod touching_cones;

use glam::{DQuat, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::Frame;
use larissa_solid::soundness::Random;
use larissa_solid::{Body, step};

use touching_cones::{Inner, Left, Touched};

const BODIES: usize = 24;
const FAR: [f64; 3] = [0.0, 300.0, 3000.0];
const WAYS: [&str; 2] = ["flat", "tilted"];

/// Of the bodies drawn, those whose file was refused before #1419 at the origin;
/// the others were all read right there.
const UNREAD_BEFORE: [usize; 3] = [3, 11, 13];

/// Those read right before #1419 away from the origin too, among the ones a
/// refusal has been seen for since.
const READ_BEFORE: [(usize, f64, &str); 2] = [(13, 300.0, "tilted"), (21, 300.0, "tilted")];

/// Those the cut itself declined, before #1419 as since.
const UNCUT_BEFORE: [(usize, f64, &str); 2] = [(3, 3000.0, "tilted"), (22, 3000.0, "flat")];

struct Drawn {
    rank: usize,
    left: Left,
    touched: Touched,
}

/// One in eight pairs has the cone within the wall, the others the wall within
/// the cone; one body in two is cut by a cone.
fn drawn() -> Vec<Drawn> {
    let mut random = Random::seeded(1419);
    (0..BODIES)
        .map(|rank| {
            let inner = match rank % 8 {
                0 | 1 => Inner::Cone,
                _ => Inner::Wall,
            };
            let touched = Touched::drawn(&mut random, rank % 2 == 1, inner);
            Drawn {
                rank,
                left: touched.left(),
                touched,
            }
        })
        .collect()
}

fn standing(far: f64, way: &str) -> Frame {
    let turn = match way {
        "flat" => DQuat::IDENTITY,
        _ => DQuat::from_axis_angle(DVec3::new(1.0, -2.0, 0.5).normalize(), 0.66),
    };
    Frame {
        origin: DVec3::new(0.62, -0.55, 0.56) * far,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    }
}

/// The body cut, and what its volume may be off by: two walls touch to the
/// kernel's tolerance, which counts over all the area they bound.
fn cut(drawn: &Drawn, frame: Frame) -> Result<(Body, f64), String> {
    let [cone, wall] = drawn.touched.bodies(frame);
    let body = (cone.difference(&wall)).map_err(|declined| format!("declined, {declined:?}"))?;
    let (low, high) = body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    Ok((body, Scale::of(reach).eps() * drawn.left.area))
}

/// What is wrong of each body, at every distance and either way, as `look` says.
fn wrong_of(look: impl Fn(&Drawn, &str, f64, &Body, f64) -> Option<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    for drawn in drawn() {
        for far in FAR {
            for way in WAYS {
                let found = match cut(&drawn, standing(far, way)) {
                    Ok((body, slack)) => look(&drawn, way, far, &body, slack),
                    Err(_) if UNCUT_BEFORE.contains(&(drawn.rank, far, way)) => None,
                    Err(declined) => Some(declined),
                };
                let rank = drawn.rank;
                wrong.extend(
                    found.map(|found| format!("body {rank}, {far} mm off, {way}: {found}")),
                );
            }
        }
    }
    wrong
}

fn assert_none(wrong: &[String]) {
    assert!(
        wrong.is_empty(),
        "{} wrong of {}:\n{}",
        wrong.len(),
        BODIES * FAR.len() * WAYS.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_cone_a_wall_touches_from_inside_holds_what_is_left_of_it() {
    let wrong = wrong_of(|drawn, _, _, body, slack| {
        let area: f64 = (0..body.faces_end())
            .chain(body.pieces())
            .filter_map(|face| body.area_of(face))
            .sum();
        let read = [body.volume(), area];
        let left = [drawn.left.volume, drawn.left.area];
        let right = (read.iter().zip(left)).all(|(read, left)| (read - left).abs() <= slack);
        (!right).then(|| format!("{read:?} for {left:?}, where {slack:.1e} is let"))
    });

    assert_none(&wrong);
}

#[test]
fn a_cone_a_wall_touches_from_inside_is_read_back_from_step_as_it_was_written() {
    let wrong = wrong_of(|drawn, way, far, body, slack| {
        let text = match step::of(body, 1.0) {
            Ok(text) => text,
            Err(unwritten) => return Some(format!("not written, {unwritten:?}")),
        };
        match step::read(&text, 1.0) {
            Ok(read) => {
                let held: f64 = read.iter().map(Body::volume).sum();
                let wrote = drawn.left.volume;
                ((held - wrote).abs() > slack || held.is_nan())
                    .then(|| format!("read back at {held} for {wrote}, where {slack:.1e} is let"))
            }
            Err(unread) => {
                let was_read = (far == 0.0 && !UNREAD_BEFORE.contains(&drawn.rank))
                    || READ_BEFORE.contains(&(drawn.rank, far, way));
                was_read.then(|| format!("refused, {unread:?}, and was read before #1419"))
            }
        }
    });

    assert_none(&wrong);
}
