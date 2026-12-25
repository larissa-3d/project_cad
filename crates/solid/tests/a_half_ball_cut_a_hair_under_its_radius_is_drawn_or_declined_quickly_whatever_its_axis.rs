//! Half a ball less a shaft or a cone a hair under its radius is drawn or
//! declined quickly, whatever axis the ball is written about: where the grids of
//! the two walls are not lined up, the ring between them folds, and taking the
//! folds out is given up after a bounded work on those that stay rather than
//! carried on for minutes.
//!
//! Every ball is the half of the ball of radius 5 about the origin that stands
//! along +Y. The shafts and the cones end on the ball's middle plane, and leave
//! the quarter beyond it whole: what is kept is worked out by
//! `less_a_shaft` and `less_a_cone`. "Drawn" is a body that is exact, encloses
//! that volume and whose triangles are closed and uncrossed; "declined" is
//! `Declined::Undrawn`, and nothing else.
//!
//! Closes #1335.
//! - The half ball of 5 less a shaft leaning 30° and 45° in its flat, 0.000001,
//!   0.00001, 0.0001 and 0.0004 under its radius: drawn at its volume, closed and
//!   uncrossed, or declined, each in under 2 s —
//!   `a_half_ball_less_a_shaft_leaning_in_its_flat_is_drawn_or_declined_quickly`,
//!   and at 0.0004, where it has to be drawn,
//!   `a_half_ball_less_a_shaft_four_ten_thousandths_under_its_radius_is_drawn`
//! - The same half ball less a shaft along its axis, read from a file that writes
//!   the ball's axis along (1, 1, −1), at the same four gaps: the same —
//!   `a_half_ball_whose_file_writes_its_axis_at_a_slant_is_drawn_or_declined_quickly_less_a_shaft`,
//!   `a_half_ball_less_a_shaft_four_ten_thousandths_under_its_radius_is_drawn`
//! - The same, read from a file that writes the ball's rim as one arc through its
//!   pole: the same —
//!   `a_half_ball_whose_file_runs_its_rim_through_its_pole_is_drawn_or_declined_quickly_less_a_shaft`,
//!   `a_half_ball_less_a_shaft_four_ten_thousandths_under_its_radius_is_drawn`
//! - The half ball hollowed by a cone of its own axis, 0.00001 under its radius,
//!   its apex 1000 mm below and 1000 mm above, drawn here and read from a file:
//!   the same, the file being each of those above, the one that writes the ball's
//!   axis along (1, 1, −1) and the one that runs its rim through its pole —
//!   `a_half_ball_hollowed_by_a_cone_of_its_axis_is_drawn_or_declined_quickly`
//!
//! The 2 s are not what a test here waits for: they were timed by hand, on a
//! machine doing nothing else, and what holds them is the count of the triangles
//! looked at for a fold that stays, which is the same on every machine. The tests
//! give each answer `ANSWERED_WITHIN`, loose enough for a busy machine and far
//! short of the minute and more these cuts took, and give up at that clock rather
//! than wait for one that never comes.
//!
//! The gap of 0.0004 is held to be drawn: a bound set too low would decline it,
//! and "drawn or declined" would not see it.
//!
//! The issue also decided what the bound does not count, a fold that comes out,
//! so that a part whose folds nearly all do is drawn however many there are:
//! `a_turned_sliver_whose_folds_nearly_all_come_out_is_drawn_right_however_much_work_that_takes`.
//! It is what is left of a bored shaft bored again at 30° and at 45°, of the kind
//! seed 352000000010441 of `random_walls_at_any_angle.rs` draws, the whole turned
//! about an axis drawn at random. A bound of two million triangles on all the work
//! declined both, and no clock is held on them. The volume they are held to is not
//! read off the kernel: `sliver_volume` adds the walls up.
//!
//! And that a large part is not declined for being large:
//! `a_large_part_that_folds_in_many_places_is_drawn_as_each_of_them_is_alone`. It
//! is a block carrying a grooved rod, which folds nowhere and lays most of the
//! triangles, and hollowed by three such slivers, each of which folds hundreds of
//! times. Nearly all of these folds come out, so the part would be drawn under a
//! bound that did not grow with the drawing: that it does is held on the bound
//! itself, in `crates/solid/src/brep/tessellation/tests/given_up.rs`.

mod step_reader;

use std::f64::consts::{PI, TAU};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};
use step_reader::hand_written::half_a_ball;
use step_reader::held::alone;

const RADIUS: f64 = 5.0;

/// How long one cut may take on the wall clock, the ball drawn or read before
/// it counted in.
const ANSWERED_WITHIN: Duration = Duration::from_secs(10);

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// How far under the ball's radius the shafts stand that may be declined.
const HAIRS: [f64; 3] = [1e-6, 1e-5, 1e-4];

