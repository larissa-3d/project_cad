//! Closes #1328.
//! - FTC-08 AP242 opens exact at the five moves above, with 247 faces and the
//!   volume it has where NIST wrote it — the file is not kept here, and
//!   `the_part_nist_published_as_ftc_08_opens_exact_wherever_it_is_placed`, in
//!   `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`,
//!   reads it from NIST's own; the parts with a torus that are kept here are
//!   held to the same, turned and carried where the kernel refused each —
//!   `a_shaft_whose_rim_is_rounded_opens_exact_wherever_it_stands`,
//!   `a_quarter_of_a_bore_whose_rim_is_rounded_opens_exact_wherever_it_stands`,
//!   `the_ring_freecad_exported_opens_exact_wherever_it_stands`,
//!   `the_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact_wherever_it_stands`,
//!   `the_washer_nist_published_as_ftc_11_opens_exact_wherever_it_stands`,
//!   `the_bracket_nist_published_as_ftc_06_opens_exact_wherever_it_stands`
//! - The line above meets its torus at both roots —
//!   `a_line_far_from_the_origin_meets_its_torus_at_both_roots`
//! - The same is asked of a cylinder, a cone and a ball as far out: each either
//!   finds its roots or gets its own line here — the ball, whose line touching
//!   it is the one a rounding of the place used to lose, is asked by
//!   `a_line_touching_a_ball_is_met_at_its_touch_however_far_both_are_carried`;
//!   the cone and the cylinder are asked by the tests whose names end in
//!   `however_far_both_are_carried`, beside the torus's, the cone's in
//!   `brep/surface/tests.rs` and the cylinder's in `brep/ray/tests/far.rs`,
//!   where its transcription is: a cylinder's roots are read through a module
//!   the crate keeps to itself
//!
//! What the kernel refused hung on a rounding, and so on the place: a part was
//! refused where its torus's axis passes by the origin about as near as the
//! part itself does, which is why every place here is square to that axis. The
//! places were drawn at random by the thousand, those kept are some the kernel
//! refused each part at, and each turn is asked at every distance here, those
//! the kernel read it at too.
//!
//! A body that far away does not hold its volume to the last digits, and is
//! held to `moved_by_its_place`, which says why.

use std::f64::consts::{PI, TAU};

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::brep::{Sphere, Torus};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::{Body, step};
use step_reader::hand_written::{Head, a_quarter_of_a_rounded_bore, a_shaft_in_parts};
use step_reader::held::{alone, faces, is_sound, moved_by_its_place, told};
use step_reader::{carried, fixtures, turned};

mod step_reader;

/// How far from the origin each part is carried, in its file's own unit.
const AWAY: [f64; 3] = [300.0, 1000.0, 3000.0];

/// A part whose every torus is turned about Z.
struct Part<'a> {
    what: &'a str,
    text: &'a str,
    faces: usize,
    volume: f64,
}

fn way(random: &mut Random) -> DVec3 {
    let z: f64 = random.between(-1.0, 1.0);
    let around = random.between(0.0, TAU);
    let across = (1.0 - z * z).sqrt();
    DVec3::new(across * around.cos(), across * around.sin(), z)
}

/// A turn, and the way a part so turned is carried, square to where its Z
/// then points.
fn place(seed: u64) -> (DQuat, DVec3) {
    let mut random = Random::seeded(seed);
    let turn = DQuat::from_axis_angle(way(&mut random), random.between(0.0, TAU));
    let aside = way(&mut random).cross(turn * DVec3::Z);
    (turn, aside.normalize())
}

impl Part<'_> {
    /// What is wrong of the body read of the part at a place, if anything.
    fn wrong_of(&self, body: &Body) -> Option<String> {
        let faces = faces(self.what, body);
        let (off, within) = (
            (body.volume() - self.volume).abs(),
            moved_by_its_place(body, self.faces),
        );
        let triangles = body.triangles();
        if !body.is_exact() {
            Some("not exact".to_owned())
        } else if faces != self.faces {
            Some(format!("{faces} faces, not {}", self.faces))
        } else if off > within {
            Some(format!("{off:e} mm³ off, not {within:e}"))
        } else if let Err(open) = closed(&triangles) {
            Some(format!("drawn open, {open:?}"))
        } else {
            uncrossed(&triangles)
                .err()
                .map(|crossed| format!("drawn crossed, {crossed:?}"))
        }
    }

    fn opens_wherever_it_stands(&self, seeds: &[u64]) {
        let drawn = alone(self.what, self.text);
        is_sound(self.what, &drawn, self.faces, self.volume);
        let mut wrong = Vec::new();
        for seed in seeds {
            let (turn, aside) = place(*seed);
            let turned = turned(self.text, turn);
            for away in AWAY {
                let by = aside * away;
                let read = step::read(&carried(&turned, by), 1.0);
                let said = match read.as_deref() {
                    Ok([body]) => self.wrong_of(body),
                    _ => Some(told(&read)),
                };
                wrong.extend(
                    said.map(|said| format!("turned by {turn:?}, moved by {by:?}: {said}")),
                );
            }
        }
        assert!(
            wrong.is_empty(),
            "{}, at {} of its {} places:\n{}",
            self.what,
            wrong.len(),
            seeds.len() * AWAY.len(),
            wrong.join("\n")
        );
    }
}

