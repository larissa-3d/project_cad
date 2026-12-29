//! Closes #1347.
//! - A knob of radius 20 mm and height 30 mm, its top edge rounded by 5 mm, is
//!   drawn with as many triangles 3 m from the origin as with a corner of its
//!   box at the origin, closed and uncrossed, at ten random turns —
//!   `a_knob_3_m_from_the_origin_is_drawn_with_as_many_triangles_as_with_a_corner_of_its_box_there`,
//!   its volume held beside it
//! - A sketched disc extruded 3 m from the origin looks as round as one
//!   extruded at the origin —
//!   `a_disc_extruded_3_m_from_the_origin_has_as_many_sides_as_with_a_corner_of_its_box_there`,
//!   its sides counted round its top; read as #1347 decided it, "at the origin"
//!   being with a corner of its box there
//! - No draw of the random campaigns that is built today is lost — held on one
//!   shaft whose drawing crosses 3 m away when cut as finely as its size asks,
//!   and which is still built, and drawn as coarsely as before, by
//!   `a_shaft_bored_twice_a_hair_off_its_axis_3_m_from_the_origin_is_still_built_and_drawn_whole`;
//!   an export of it, whose gap is asked for, is never that coarse:
//!   `the_same_shaft_written_to_stl_stands_within_the_gap_asked_for`; on a
//!   ball whose finer drawing crosses and holds more triangles than a first cut
//!   is weighed for a crossing at —
//!   `a_ball_bored_a_hair_inside_its_equator_3_m_from_the_origin_is_drawn_closed_and_uncrossed`;
//!   and on two bored balls read from STEP, whose exact volume that far away is
//!   some thousandths off, which is #1353's to cure and no volume asked for
//!   here: until it is, how near its drawing a read body is held to must not
//!   tighten, or the file is refused —
//!   `a_step_file_of_a_ball_bored_near_its_edge_still_opens_3_m_from_the_origin`;
//!   the campaigns themselves, no test: they are too long for the gate, and
//!   are run by hand before and after the change
//!
//! What must not break: a part whose box holds the origin is drawn as it was —
//! `a_part_whose_box_holds_the_origin_is_drawn_with_the_triangles_it_had_before`,
//! its counts within a fiftieth of those the kernel gave before #1347, a sine
//! being rounded otherwise on another system. That the kernel looks at a
//! body in doubt as finely as the view draws it, far away too, is held inside
//! the crate, in `brep/combine/tests/doubt.rs`.

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, step, stl};
use step_reader::carried;

mod step_reader;

const AWAY: f64 = 3000.0;

const KNOB: f64 = 20.0;
const TALL: f64 = 30.0;
const ROUND: f64 = 5.0;

/// The numbers a raised disc's top and wall answer to.
const TOP: usize = 1;
const WALL: usize = 2;

