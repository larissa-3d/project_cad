//! A piece of ball read from STEP is bored through its centre along any of the
//! file's axes, and along any of their diagonals, whatever the radius of the
//! bore.
//!
//! A ball a rim of which runs through a pole of its own axis is read about
//! another axis (`src/brep/listed/charted.rs`), a diagonal of the file's axes
//! where every one of these holds a pole on a rim. A bore along another line
//! through the centre leaves the ball along two circles, and the drawing lays
//! no circle of another axis than the chart's within 2.87° of a pole (#962):
//! wherever the axis is put, some radius runs a rim there. A diagonal stands
//! 54.7° from each of the file's axes, and so, on a ball of radius 5, a bore of
//! 3.94 to 4.21 along any of the three was declined `Unsupported`, where the
//! ball kept about the axis it was turned about takes it.
//!
//! The pieces are a quarter of a ball, and a ball added to the middle of an
//! edge of a block or cut out of it, each turned about Z, made here, written
//! by our own export and read back; level, or tilted and moved. What each bore
//! leaves of the ball is summed over the angle off the bore's axis. What it
//! leaves of the block, which it crosses at a slant once tilted, is not worked
//! out: it is what the same bore leaves of the block alone, planes and one
//! wall, which holds no ball and never went through a file.
//!
//! Closes #1209 — the parts themselves are transcribed in
//! `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`,
//! and what a ring or a ball was declined or read wrong by in
//! `a_step_ring_or_ball_whose_chart_is_cut_along_an_edge_reads_exact.rs`; this
//! is what a ball read about another axis is then cut by.
//! - found by a review: a piece of ball read back is bored through its centre
//!   along each of the file's axes at the radii whose rims run by the pole it
//!   was given, as at every other —
//!   `a_quarter_of_a_ball_read_from_step_is_bored_along_each_axis_whatever_the_radius`,
//!   `a_ball_added_to_the_edge_of_a_block_read_from_step_is_bored_along_each_axis_whatever_the_radius`,
//!   `a_ball_cut_out_of_the_edge_of_a_block_read_from_step_is_bored_along_each_axis_whatever_the_radius`;
//!   and a rod of such a radius is joined to it —
//!   `a_rod_through_the_centre_of_a_quarter_of_a_ball_read_from_step_is_joined_to_it`
//! - found by the same review: along a diagonal of the file's axes, at the
//!   radii whose rims run by the pole the ball was turned about, a piece read
//!   back is bored, and stays so —
//!   `a_piece_of_ball_read_from_step_is_bored_along_a_diagonal_with_its_rims_by_the_pole_it_was_turned_about`
//! - found writing these: along a diagonal too, at the radii whose rims run by
//!   another diagonal, 70.5° from it —
//!   `a_piece_of_ball_read_from_step_is_bored_along_a_diagonal_with_its_rims_by_another`
//! - found beside it, older than #1209: a ball of ours that never went through
//!   a file is bored with its rims by the pole it was turned about —
//!   `a_ball_added_to_or_cut_out_of_the_edge_of_a_block_is_bored_with_its_rims_by_the_pole_it_was_turned_about`
//!
//! Beyond the criteria — a pin: a ball holding the mouths of a hole off its
//! centre, which are no circles, is read about no other axis, and a bore whose
//! rims run by its pole stays declined, though one whose rims stand clear of it
//! is built —
//!   `a_ball_with_a_hole_off_its_centre_is_still_declined_a_bore_with_its_rims_by_its_pole`

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DAffine3, DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step;
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The radius of every ball here.
const BALL: f64 = 5.0;

/// How far a bore runs either side of the ball's centre, past every block.
const REACH: f64 = 40.0;

const AXES: [DVec3; 3] = [DVec3::X, DVec3::Y, DVec3::Z];

/// Radii whose rims stand 30° to 74° off the bore's axis: 4.1 runs by a
/// diagonal of the file's axes, 2.5 and 4.4 by the axis the tilted balls were
/// turned about.
const RADII: [f64; 5] = [2.5, 3.4, 4.1, 4.4, 4.8];

/// The same and those between, their rims some six degrees apart: a ball read
/// about almost any line well clear of the file's axes has its pole by one of
/// these along one of the three.
const CLOSE_RADII: [f64; 8] = [2.5, 3.0, 3.4, 3.75, 4.1, 4.4, 4.6, 4.8];

/// Radii whose rims run by a line 54.7° off the bore's axis, as a diagonal
/// stands off each of three axes.
const BY_A_DIAGONAL: [f64; 2] = [4.0, 4.2];