/// How far under the ball's radius the shafts stand that have to be drawn.
const DRAWN_UNDER: f64 = 4e-4;

const LEANS: [f64; 2] = [30.0, 45.0];

#[test]
fn a_half_ball_less_a_shaft_leaning_in_its_flat_is_drawn_or_declined_quickly() {
    for lean in LEANS {
        for hair in HAIRS {
            let what = format!("a shaft leaning {lean}° and {hair} under the ball");
            let answered = answered_in_time(&what, move || {
                half_ball().difference(&shaft(RADIUS - hair, leaning(lean)))
            });
            is_drawn_or_declined(&what, &answered, less_a_shaft(RADIUS - hair));
        }
    }
}

#[test]
fn a_half_ball_whose_file_writes_its_axis_at_a_slant_is_drawn_or_declined_quickly_less_a_shaft() {
    for hair in HAIRS {
        let what = format!("the ball's axis along (1, 1, −1), a shaft {hair} under it");
        let answered = answered_in_time(&what, move || {
            read_about(slant()).difference(&shaft(RADIUS - hair, DVec3::Z))
        });
        is_drawn_or_declined(&what, &answered, less_a_shaft(RADIUS - hair));
    }
}

#[test]
fn a_half_ball_whose_file_runs_its_rim_through_its_pole_is_drawn_or_declined_quickly_less_a_shaft()
{
    for hair in HAIRS {
        let what = format!("the ball's rim through its pole, a shaft {hair} under it");
        let answered = answered_in_time(&what, move || {
            read_about(DVec3::Z).difference(&shaft(RADIUS - hair, DVec3::Z))
        });
        is_drawn_or_declined(&what, &answered, less_a_shaft(RADIUS - hair));
    }
}

#[test]
fn a_half_ball_less_a_shaft_four_ten_thousandths_under_its_radius_is_drawn() {
    type Ball = fn() -> Body;
    let cases: [(&str, Ball, DVec3); 4] = [
        ("a shaft leaning 30°", half_ball, leaning(LEANS[0])),
        ("a shaft leaning 45°", half_ball, leaning(LEANS[1])),
        (
            "the ball's axis along (1, 1, −1)",
            || read_about(slant()),
            DVec3::Z,
        ),
        (
            "the ball's rim through its pole",
            || read_about(DVec3::Z),
            DVec3::Z,
        ),
    ];
    let radius = RADIUS - DRAWN_UNDER;
    for (what, ball, along) in cases {
        let answered = answered_in_time(what, move || ball().difference(&shaft(radius, along)));
        let left = answered.unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        is_sound(what, &left, less_a_shaft(radius));
    }
}

#[test]
fn a_half_ball_hollowed_by_a_cone_of_its_axis_is_drawn_or_declined_quickly() {
    let radius = RADIUS - 1e-5;
    for (stands, apex) in [("below", -1000.0), ("above", 1000.0)] {
        for (from, ball) in [
            ("drawn here", half_ball as fn() -> Body),
            (
                "read from a file that runs its rim through its pole",
                || read_about(DVec3::Z),
            ),
            ("read from a file that writes its axis at a slant", || {
                read_about(slant())
            }),
        ] {
            let what = format!("a ball {from}, a cone whose apex stands 1000 {stands}");
            let answered = answered_in_time(&what, move || ball().difference(&cone(radius, apex)));
            is_drawn_or_declined(&what, &answered, less_a_cone(radius, apex));
        }
    }
}

#[test]
fn a_turned_sliver_whose_folds_nearly_all_come_out_is_drawn_right_however_much_work_that_takes() {
    let axis = DVec3::new(-0.7613439119547727, 0.6227291828775571, 0.1804544610755111);
    let turn = DQuat::from_axis_angle(axis, 1.7613866372502378);
    for lean in LEANS {
        let what = format!("a sliver leaning {lean}° and turned");
        let sliver = sliver_of_a_bored_shaft(turn, lean, DVec3::ZERO)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        is_sound(&what, &sliver, sliver_volume(lean));
    }
}

#[test]
fn a_large_part_that_folds_in_many_places_is_drawn_as_each_of_them_is_alone() {
    let [wide, high, deep] = [900.0, 300.0, 300.0];
    let grooves = 100;
    let mut part = block(wide, high, deep)
        .union(&grooved_rod(grooves, DVec3::new(wide / 2.0, high, 0.0)))
        .expect("a rod standing on the block");
    let mut expected_volume = wide * high * deep + grooved_rod_volume(grooves);

    for middle in [150.0, 450.0, 750.0] {
        let what = format!("hollowed as far as {middle}");
        let middle = DVec3::new(middle, high / 2.0, 0.0);
        let sliver =
            sliver_of_a_bored_shaft(DQuat::IDENTITY, 45.0, middle).expect("a shaft bored twice");
        expected_volume -= sliver_volume(45.0);
        part = part
            .difference(&sliver)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        is_sound(&what, &part, expected_volume);
    }
}