/// A disc sketched about `centre` in `frame` and raised by `height`.
fn disc(centre: DVec2, radius: f64, height: f64, frame: Frame) -> Body {
    let outline = Contour {
        corners: vec![centre + DVec2::X * radius],
        runs: vec![Run::Round {
            center: centre,
            turn: TAU,
        }],
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let part = Body::default();
    let raised = part
        .tool_raised(&profile, frame, frame.normal() * height)
        .expect("the disc raises");
    part.union(&raised).expect("the disc is a part")
}

const BORE: f64 = 5.0;
const HALF: f64 = 4.0;

/// A round tool of radius [`BORE`] about an axis through `at`, leaning
/// `degrees` from Z towards Y and running `half` to either side.
fn leaning(at: DVec3, degrees: f64, half: f64) -> Body {
    rod(
        at,
        DQuat::from_rotation_x(-degrees.to_radians()),
        BORE,
        half,
    )
}

/// A round tool of `radius` about Z turned by `turn`, through `at` and running
/// `half` to either side.
fn rod(at: DVec3, turn: DQuat, radius: f64, half: f64) -> Body {
    let foot = at - turn * DVec3::Z * half;
    disc(DVec2::ZERO, radius, 2.0 * half, plane(turn, foot))
}

/// A ball of `radius` about `at`, its poles along Z.
fn ball(at: DVec3, radius: f64) -> Body {
    let half = Contour {
        corners: vec![DVec2::Y * -radius, DVec2::Y * radius],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| DVec2::from_angle(-FRAC_PI_2 + PI * f64::from(step) / 32.0) * radius)
        .collect();
    let profile = Profile {
        exact: Some((half, Vec::new())),
        sampled: Loop::straight(&sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: at,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let part = Body::default();
    let turned = part
        .tool_turned(&profile, frame, &Turn::of(about, TAU, 0.0, &profile))
        .expect("the ball turns");
    part.union(&turned).expect("the ball is a part")
}

/// A shaft about Z through `at`, bored square across along Y and then along
/// its own axis but for `lean` degrees, each bore of the shaft's radius. The
/// first cut as fine as its size asks comes out wrong at a lean of 0.001 and
/// 0.002, and at 0.002 so does every other way of cutting it that finely.
fn bored_twice(at: DVec3, lean: f64) -> Body {
    leaning(at, 0.0, HALF)
        .difference(&leaning(at, 90.0, 8.0))
        .expect("a bore square to the shaft is cut")
        .difference(&leaning(at, lean, 8.0))
        .unwrap_or_else(|declined| panic!("at {at}, leaning {lean}: declined, {declined:?}"))
}

/// The ground's plane turned by `turn`, its origin at `at`.
fn plane(turn: DQuat, at: DVec3) -> Frame {
    Frame {
        origin: at,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    }
}

/// The knob turned by `turn`, the middle of its foot at `at`.
fn knob(turn: DQuat, at: DVec3) -> Body {
    let post = disc(DVec2::ZERO, KNOB, TALL, plane(turn, at));
    let rim = [vec![TOP as u32], vec![WALL as u32]];
    let named = post.edge_names();
    let name = (named.iter())
        .find(|name| name.between == rim)
        .expect("the post has a top rim");
    let rounded = post.fillet(name, ROUND).expect("the rim is rounded");
    assert_eq!(rounded.taken, ROUND, "the round asked is the round laid");
    rounded.body
}

/// The post less what its round takes off: by Pappus, the square between the
/// top and the wall less the quarter disc in it, each carried round the axis.
fn volume_of_the_knob() -> f64 {
    let inner = KNOB - ROUND;
    let square = ROUND * ROUND * TAU * (inner + ROUND / 2.0);
    let quarter = PI * ROUND * ROUND / 4.0 * TAU * (inner + 4.0 * ROUND / (3.0 * PI));
    PI * KNOB * KNOB * TALL - (square - quarter)
}

fn a_way(random: &mut Random) -> DVec3 {
    let z: f64 = random.between(-1.0, 1.0);
    let around = random.between(0.0, TAU);
    let across = (1.0 - z * z).sqrt();
    DVec3::new(across * around.cos(), across * around.sin(), z)
}

/// The lowest corner of a body's box.
fn low(body: &Body) -> DVec3 {
    body.bounds().expect("the body holds matter").0
}

/// How many sides a disc's top is drawn with: the points round its rim.
fn sides(body: &Body) -> usize {
    let round: BTreeSet<[u64; 3]> = (body.triangles_of(TOP).flatten())
        .map(|point| point.to_array().map(f64::to_bits))
        .collect();
    round.len()
}

#[test]
fn a_knob_3_m_from_the_origin_is_drawn_with_as_many_triangles_as_with_a_corner_of_its_box_there() {
    let volume = volume_of_the_knob();
    let mut wrong = Vec::new();
    for seed in 0..10 {
        let mut random = Random::seeded(seed);
        let turn = DQuat::from_axis_angle(a_way(&mut random), random.between(0.0, TAU));
        let by = a_way(&mut random) * AWAY;
        let beside = knob(turn, -low(&knob(turn, DVec3::ZERO)));
        let far = knob(turn, by);
        let place = format!("seed {seed}, turned by {turn:?}, moved by {by:?}");

        let (few, many) = (far.triangles().len(), beside.triangles().len());
        if few != many {
            wrong.push(format!(
                "{place}: {few} triangles, {many} beside the origin"
            ));
        }
        for (what, body) in [("beside the origin", &beside), ("far", &far)] {
            let drawn = body.triangles();
            assert!(body.is_exact(), "{place}: {what}, not exact");
            assert_eq!(closed(&drawn), Ok(()), "{place}: {what}, drawn open");
            assert_eq!(uncrossed(&drawn), Ok(()), "{place}: {what}, drawn crossed");
            assert!(
                (body.volume() - volume).abs() <= 1e-9 * volume,
                "{place}: {what}, it holds {}, not {volume}",
                body.volume()
            );
        }
    }
    assert!(
        wrong.is_empty(),
        "the knob is drawn otherwise far away at {} of its 10 places:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_disc_extruded_3_m_from_the_origin_has_as_many_sides_as_with_a_corner_of_its_box_there() {
    let ground = |up: f64| plane(DQuat::IDENTITY, DVec3::Z * up);
    let mut wrong = Vec::new();
    for (radius, height) in [(20.0, 10.0), (5.0, 60.0), (0.2, 0.1)] {
        let beside = sides(&disc(DVec2::splat(radius), radius, height, ground(0.0)));
        for (sketched, up) in [
            (DVec2::new(AWAY, 0.0), 0.0),
            (DVec2::new(-1800.0, 2400.0), 0.0),
            (DVec2::ZERO, AWAY),
        ] {
            let far = sides(&disc(sketched, radius, height, ground(up)));
            if far != beside {
                wrong.push(format!(
                    "radius {radius}, height {height}, about {sketched} on a plane {up} up: \
                     {far} sides, {beside} beside the origin"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_part_whose_box_holds_the_origin_is_drawn_with_the_triangles_it_had_before() {
    let upright = DQuat::IDENTITY;
    let leaning = DQuat::from_rotation_x(0.7);
    let on_the_ground = plane(upright, DVec3::ZERO);
    let found = [
        ("a knob centred", knob(upright, DVec3::Z * -15.0)),
        ("a knob standing there", knob(upright, DVec3::ZERO)),
        (
            "a knob off centre",
            knob(upright, DVec3::new(12.0, -5.0, -4.0)),
        ),
        ("a knob leaning", knob(leaning, DVec3::new(3.0, 6.0, -9.0))),
        (
            "a disc centred",
            disc(DVec2::ZERO, 20.0, 10.0, on_the_ground),
        ),
        (
            "a disc off centre",
            disc(DVec2::new(15.0, 2.0), 20.0, 10.0, on_the_ground),
        ),
        (
            "a disc on a corner",
            disc(DVec2::splat(20.0), 20.0, 10.0, on_the_ground),
        ),
    ]
    .map(|(what, body)| (what, body.triangles().len()));
    let before = [
        ("a knob centred", 20396),
        ("a knob standing there", 13668),
        ("a knob off centre", 13260),
        ("a knob leaning", 15556),
        ("a disc centred", 636),
        ("a disc off centre", 476),
        ("a disc on a corner", 444),
    ];
    let moved: Vec<_> = (found.iter().zip(before))
        .filter(|&(&(_, now), (_, then))| now.abs_diff(then) * 50 > then)
        .collect();
    assert!(
        moved.is_empty(),
        "drawn otherwise, now and before: {moved:?}"
    );
}

#[test]
fn a_shaft_bored_twice_a_hair_off_its_axis_3_m_from_the_origin_is_still_built_and_drawn_whole() {
    for at in DVec3::AXES.map(|axis| axis * AWAY) {
        for lean in [1e-3, 2e-3] {
            let what = format!("at {at}, leaning {lean}");
            let body = bored_twice(at, lean);
            let drawn = body.triangles();
            assert!(body.is_exact(), "{what}: not exact");
            assert!(!drawn.is_empty(), "{what}: nothing drawn");
            assert_eq!(closed(&drawn), Ok(()), "{what}: drawn open");
            assert_eq!(uncrossed(&drawn), Ok(()), "{what}: drawn crossed");
        }
    }
}

#[test]
fn the_same_shaft_written_to_stl_stands_within_the_gap_asked_for() {
    const GAP: f64 = 2e-3;
    const LEAN: f64 = 1e-3;
    let rounding = 2.0 * AWAY * f64::from(f32::EPSILON);
    for at in DVec3::AXES.map(|axis| axis * AWAY) {
        let written = stl::of(&bored_twice(at, LEAN), GAP, 1.0).expect("the shaft is covered");
        let read = stl::read(&written, 1.0).expect("the file is read back");
        let tilted = DQuat::from_rotation_x(-LEAN.to_radians()) * DVec3::Z;
        let off = |point: DVec3| {
            let from = point - at;
            [DVec3::Z, DVec3::Y, tilted]
                .map(|axis| (from.reject_from_normalized(axis).length() - BORE).abs())
                .into_iter()
                .chain([(from.z.abs() - HALF).abs()])
                .fold(f64::INFINITY, f64::min)
        };
        let furthest = (read.triangles().iter())
            .flat_map(|[a, b, c]| [(a + b) / 2.0, (b + c) / 2.0, (c + a) / 2.0])
            .map(off)
            .fold(0.0, f64::max);
        assert!(!read.triangles().is_empty(), "at {at}: nothing written");
        assert!(
            furthest <= GAP + rounding,
            "at {at}: a side of a triangle stands {furthest} off the shaft, asked within {GAP}"
        );
    }
}

#[test]
fn a_ball_bored_a_hair_inside_its_equator_3_m_from_the_origin_is_drawn_closed_and_uncrossed() {
    const BALL: f64 = 10.0;
    const HOLE: f64 = 4.505;
    let turn = DQuat::from_rotation_x(85.46_f64.to_radians());
    let mut wrong = Vec::new();
    for way in [DVec3::X, DVec3::Y, DVec3::new(-0.6, 0.0, 0.8)] {
        let at = way * AWAY;
        let middle = at + DVec3::X * (BALL - HOLE - 0.00022);
        let body = ball(at, BALL)
            .difference(&rod(middle, turn, HOLE, 2.0 * BALL))
            .expect("the ball is bored");
        let drawn = body.triangles();
        let flaw = closed(&drawn).and_then(|()| uncrossed(&drawn)).err();
        if drawn.is_empty() || flaw.is_some() {
            wrong.push(format!("at {at}: {} triangles, {flaw:?}", drawn.len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_step_file_of_a_ball_bored_near_its_edge_still_opens_3_m_from_the_origin() {
    let mut wrong = Vec::new();
    for seed in [83, 103] {
        let mut random = Random::seeded(seed);
        let radius = random.between(6.0, 12.0);
        let hole = random.between(0.3, 0.6) * radius;
        let past = random.between(-0.02, 0.02) * radius;
        let turn = DQuat::from_rotation_x(random.between(0.0, FRAC_PI_2));
        let by = a_way(&mut random) * AWAY;
        let bored = ball(DVec3::ZERO, radius)
            .difference(&rod(
                DVec3::X * (radius - hole + past),
                turn,
                hole,
                3.0 * radius,
            ))
            .expect("the ball is bored");
        let text = step::of(&bored, 1.0).expect("the ball is written");
        match step::read(&carried(&text, by), 1.0).as_deref() {
            Ok([body]) if body.is_exact() => {}
            Ok(bodies) => wrong.push(format!("seed {seed}: {} bodies, not exact", bodies.len())),
            Err(refused) => wrong.push(format!(
                "seed {seed}, a ball of {radius} bored at {hole}, moved by {by}: {refused:?}"
            )),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