/// The part `tests/fixtures/` keeps under `name`.
fn kept(name: &'static str) -> Part<'static> {
    let fixture = (fixtures::OPEN.iter())
        .find(|fixture| fixture.name == name)
        .unwrap_or_else(|| panic!("no fixture is named {name}"));
    Part {
        what: name,
        text: fixture.text,
        faces: fixture.counts[0],
        volume: fixture.volume,
    }
}

/// What rounding an edge round a disc of `radius`, up to it or in from it,
/// takes off at 0.8: a square less its quarter disc, whose centre is that far
/// in, carried round the axis. `inwards` tells on which side of the edge the
/// matter is.
fn rounded_off(centre: f64, inwards: f64) -> f64 {
    const ROUND: f64 = 0.8;
    let square = ROUND * ROUND * TAU * (centre + inwards * ROUND / 2.0);
    let quarter = PI * ROUND * ROUND / 4.0 * TAU * (centre + inwards * 4.0 * ROUND / (3.0 * PI));
    square - quarter
}

#[test]
fn a_shaft_whose_rim_is_rounded_opens_exact_wherever_it_stands() {
    let part = Part {
        what: "a shaft of radius 3 up to 10, its rim rounded at 0.8",
        text: &a_shaft_in_parts(Head::Rounded, &[0.0]),
        faces: 4,
        volume: 90.0 * PI - rounded_off(2.2, 1.0),
    };
    part.opens_wherever_it_stands(&[0, 3, 7, 9, 67, 73]);
}

#[test]
fn a_quarter_of_a_bore_whose_rim_is_rounded_opens_exact_wherever_it_stands() {
    let part = Part {
        what: "a quarter of a disc of radius 8 up to 10, bored at 3, the bore's rim rounded at 0.8",
        text: &a_quarter_of_a_rounded_bore(0.0),
        faces: 7,
        volume: (550.0 * PI - rounded_off(3.8, -1.0)) / 4.0,
    };
    part.opens_wherever_it_stands(&[3, 4, 16, 21, 330, 1259]);
}

#[test]
fn the_ring_freecad_exported_opens_exact_wherever_it_stands() {
    kept("a_ring_exported_by_freecad.step").opens_wherever_it_stands(&[86, 128, 185, 279]);
}

#[test]
fn the_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact_wherever_it_stands() {
    kept("a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step")
        .opens_wherever_it_stands(&[6, 17, 21, 41, 42]);
}

#[test]
fn the_washer_nist_published_as_ftc_11_opens_exact_wherever_it_stands() {
    kept("nist_ftc_11_asme1_rb.stp").opens_wherever_it_stands(&[7, 29, 32, 67, 76]);
}

#[test]
fn the_bracket_nist_published_as_ftc_06_opens_exact_wherever_it_stands() {
    kept("nist_ftc_06_asme1_rd.stp").opens_wherever_it_stands(&[733, 838, 1049, 1250, 1600]);
}

#[test]
fn a_line_far_from_the_origin_meets_its_torus_at_both_roots() {
    let axis = DVec3::new(
        0.020778023394115528,
        -0.1776813431261679,
        0.9838686975652364,
    );
    let laid = Torus::through(
        DVec3::ZERO,
        axis,
        DVec2::new(-13.096017072018412, 2.413),
        0.762,
        DVec2::new(-13.096017072018412, 3.175),
    );
    let torus = Torus {
        origin: DVec3::new(2332.6004046198736, 1092.7453253745146, 148.08239320105992),
        ..laid
    };
    let start = DVec3::new(2332.704945821568, 1092.075656557322, 135.21327240670874);
    let along = DVec3::new(0.47413860622331744, 0.8379579548287444, 0.27022036937995264);
    let found: Vec<f64> = torus.roots(start, along).into_iter().flatten().collect();
    let expected = [0.05120257453136633, 1.18216877141894];
    let met = found.len() == expected.len()
        && (found.iter().zip(expected)).all(|(root, at)| (root - at).abs() <= 1e-11);
    assert!(
        met,
        "the line meets the torus at {found:?}, not {expected:?}"
    );
}

/// How many roundings of where it stands a point may be off a surface and still
/// be read as on it.
const ROUNDINGS: f64 = 16.0;

/// How far from the origin the balls are carried.
const BALLS_AWAY: [f64; 4] = [0.0, 300.0, 1000.0, 3000.0];

/// How many steps of 2^-41, the lattice every coordinate under 4096 holds to
/// the last bit, make one.
const FINE: f64 = (1u64 << 41) as f64;

/// A ball and a line a hair inside it, so near its touch that no kernel reading
/// the line in floating point can tell it from one touching, and certainly
/// inside, so that the kernel owes a root.
struct Touching {
    ball: Sphere,
    start: DVec3,
    along: DVec3,
    touch: f64,
}

fn whole(random: &mut Random, within: usize) -> f64 {
    random.below(2 * within + 1) as f64 - within as f64
}

impl Touching {
    /// The ball and its line, drawn from `seed` near the origin and carried
    /// `away` from it, square to the ball's axis, which keeps the point of that
    /// axis nearest the origin as far from the origin as the ball is, or along
    /// it, which keeps that point near the origin and the line far from it.
    ///
    /// The ball's centre stands on a lattice of 1/256, the line's start on one
    /// of 2^-41, its direction is a vector of whole numbers: each is held by a
    /// float to the last bit wherever it is carried under 4096. So the square
    /// of the line's distance from the centre, times 2^82 and the square of the
    /// direction, is a whole number, worked out in integers. The radius is the
    /// distance taken from it by three roundings, each under a part in 10^15 of
    /// it, and a part in 10^15 more: the line runs inside the ball by more
    /// than the error of that distance, and by far less than the rounding the
    /// kernel may read a line touching a ball with.
    fn drawn(seed: u64, away: f64, square: bool) -> Self {
        let mut random = Random::seeded(seed);
        let [x, y, z] = [(); 3].map(|()| whole(&mut random, 8));
        let along = if x == 0.0 && y == 0.0 && z == 0.0 {
            DVec3::X
        } else {
            DVec3::new(x, y, z)
        };
        let ahead = along.normalize();
        let turn = DQuat::from_axis_angle(ahead, random.between(0.0, TAU));
        let across = turn * ahead.any_orthonormal_vector();
        let near = DVec3::from_array([(); 3].map(|()| random.on_lattice(-15.0, 15.0, 1.0 / 256.0)));
        let aimed = near + across * random.between(1.0, 3.0) - ahead * random.between(6.0, 10.0);
        let started = aimed.to_array().map(|at| (at * FINE).round() / FINE);
        let start = DVec3::from_array(started);

        let axis = DVec3::AXES[random.below(3)];
        let aside = (away / 2.0_f64.sqrt()).round();
        let by = match square {
            true => DVec3::from_array([0, 1, 2].map(|at| match axis[at] {
                0.0 if random.chance(0.5) => aside,
                0.0 => -aside,
                _ => 0.0,
            })),
            false => axis * away,
        };
        let (middle, carried) = (near + by, start + by);
        assert_eq!(carried - by, start, "the place rounds nothing");

        let from = (carried - middle) * FINE;
        assert_eq!(from, from.round(), "the line starts on its lattice");
        let [f0, f1, f2] = from.to_array().map(|at| at as i128);
        let [d0, d1, d2] = along.to_array().map(|at| at as i128);
        let (ff, dd, fd) = (
            f0 * f0 + f1 * f1 + f2 * f2,
            d0 * d0 + d1 * d1 + d2 * d2,
            f0 * d0 + f1 * d1 + f2 * d2,
        );
        let distance = ((ff * dd - fd * fd) as f64 / dd as f64).sqrt() / FINE;
        let ball = Sphere::through(middle, axis, 0.0, distance * (1.0 + 1e-15));
        assert_eq!(ball.middle(), middle, "the ball is where it was drawn");
        Self {
            ball,
            start: carried,
            along,
            touch: -(fd as f64) / dd as f64 / FINE,
        }
    }

    /// What is wrong of the roots the kernel gives, if anything: none, or one
    /// further along the line from the touch than a point `ρ` off the ball
    /// stands from it, `sqrt(2 R ρ)` across a ball of radius `R`, where `ρ` is
    /// the rounding of the place.
    fn wrong_of(&self, roots: [Option<f64>; 2]) -> Option<String> {
        let found: Vec<f64> = roots.into_iter().flatten().collect();
        let place = self.ball.middle().length() + self.start.length() + self.ball.radius;
        let rounding = ROUNDINGS * f64::EPSILON * place;
        let reach = (2.0 * self.ball.radius * rounding).sqrt();
        let stray = |root: &f64| (root - self.touch).abs() * self.along.length();
        let held = !found.is_empty() && found.iter().all(|root| stray(root) <= reach);
        (!held).then(|| {
            format!(
                "the ball of radius {} about {:?} meets the line from {:?} along {:?} at \
                 {found:?}, not at its touch, {}",
                self.ball.radius,
                self.ball.middle(),
                self.start,
                self.along,
                self.touch
            )
        })
    }
}

#[test]
fn a_line_touching_a_ball_is_met_at_its_touch_however_far_both_are_carried() {
    let mut wrong = Vec::new();
    let mut asked = 0;
    for seed in 0..2000 {
        for away in BALLS_AWAY {
            for square in [true, false] {
                let line = Touching::drawn(seed, away, square);
                let roots = line.ball.roots(line.start, line.along);
                asked += 1;
                wrong.extend((line.wrong_of(roots)).map(|said| {
                    let how = if square { "square to" } else { "along" };
                    format!("{away} away, {how} the axis, seed {seed}: {said}")
                }));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {asked} lines touching a ball are not met at their touch, the first of them:\n{}",
        wrong.len(),
        wrong.iter().take(3).cloned().collect::<Vec<_>>().join("\n")
    );
}