/// What `answer` gives, or a failure once the clock has run out: the thread is
/// left behind, for the end of the tests to stop.
fn answered_in_time(
    what: &str,
    answer: impl FnOnce() -> Result<Body, Declined> + Send + 'static,
) -> Result<Body, Declined> {
    let (told, heard) = mpsc::channel();
    thread::spawn(move || told.send(answer()));
    heard
        .recv_timeout(ANSWERED_WITHIN)
        .unwrap_or_else(|none| panic!("{what}: no answer in {ANSWERED_WITHIN:?}, {none}"))
}

fn is_drawn_or_declined(what: &str, answered: &Result<Body, Declined>, expected_volume: f64) {
    match answered {
        Ok(left) => is_sound(what, left, expected_volume),
        Err(declined) => assert_eq!(*declined, Declined::Undrawn, "{what}: declined"),
    }
}

fn is_sound(what: &str, body: &Body, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

/// What a shaft of `radius` ending on the ball's middle plane leaves of the half
/// ball: the quarter beyond the plane, and half of the ring round the shaft,
/// which is a ball's of radius `√(R² − r²)` as a bead's is.
fn less_a_shaft(radius: f64) -> f64 {
    let ring = RADIUS * RADIUS - radius * radius;
    PI * RADIUS.powi(3) / 3.0 + PI / 3.0 * ring.powf(1.5)
}

/// What a cone of `radius` on the ball's middle plane, its apex on the axis at
/// `apex`, leaves of the half ball: the quarter beyond the plane, and half of the
/// ring round the cone.
///
/// At `s` from the plane the ring is `π(R² − s² − r²(1 − s/d)²)` wide, `d` how far
/// the apex stands: `c + 2bs − as²` times π, which runs out where the cone comes
/// through the ball.
fn less_a_cone(radius: f64, apex: f64) -> f64 {
    let slope = radius / apex.abs();
    let (a, b) = (1.0 + slope * slope, radius * slope);
    let c = RADIUS * RADIUS - radius * radius;
    let through = (b + (b * b + a * c).sqrt()) / a;
    let ring = through * (c + through * (b - a * through / 3.0));
    PI * RADIUS.powi(3) / 3.0 + PI / 2.0 * ring
}

/// The axis of the ball lies in the flat of its half: a shaft leaning off it
/// stays in the flat.
fn leaning(degrees: f64) -> DVec3 {
    let lean = degrees.to_radians();
    DVec3::new(lean.sin(), 0.0, lean.cos())
}

fn slant() -> DVec3 {
    DVec3::new(1.0, 1.0, -1.0).normalize()
}

fn read_about(axis: DVec3) -> Body {
    alone("half a ball", &half_a_ball(axis))
}

/// An outline as the drawing hands it to the kernel, read on `sampled` where
/// it is turned.
fn drawn(outline: Contour, sampled: Vec<DVec2>) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(Box::leak(sampled.into_boxed_slice())),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A profile turned about the second axis of `frame`.
fn turned(profile: &Profile, frame: Frame, angle: f64) -> Body {
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(profile, frame, &Turn::of(axis, angle, 0.0, profile))
        .expect("a profile turns")
}

/// A profile of straight runs.
fn polygon(corners: Vec<DVec2>) -> Profile<'static> {
    let outline = Contour {
        runs: vec![Run::Straight; corners.len()],
        corners: corners.clone(),
    };
    drawn(outline, corners)
}

fn upright() -> Frame {
    Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    }
}