/// One whose rims run by a line 70.5° off the bore's axis, as a diagonal stands
/// off each of the others.
const BY_ANOTHER_DIAGONAL: f64 = 4.7;

fn diagonals() -> [DVec3; 4] {
    [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
        .map(|[x, y]| DVec3::new(x, y, 1.0).normalize())
}

fn tilted() -> DAffine3 {
    DAffine3::from_rotation_translation(
        DQuat::from_axis_angle(DVec3::new(1.0, 2.0, 3.0).normalize(), 0.9),
        DVec3::new(31.0, -57.0, 83.0),
    )
}

/// How a piece stands in the file.
fn seats() -> [(&'static str, DAffine3); 2] {
    [("level", DAffine3::IDENTITY), ("tilted", tilted())]
}

fn profile(outline: Contour, sampled: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// The box from `low` to `high`, stood by `stand`.
fn cuboid(low: DVec3, high: DVec3, stand: DAffine3) -> Body {
    let frame = Frame {
        origin: stand.transform_point3(DVec3::Z * low.z),
        u: stand.transform_vector3(DVec3::X),
        v: stand.transform_vector3(DVec3::Y),
    };
    let outline = Contour::rectangle(low.truncate(), high.truncate());
    let travel = stand.transform_vector3(DVec3::Z * (high.z - low.z));
    Body::default()
        .tool_raised(&profile(outline, &[]), frame, travel)
        .expect("the box is raised")
}

/// The half disc on the side of x turned by `angle` about Z, stood by `stand`.
fn turned(angle: f64, stand: DAffine3) -> Body {
    let half = Contour {
        corners: vec![DVec2::Y * -BALL, DVec2::Y * BALL],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| DVec2::from_angle(-FRAC_PI_2 + PI * f64::from(step) / 32.0) * BALL)
        .collect();
    let half = profile(half, &sampled);
    let frame = Frame {
        origin: stand.translation,
        u: stand.transform_vector3(DVec3::X),
        v: stand.transform_vector3(DVec3::Z),
    };
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&half, frame, &Turn::of(about, angle, 0.0, &half))
        .expect("the half disc is turned")
}

/// A rod of `radius` along `along`, its middle at `center`.
fn rod(center: DVec3, along: DVec3, radius: f64) -> Body {
    let u = along.any_orthonormal_vector();
    let frame = Frame {
        origin: center - along * REACH,
        u,
        v: along.cross(u),
    };
    let outline = Contour::circle(DVec2::ZERO, radius);
    Body::default()
        .tool_raised(&profile(outline, &[]), frame, along * (2.0 * REACH))
        .expect("the rod is raised")
}

/// The block whose edge along Y, from −10 to 10, has the ball's centre in its
/// middle, the block on the side of −X and −Z of it.
fn block(stand: DAffine3) -> Body {
    cuboid(
        DVec3::new(-20.0, -10.0, -20.0),
        DVec3::new(0.0, 10.0, 0.0),
        stand,
    )
}

#[derive(Clone, Copy, Debug)]
enum Piece {
    /// The quarter of the ball on the side of Y and Z.
    AQuarter,
    /// The ball added to the edge of the block.
    Added,
    /// The ball cut out of the edge of the block.
    CutOut,
}

impl Piece {
    fn made(self, stand: DAffine3) -> Body {
        let far = DVec3::splat(2.0 * BALL);
        match self {
            Piece::AQuarter => turned(PI, stand).difference(&cuboid(-far, far.with_z(0.0), stand)),
            Piece::Added => block(stand).union(&turned(TAU, stand)),
            Piece::CutOut => block(stand).difference(&turned(TAU, stand)),
        }
        .expect("the piece is made")
    }

    /// The piece written by our export, and read back.
    fn read(self, stand: DAffine3) -> Body {
        let text = step::of(&self.made(stand), 1.0).expect("a body of ours is written");
        let mut bodies = step::read(&text, 1.0).expect("the piece is read back");
        assert_eq!(bodies.len(), 1, "{self:?}: one solid read as several");
        bodies.remove(0)
    }

    /// What a bore of `radius` through the ball's centre along `along`, a
    /// direction of the file's, leaves of the piece stood by `stand`.
    fn left(self, stand: DAffine3, along: DVec3, radius: f64) -> f64 {
        let within = stand.inverse().transform_vector3(along);
        let of_the_block = || {
            (block(stand).difference(&rod(stand.translation, along, radius)))
                .expect("the block alone is bored")
                .volume()
        };
        let of_the_ball = 4.0 * PI / 3.0 * (BALL * BALL - radius * radius).powf(1.5);
        let in_the_block = || left_of_a_quarter([-DVec3::X, -DVec3::Z], within, radius);
        match self {
            Piece::AQuarter => left_of_a_quarter([DVec3::Y, DVec3::Z], within, radius),
            Piece::Added => of_the_block() + of_the_ball - in_the_block(),
            Piece::CutOut => of_the_block() - in_the_block(),
        }
    }
}

/// What a bore of `radius` through the ball's centre along `along` leaves of
/// the quarter of the ball on the side of both `sides`, square to each other.
///
/// The quarter is a cone from the centre, and so is what each cone round the
/// bore's axis holds of it: along a line `t` off that axis, what is left runs
/// from r / sin t to the ball. Either side holds of a turn about the axis an
/// arc about where it faces, and the quarter what the two arcs share. Summed
/// by Simpson's rule between the angles at which an arc opens or closes and
/// those at which two ends meet, on the quarter's own edge, each run laid
/// along t = from + (to − from)(1 − cos πu)/2, under which the ends are smooth
/// and weigh nothing.
fn left_of_a_quarter(sides: [DVec3; 2], along: DVec3, radius: f64) -> f64 {
    let [one, other] = sides.map(|side| {
        let facing = side.dot(along);
        (facing, side - along * facing)
    });
    let [towards_one, towards_other] = [one, other].map(|(_, across)| across.normalize_or_zero());
    let apart = towards_one.dot(towards_other).clamp(-1.0, 1.0).acos();
    let turn_within = |t: f64| {
        let [near, far] = [one, other].map(|(facing, across)| {
            let level = facing * t.cos() / (across.length() * t.sin());
            (-level).clamp(-1.0, 1.0).acos()
        });
        let shared = |by: f64| (near.min(by + far) - (-near).max(by - far)).max(0.0);
        shared(apart) + shared(apart - TAU)
    };
    let left =
        |t: f64| (BALL.powi(3) - (radius / t.sin()).powi(3)) / 3.0 * t.sin() * turn_within(t);

    let rim = (radius / BALL).asin();
    let edge = sides[0].cross(sides[1]).dot(along).abs().acos();
    let opens = [one.0, other.0].map(|facing| facing.abs().asin());
    let mut ends: Vec<f64> = [rim, edge, opens[0], opens[1]]
        .into_iter()
        .flat_map(|angle| [angle, PI - angle])
        .filter(|&angle| (rim..=PI - rim).contains(&angle))
        .collect();
    ends.sort_by(f64::total_cmp);
    let steps = 2000;
    ends.windows(2)
        .map(|run| {
            let wide = run[1] - run[0];
            let inner: f64 = (1..steps)
                .map(|step| {
                    let (sin, cos) = (PI * f64::from(step) / f64::from(steps)).sin_cos();
                    let weight = if step % 2 == 0 { 2.0 } else { 4.0 };
                    weight * left(run[0] + wide * (1.0 - cos) / 2.0) * sin
                })
                .sum();
            inner * wide * PI / 2.0 / (3.0 * f64::from(steps))
        })
        .sum()
}

/// What is wrong with `built`, which is to hold `volume`.
fn wrong_with(built: Result<Body, Declined>, volume: f64) -> Option<String> {
    let body = match built {
        Ok(body) => body,
        Err(declined) => return Some(format!("declined, {declined:?}")),
    };
    let held = body.volume();
    if !body.is_exact() {
        return Some("not exact".to_owned());
    }
    if (held - volume).abs() > WITHIN * volume {
        return Some(format!("{held} mm³ instead of {volume}"));
    }
    let triangles = body.triangles();
    let drawn = closed(&triangles).and_then(|()| uncrossed(&triangles));
    drawn.err().map(|flaw| format!("drawn wrong, {flaw:?}"))
}

/// What is wrong with `body`, `piece` stood by `stand`, once bored through the
/// ball's centre along each of `ways` at each of `radii`.
fn bored_wrong(
    (piece, body): (Piece, &Body),
    (stood, stand): (&str, DAffine3),
    ways: &[DVec3],
    radii: &[f64],
) -> Vec<String> {
    let bores = ways
        .iter()
        .flat_map(|&along| radii.iter().map(move |&radius| (along, radius)));
    bores
        .filter_map(|(along, radius)| {
            let bored = body.difference(&rod(stand.translation, along, radius));
            wrong_with(bored, piece.left(stand, along, radius)).map(|wrong| {
                format!("{piece:?}, {stood}, bored at {radius} along {along}: {wrong}")
            })
        })
        .collect()
}

fn none_is(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

fn is_bored_along_each_axis(piece: Piece, radii: &[f64]) {
    let wrong = seats().into_iter().flat_map(|seat| {
        let read = piece.read(seat.1);
        bored_wrong((piece, &read), seat, &AXES, radii)
    });
    none_is(wrong.collect());
}

#[test]
fn a_quarter_of_a_ball_read_from_step_is_bored_along_each_axis_whatever_the_radius() {
    is_bored_along_each_axis(Piece::AQuarter, &RADII);
}

#[test]
fn a_ball_added_to_the_edge_of_a_block_read_from_step_is_bored_along_each_axis_whatever_the_radius()
{
    is_bored_along_each_axis(Piece::Added, &RADII);
}

#[test]
fn a_ball_cut_out_of_the_edge_of_a_block_read_from_step_is_bored_along_each_axis_whatever_the_radius()
 {
    is_bored_along_each_axis(Piece::CutOut, &CLOSE_RADII);
}

#[test]
fn a_rod_through_the_centre_of_a_quarter_of_a_ball_read_from_step_is_joined_to_it() {
    let stand = DAffine3::IDENTITY;
    let read = Piece::AQuarter.read(stand);
    let radius = 4.1;
    let wrong = AXES.into_iter().filter_map(|along| {
        let joined = read.union(&rod(DVec3::ZERO, along, radius));
        let volume =
            Piece::AQuarter.left(stand, along, radius) + PI * radius * radius * 2.0 * REACH;
        wrong_with(joined, volume).map(|wrong| format!("a rod along {along}: {wrong}"))
    });
    none_is(wrong.collect());
}

fn is_bored_along_each_diagonal(radii: &[f64]) {
    let level = ("level", DAffine3::IDENTITY);
    let pieces = [Piece::AQuarter, Piece::Added, Piece::CutOut];
    let wrong = pieces.into_iter().flat_map(|piece| {
        let read = piece.read(level.1);
        bored_wrong((piece, &read), level, &diagonals(), radii)
    });
    none_is(wrong.collect());
}

#[test]
fn a_piece_of_ball_read_from_step_is_bored_along_a_diagonal_with_its_rims_by_the_pole_it_was_turned_about()
 {
    is_bored_along_each_diagonal(&BY_A_DIAGONAL);
}

#[test]
fn a_piece_of_ball_read_from_step_is_bored_along_a_diagonal_with_its_rims_by_another() {
    is_bored_along_each_diagonal(&[BY_ANOTHER_DIAGONAL]);
}

/// Tilted, the axis the ball was turned about stands 30.1° off the file's Z:
/// the rims of a bore of 2.5 along Z run by its pole, those of 2 and of 3 clear
/// of it.
#[test]
fn a_ball_added_to_or_cut_out_of_the_edge_of_a_block_is_bored_with_its_rims_by_the_pole_it_was_turned_about()
 {
    let seat = ("tilted", tilted());
    let wrong = [Piece::Added, Piece::CutOut].into_iter().flat_map(|piece| {
        let made = piece.made(seat.1);
        bored_wrong((piece, &made), seat, &[DVec3::Z], &[2.0, 2.5, 3.0])
    });
    none_is(wrong.collect());
}

#[test]
fn a_ball_with_a_hole_off_its_centre_is_still_declined_a_bore_with_its_rims_by_its_pole() {
    let holed = turned(TAU, DAffine3::IDENTITY)
        .difference(&rod(DVec3::Y * 3.5, DVec3::X, 0.5))
        .expect("the hole off the centre is bored");
    let along = DVec3::new(0.5, 0.0, 0.75_f64.sqrt());
    let bored = |radius| {
        (holed.difference(&rod(DVec3::ZERO, along, radius)))
            .map(|body| holed.volume() - body.volume())
    };

    let left_of = |radius: f64| 4.0 * PI / 3.0 * (BALL * BALL - radius * radius).powf(1.5);
    let taken = 4.0 * PI / 3.0 * BALL.powi(3) - left_of(2.0);
    let clear = bored(2.0).expect("the rims stand 23.6° off the axis, the pole 30°");
    assert!((clear - taken).abs() <= WITHIN * holed.volume());
    assert_eq!(bored(2.5), Err(Declined::Unsupported));
}