fn half_ball() -> Body {
    let half_disc = Contour {
        corners: vec![DVec2::NEG_Y * RADIUS, DVec2::Y * RADIUS],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let sampled = (0..=32)
        .map(|step| DVec2::from_angle(PI * (f64::from(step) / 32.0 - 0.5)) * RADIUS)
        .collect();
    turned(&drawn(half_disc, sampled), upright(), PI)
}

fn cone(radius: f64, apex: f64) -> Body {
    let corners = vec![DVec2::Y * apex, DVec2::X * radius, DVec2::ZERO];
    turned(&polygon(corners), upright(), TAU)
}

/// A shaft whose axis runs from `from` along `travel`, not along X.
fn round_bar(radius: f64, from: DVec3, travel: DVec3) -> Body {
    let along = travel.normalize();
    let u = DVec3::X.reject_from_normalized(along).normalize();
    let disc = Contour {
        corners: vec![DVec2::X * radius],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let frame = Frame {
        origin: from,
        u,
        v: along.cross(u),
    };
    Body::default()
        .tool_raised(&drawn(disc, Vec::new()), frame, travel)
        .expect("a disc is raised")
}

/// A shaft along `along` that comes through the ball and ends on its middle
/// plane.
fn shaft(radius: f64, along: DVec3) -> Body {
    round_bar(radius, along * -10.0, along * 10.0)
}

fn block(wide: f64, high: f64, deep: f64) -> Body {
    let corners = [[0.0, 0.0], [wide, 0.0], [wide, high], [0.0, high]].map(DVec2::from);
    let frame = Frame {
        origin: DVec3::NEG_Z * deep / 2.0,
        u: DVec3::X,
        v: DVec3::Y,
    };
    Body::default()
        .tool_raised(&polygon(corners.to_vec()), frame, DVec3::Z * deep)
        .expect("a block is raised")
}

/// A rod standing along +Y on `foot`, 100 in radius, every other 2 mm of it
/// turned down to 90.
fn grooved_rod(grooves: u32, foot: DVec3) -> Body {
    let mut corners = vec![DVec2::ZERO];
    for groove in 0..grooves {
        let from = 4.0 * f64::from(groove);
        corners.extend(
            [
                [100.0, from],
                [100.0, from + 2.0],
                [90.0, from + 2.0],
                [90.0, from + 4.0],
            ]
            .map(DVec2::from),
        );
    }
    corners.push(DVec2::Y * 4.0 * f64::from(grooves));
    let frame = Frame {
        origin: foot,
        u: DVec3::X,
        v: DVec3::Y,
    };
    turned(&polygon(corners), frame, TAU)
}

fn grooved_rod_volume(grooves: u32) -> f64 {
    f64::from(grooves) * 2.0 * PI * (100.0_f64.powi(2) + 90.0_f64.powi(2))
}

const SLIVER_RADIUS: f64 = 105.0;
const SLIVER_HEIGHT: f64 = 135.0;

/// How far under the shaft's radius its bore stands, and how far off its axis.
const BORED_UNDER: f64 = 3e-7;
const BORED_OFF: f64 = 8.05e-4;

/// What is left of a shaft along Y bored by another a hair thinner and a hair
/// off its axis, then by one of its own radius leaning `lean` degrees off it: two
/// walls less than a thousandth of a millimetre thick, which fold. The whole is
/// turned by `turn`.
fn sliver_of_a_bored_shaft(turn: DQuat, lean: f64, middle: DVec3) -> Result<Body, Declined> {
    let through = |radius: f64, middle: DVec3, along: DVec3| {
        round_bar(radius, middle - along * 461.0, along * 922.0)
    };
    let along = turn * DVec3::Y;
    let shaft = round_bar(
        SLIVER_RADIUS,
        middle - along * SLIVER_HEIGHT / 2.0,
        along * SLIVER_HEIGHT,
    );
    let bore = through(
        SLIVER_RADIUS - BORED_UNDER,
        middle - turn * DVec3::X * BORED_OFF,
        along,
    );
    let leaning = turn * (DQuat::from_rotation_z(lean.to_radians()) * DVec3::Y);
    shaft
        .difference(&bore)?
        .difference(&through(SLIVER_RADIUS, middle, leaning))
}

/// What that sliver holds, added up over the angle round the shaft: at each, how
/// thick the wall is, times how much of the shaft's height the leaning one leaves,
/// which it goes through between the two heights where it stands as far from its
/// own axis as its radius.
fn sliver_volume(lean: f64) -> f64 {
    const STEPS: u32 = 100_000;
    let (sin, cos) = lean.to_radians().sin_cos();
    let bore = SLIVER_RADIUS - BORED_UNDER;
    let step = PI / f64::from(STEPS);
    let sum: f64 = (0..STEPS)
        .map(|at| {
            let round = DVec2::from_angle((f64::from(at) + 0.5) * step);
            let inner = (bore * bore - (BORED_OFF * round.y).powi(2)).sqrt() - BORED_OFF * round.x;
            let thick = (SLIVER_RADIUS - inner).max(0.0);
            let middle = (SLIVER_RADIUS + inner) / 2.0;
            let [x, z] = (round * middle).to_array();
            let reach = (SLIVER_RADIUS * SLIVER_RADIUS - z * z).sqrt();
            let half = SLIVER_HEIGHT / 2.0;
            let [low, high] =
                [-reach, reach].map(|reach| ((reach - x * cos) / sin).clamp(-half, half));
            middle * thick * (SLIVER_HEIGHT - (high - low))
        })
        .sum();
    2.0 * step * sum
}
