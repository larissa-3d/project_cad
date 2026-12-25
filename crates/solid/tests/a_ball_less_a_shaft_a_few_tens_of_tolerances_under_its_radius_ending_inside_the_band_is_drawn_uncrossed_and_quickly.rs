//! A shaft along z through a ball's centre, a few tens of the kernel's
//! tolerances under its radius, meets the sphere along two circles a
//! thousandth or two either side of its equator about z. That is further off
//! than the hair decision 12 lays onto the touch, so the shaft is cut as it
//! was drawn, and the ball it bores keeps a ring between the shaft's wall and
//! its sphere that thins to nothing along those circles. Where the shaft's
//! end plane stands inside the band between them, the ball less the shaft is
//! drawn uncrossed, in the time the same cut takes beside a shaft a hair
//! under the radius that decision 12 lays onto the touch, whatever axis the
//! ball was turned about.
//!
//! Closes #1137.
//! - The ball of 5 about z, and turned at a slant about (1, 0, 1)/√2, less
//!   the shaft of 5 − 40 tolerances ending at z = ±(a − 1e-5): built, exact,
//!   closed, uncrossed, the arithmetic's volume, each in under a second in
//!   release —
//!   `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_ending_inside_the_band_is_built_exact_closed_uncrossed_and_of_the_arithmetic_s_volume_each_cut_in_under_a_second`.
//!   Read as: the ball a half disc of radius 5 turned whole about the line
//!   through the origin along z, or along (1, 0, 1)/√2, its sphere's chart
//!   laid about that line, as #956's and #1109's balls are; the shaft a round
//!   about the z axis of radius b, 5 less 40 of the kernel's tolerances at
//!   the reach the ball and the shaft are read at, as #1109's file reckons
//!   its 2, 5 and 15 — 10 for a shaft standing out to z = ±10, the ball's 5
//!   for one standing between the two planes; a where the shaft's wall meets
//!   the sphere, √(5² − b²); the shaft standing from the plane z = −(a − 1e-5)
//!   up to z = 10, from z = −10 up to the plane z = a − 1e-5, or between the
//!   two, so that either end, or both, stands inside the band, as #1109's
//!   shafts stand; less, the ball cut by the shaft; built, never declined;
//!   exact, the exact kernel computed the step; closed and uncrossed, its
//!   triangles so by `soundness`; the arithmetic's volume, within a
//!   billionth of the matter in play, the ball and the shaft, of the ball
//!   less the slices of it the shaft takes — the shaft's whole disc within a
//!   of the equator, the ball's π (5² − z²) beyond — or of that with the
//!   shaft laid onto the touch, as #1109 allows, the two standing well within
//!   that billionth of each other here; each in under a second in release,
//!   each cut timed alone on the wall clock, once, the shaft raised before
//!   and the checks run after, and held under [`QUICK`] in the profile the
//!   tests run in. The cut draws the body as it builds it, so the time is
//!   that of the drawing too. That profile builds `larissa_solid` and every
//!   dependency at `opt-level` 2 (the workspace's `Cargo.toml`): it is no
//!   faster than release, and the same cuts beside the shafts of 2, 5 and 15
//!   tolerances took as long there as in release, about a tenth of a second,
//!   so a cut held under a second there is under a second in release, and
//!   its neighbours meet that bound with room several times over
//! - #956's and #1109's tests keep their bodies — no test: they are the
//!   tests of `spheres_of_one_centre_and_radius_are_one_surface_whatever_their_axes.rs`
//!   and of
//!   `a_shaft_a_hair_under_a_ball_s_radius_its_end_inside_the_band_is_laid_onto_the_touch_whatever_axis_the_ball_was_turned_about.rs`,
//!   those #956 added to `src/brep/relation/tests/round.rs`,
//!   `src/brep/selection/tests/round.rs`,
//!   `src/brep/tessellation/sampling/tests/rows.rs` and
//!   `crates/part/tests/the_exact_kernel_turns_the_part.rs`, and those #1109
//!   added to `src/brep/tessellation/sampling/axis/tests.rs`,
//!   `src/brep/tessellation/sampling/tests/conic.rs` and
//!   `src/brep/tessellation/sampling/tests/crossed.rs`; running them
//!   unchanged is the answer, but for #956's ball turned about x, whose
//!   decline near its chart's poles #1209 turned into a build
//!
//! Beyond the criteria: the same cuts drawn within the drawing's tolerance of
//! their surfaces, as #1138 holds the knife-edge rim a shaft less a ball
//! leaves — every triangle of a curved face within [`SAG`] of it, and the
//! matter the triangles enclose within [`SPREAD`] of it over their area. A
//! cut made uncrossed by drawing the ring coarser than the drawing's
//! tolerance would not be drawn the way the issue asks —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_ending_inside_the_band_is_drawn_within_the_drawing_s_tolerance_of_its_surfaces`.
//! The cuts are drawn so already, crossed as they are; the test is a net
//! under the change.
//!
//! And the rings thicker than those, which the change must not lose. A ring
//! the sphere and the shaft's wall bound between the same two circles is as
//! thick at the equator as the shaft stands under the ball's radius, d, and
//! √(40 d) tall in a ball of 5: a shaft a few ten-thousandths under leaves a
//! ring a tenth or two tall, which the view, at its tolerance of a
//! thousandth at the ball's reach, drew closed and uncrossed in a fraction
//! of a second on #1109's branch. The ball about z or at the slant less a
//! shaft through it, or less one whose end plane stands [`BARELY`] inside
//! the band — close enough that the plane's circle on the sphere and the
//! shaft's rim are one, so that the ring is bounded by the same circles
//! there too — still has its ring drawn: triangles on the sphere and on the
//! wall over the band, closed, uncrossed, and enclosing what the body holds
//! within the drawing's tolerance over their area —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_a_few_ten_thousandths_under_its_radius_through_it_or_ending_a_hair_inside_the_band_still_has_its_ring_drawn`.
//! A ring a few hundredths thick is no thicker than the gap the coarse level
//! of an STL export allows, 0.1 millimetre, or the normal one, 0.02
//! (`larissa_app`'s `export.rs`); it was written closed and uncrossed on
//! #1109's branch at every level about as fine as it is thin, or finer, and
//! still is, read back from the bytes not empty, closed and uncrossed —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_a_few_hundredths_under_its_radius_through_it_is_written_to_stl_not_empty_closed_and_uncrossed_at_every_level_about_as_fine_as_its_ring_or_finer`.
//! And the ring a shaft through the ball 40 tolerances under its radius
//! leaves, crossed and some seconds long on #1109's branch, is drawn closed
//! and uncrossed, or not drawn at all, in under [`QUICK`] —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_through_it_is_drawn_closed_and_uncrossed_in_under_a_second`.
//! A ball cut by a shaft reaching far past it keeps the shaft's reach, and
//! the kernel's tolerance with it, as its scale (#824), while the view draws
//! the ball at its own reach: a ring the view drew closed and uncrossed on
//! #1109's branch, a quarter or three quarters tall, is a few hundred of the
//! kernel's tolerances thick at the reach of a shaft standing out a thousand
//! or ten thousand times the ball's radius either way. The ball less such a
//! shaft, through it or ending [`BARELY`] inside the band, still has its
//! ring drawn, as the view draws the ring a short shaft leaves —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_reaching_a_thousand_or_ten_thousand_times_further_than_it_still_has_its_ring_drawn`.
//! The other way round, the criterion's 40 tolerances are counted at the
//! reach the cut is read at, and a shaft reaching further brings a coarser
//! tolerance with it: 40 of them under the ball's radius, a shaft standing
//! out twenty or forty times that radius either way leaves a ring ten or
//! twenty times as thick as the criterion's, still far thinner than anything
//! the view can draw, which was drawn crossed, in seconds to most of a
//! minute, once the criterion's own rings were left undrawn. The ball less
//! such a shaft, through it or ending [`INSIDE`] inside the band, is held as
//! the criterion holds its cuts: built, exact, closed, uncrossed, of the
//! arithmetic's volume, each cut in under [`QUICK`] — the drawing of the
//! ring a shaft through the ball leaves allowed to be empty, as beside the
//! short shaft through it —
//! `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_reaching_twenty_or_forty_times_its_radius_forty_of_the_cut_s_tolerances_under_it_through_it_or_ending_inside_the_band_is_built_exact_closed_uncrossed_and_of_the_arithmetic_s_volume_each_cut_in_under_a_second`.

use std::f64::consts::{PI, TAU};
use std::time::{Duration, Instant};

use glam::{DVec2, DVec3, Vec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{Triangle, closed, enclosed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, stl};

/// How far the matter a body holds may stand from the arithmetic's, as a
/// share of the matter in play: the kernel's billionth.
const EXACT: f64 = 1e-9;

/// The radius of every ball here, about the origin.
const RADIUS: f64 = 5.0;

/// The ball of [`RADIUS`].
const BALL: f64 = 4.0 * PI / 3.0 * RADIUS * RADIUS * RADIUS;

/// How many of the kernel's tolerances the shaft stands under the ball's
/// radius: twice the hair, [`Scale::HAIR`] of them, within which decision 12
/// lays a shaft onto the touch.
const UNDER: f64 = 40.0;

/// How far inside the band the shaft's end plane stands, from the circle the
/// shaft's wall meets the sphere along.
const INSIDE: f64 = 1e-5;

/// How long one cut may take on the wall clock, the shaft raised before it
/// and the checks run after: the criterion's second.
const QUICK: Duration = Duration::from_secs(1);

/// The balls the criterion names, each with how it was turned.
fn balls() -> [(&'static str, DVec3); 2] {
    [
        ("about z", DVec3::Z),
        (
            "at a slant, about (1, 0, 1)/√2,",
            DVec3::new(1.0, 0.0, 1.0).normalize(),
        ),
    ]
}

/// An outline with its runs, as the drawing hands it to the exact kernel.
fn exact(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A ball of [`RADIUS`] about the origin: a half disc turned whole about the
/// line through the origin along `axis`, its sphere's chart laid about that
/// line, its poles 5 along it either way. #956's.
fn ball_about(axis: DVec3) -> Body {
    let sampled: &'static [DVec2] = Box::leak(
        (0..=32)
            .map(|step| DVec2::from_angle(-PI / 2.0 + PI * f64::from(step) / 32.0) * RADIUS)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let half = Contour {
        corners: vec![DVec2::new(0.0, -RADIUS), DVec2::new(0.0, RADIUS)],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let profile = Profile {
        exact: Some((half, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: DVec3::ZERO,
        u: axis.any_orthonormal_vector(),
        v: axis,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&profile, frame, &Turn::of(along_v, TAU, 0.0, &profile))
        .expect("the exact kernel turns the ball")
}

/// A shaft of `radius` along z through the origin, from z = `from` to `to`,
/// a tool of `part`.
fn shaft_along_z(part: &Body, radius: f64, from: f64, to: f64) -> Body {
    part.tool_raised(
        &exact(Contour {
            corners: vec![DVec2::X * radius],
            runs: vec![Run::Round {
                center: DVec2::ZERO,
                turn: TAU,
            }],
        }),
        Frame {
            origin: DVec3::Z * from,
            u: DVec3::X,
            v: DVec3::Y,
        },
        DVec3::Z * (to - from),
    )
    .expect("the shaft raises")
}

/// The shafts the criterion names, each with where it starts and ends: of
/// the ball's radius less [`UNDER`] of the tolerance it and the ball are read
/// at, its wall meeting the sphere along the circles z = ±a, a = √(r² − b²),
/// a thousandth or two either side of the equator about z; standing from the
/// plane [`INSIDE`] above z = −a, within the band between those circles, up
/// to z = 10, past the ball; from z = −10 up to the plane [`INSIDE`] under
/// z = a; or between the two planes. The first two are read at the reach of
/// 10 they stand to, the third at the ball's. #1109's, further under.
fn shafts() -> [(f64, f64, f64); 3] {
    let under = |reach: f64| RADIUS - UNDER * Scale::of(reach).eps();
    let inside = |radius: f64| (RADIUS * RADIUS - radius * radius).sqrt() - INSIDE;
    let [far, near] = [under(10.0), under(RADIUS)];
    [
        (far, -inside(far), 10.0),
        (far, -10.0, inside(far)),
        (near, -inside(near), inside(near)),
    ]
}

/// What a shaft of `radius` along z through the ball's centre, from z =
/// `from` to `to`, holds, and what it takes of the ball: π b² (`to` −
/// `from`), and the ball's slices between, each the disc of the shaft or the
/// ball's own where that is the smaller — the shaft's within a of the
/// equator, a = √(r² − b²), the ball's π (r² − z²) beyond. #1109's.
fn shaft_and_its_share_of_the_ball(radius: f64, from: f64, to: f64) -> [f64; 2] {
    let reach = (RADIUS * RADIUS - radius * radius).max(0.0).sqrt();
    let round = |low: f64, high: f64| {
        PI * (RADIUS * RADIUS * (high - low) - (high.powi(3) - low.powi(3)) / 3.0)
    };
    let below = |height: f64| {
        let height = height.clamp(-RADIUS, RADIUS);
        round(-RADIUS, height.min(-reach))
            + PI * radius * radius * (height.clamp(-reach, reach) + reach)
            + round(reach, height.max(reach))
    };
    [PI * radius * radius * (to - from), below(to) - below(from)]
}

/// Why `body` is not sound, if it is not: not exact, or its triangles open
/// or crossing. #1109's.
fn unsound(body: &Body) -> Option<String> {
    if !body.is_exact() {
        return Some("not exact".to_string());
    }
    let triangles = body.triangles();
    if let Err(open) = closed(&triangles) {
        return Some(format!("its triangles open, {open:?}"));
    }
    if let Err(crossing) = uncrossed(&triangles) {
        return Some(format!("its triangles crossing, {crossing:?}"));
    }
    None
}

/// What the cut of the ball by each shaft is called in a failure.
fn named(about: &str, radius: f64, from: f64, to: f64) -> String {
    format!(
        "the ball of {RADIUS} turned {about} less a shaft along z through its centre of radius \
         {radius} from z = {from} to {to}"
    )
}

/// The ball about z and the ball turned at a slant, each less each of
/// [`shafts`]: every cut built, exact, its triangles closed and uncrossed,
/// holding within a billionth of the ball and the shaft what the arithmetic
/// leaves with the shaft as drawn or laid onto the touch, and made, drawing
/// and all, within [`QUICK`]. Every cut that is not is named, with each way
/// it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_ending_inside_the_band_is_built_exact_closed_uncrossed_and_of_the_arithmetic_s_volume_each_cut_in_under_a_second()
 {
    let mut wrong = Vec::new();
    for (about, axis) in balls() {
        let ball = ball_about(axis);
        for (radius, from, to) in shafts() {
            let what = named(about, radius, from, to);
            let shaft = shaft_along_z(&ball, radius, from, to);
            let started = Instant::now();
            let built = ball.difference(&shaft);
            let took = started.elapsed();
            if took > QUICK {
                wrong.push(format!("{what}: cut in {took:?}, past {QUICK:?}"));
            }
            let body = match built {
                Err(declined) => {
                    wrong.push(format!("{what}: declined, {declined:?}"));
                    continue;
                }
                Ok(body) => body,
            };
            if let Some(why) = unsound(&body) {
                wrong.push(format!("{what}: {why}"));
            }
            let [held, drawn] = shaft_and_its_share_of_the_ball(radius, from, to);
            let [_, laid] = shaft_and_its_share_of_the_ball(RADIUS, from, to);
            let [drawn, laid] = [BALL - drawn, BALL - laid];
            if [drawn, laid]
                .iter()
                .all(|volume| (body.volume() - volume).abs() > EXACT * (BALL + held))
            {
                wrong.push(format!(
                    "{what}: holds {}, where the arithmetic leaves {drawn} as drawn or {laid} \
                     laid onto the touch",
                    body.volume()
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft a few tens of tolerances under its radius, ending inside the band, \
         is built exact, closed, uncrossed and of the arithmetic's volume, each cut in under a \
         second, whatever axis the ball was turned about; not so:\n{}",
        wrong.join("\n")
    );
}

/// How far the triangles of an exact body may stand from its surfaces, as a
/// share of its reach: `body/drawn.rs`'s `DRAWN`, which no public constant
/// gives.
const DRAWN: f64 = 2e-4;

/// How many of the drawing's tolerances a triangle drawn on a curved face
/// may stand off that face's surface, at its centre or the middle of a side:
/// #1138's. The drawing holds its chords to the tolerance, not the middles of
/// its triangles, and the ball turned at a slant, alone, is drawn some 1.4
/// of it off there.
const SAG: f64 = 1.5;

/// How many of the drawing's tolerances, spread over every triangle's area,
/// the matter the triangles enclose may stand off the matter the body holds:
/// one, as though every triangle stood a whole tolerance off its surface on
/// the same side. #1138's.
const SPREAD: f64 = 1.0;

/// Closer than this to a surface, a corner of a triangle stands on it: a
/// two-thousandth of the drawing's tolerance at a reach of 10, and a
/// thousand times the kernel's own. #1138's.
const ON: f64 = 1e-6;

/// How far the triangles of `body` may stand from its surfaces: [`DRAWN`] of
/// the reach its bounds stand at, as [`Scale`] reads a reach.
fn tolerance(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("a body holding matter has bounds");
    DRAWN * Scale::of(low.abs().max(high.abs()).max_element()).reach()
}

/// Where `body`'s drawing stands further from its surfaces than [`SAG`] of
/// the drawing's tolerance allows, or encloses further from what it holds
/// than [`SPREAD`] allows. Each curved face is read as drawn on the sphere
/// of the ball when every corner of its triangles stands on that sphere, and
/// as drawn on a wall about z when every corner stands as far from z as the
/// furthest does; a curved face drawn on neither is named. #1138's, but that
/// a ball less a shaft is never empty, and a body drawn with nothing is
/// named.
fn drawn_off(body: &Body, what: &str) -> Vec<String> {
    if body.is_empty() {
        return vec![format!(
            "{what}: empty, where the ball less the shaft holds matter"
        )];
    }
    let tolerance = tolerance(body);
    let mut wrong = Vec::new();
    for face in (0..body.faces_end()).chain(body.pieces()) {
        if !body.has_face(face) || body.is_flat(face) {
            continue;
        }
        let triangles: Vec<[DVec3; 3]> = body.triangles_of(face).collect();
        let corners = || triangles.iter().flatten();
        let wall = corners()
            .map(|corner| corner.truncate().length())
            .fold(0.0, f64::max);
        let (surface, off): (String, Box<dyn Fn(DVec3) -> f64>) =
            if corners().all(|corner| (corner.length() - RADIUS).abs() < ON) {
                (
                    "the ball's sphere".to_string(),
                    Box::new(|point: DVec3| (point.length() - RADIUS).abs()),
                )
            } else if corners().all(|corner| wall - corner.truncate().length() < ON) {
                (
                    format!("a wall of radius {wall} about z"),
                    Box::new(move |point: DVec3| (point.truncate().length() - wall).abs()),
                )
            } else {
                wrong.push(format!(
                    "{what}: its face {face} is curved and drawn on neither the ball's sphere \
                     nor a wall about z"
                ));
                continue;
            };
        let worst = triangles
            .iter()
            .flat_map(|&[a, b, c]| {
                [
                    (a + b + c) / 3.0,
                    (a + b) / 2.0,
                    (b + c) / 2.0,
                    (c + a) / 2.0,
                ]
            })
            .map(|point| (off(point), point))
            .max_by(|(first, _), (second, _)| first.total_cmp(second));
        if let Some((off, point)) = worst
            && off > SAG * tolerance
        {
            wrong.push(format!(
                "{what}: its face {face}, drawn on {surface}, stands {off:.5} off it at \
                 {point:.4}, {:.2} of the drawing's tolerance {tolerance}",
                off / tolerance
            ));
        }
    }
    let triangles = body.triangles();
    let area: f64 = triangles
        .iter()
        .map(|&[a, b, c]| (b - a).cross(c - a).length() / 2.0)
        .sum();
    let drawn = enclosed(&triangles);
    if (drawn - body.volume()).abs() > SPREAD * tolerance * area {
        wrong.push(format!(
            "{what}: its triangles enclose {drawn:.6} where it holds {:.6}, {:.3} of the \
             drawing's tolerance {tolerance} over their area {area:.2}",
            body.volume(),
            (drawn - body.volume()).abs() / (tolerance * area)
        ));
    }
    wrong
}

/// The cuts of the criterion, each drawn with every triangle of a curved
/// face within [`SAG`] of the drawing's tolerance of its surface, and
/// enclosing what the body holds within [`SPREAD`] of that tolerance over
/// the triangles' area — never the ring between the shaft's wall and the
/// sphere drawn coarser to stand its triangles apart. Every cut that is not
/// is named, with each way it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_ending_inside_the_band_is_drawn_within_the_drawing_s_tolerance_of_its_surfaces()
 {
    let mut wrong = Vec::new();
    for (about, axis) in balls() {
        let ball = ball_about(axis);
        for (radius, from, to) in shafts() {
            let what = named(about, radius, from, to);
            match ball.difference(&shaft_along_z(&ball, radius, from, to)) {
                Err(declined) => wrong.push(format!("{what}: declined, {declined:?}")),
                Ok(body) => wrong.extend(drawn_off(&body, &what)),
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft a few tens of tolerances under its radius, ending inside the band, \
         is drawn within the drawing's tolerance of its surfaces whatever axis the ball was \
         turned about; not so:\n{}",
        wrong.join("\n")
    );
}

/// How far inside the band the end plane of a shaft standing a hair inside
/// it stands, from the circle its wall meets the sphere along: close enough
/// that the circle the plane cuts from the sphere stands a few billionths
/// off the shaft's rim, within the kernel's tolerance, and the two are one.
const BARELY: f64 = 1e-7;

/// Each ball, and how far under its radius the shafts stand whose rings the
/// view's drawing draws: a few ten-thousandths, each ring a tenth or two
/// tall. Down to these, and up to a thousandth, the view drew each ring
/// closed and uncrossed on #1109's branch.
fn rings_drawn() -> [(&'static str, DVec3, &'static [f64]); 2] {
    let [(about_z, z), (at_a_slant, slant)] = balls();
    [
        (about_z, z, &[9e-4, 3e-4]),
        (at_a_slant, slant, &[9e-4, 5e-4]),
    ]
}

/// Where the ring a shaft of `radius` leaves in `body`, between z = `low`
/// and `high`, is not drawn as the view must draw it: the drawing empty,
/// open, crossing, enclosing further from what the body holds than
/// [`SPREAD`] of the drawing's tolerance over the triangles' area allows,
/// or without a triangle over the band on the ball's sphere or on the
/// shaft's wall — every corner on it and between the two heights, its
/// middle strictly between them, so that neither a cap below nor a disc at
/// an end counts.
fn ring_undrawn(body: &Body, radius: f64, low: f64, high: f64, what: &str) -> Vec<String> {
    let triangles = body.triangles();
    if triangles.is_empty() {
        return vec![format!(
            "{what}: drawn with nothing, where it holds {}",
            body.volume()
        )];
    }
    let mut wrong = Vec::new();
    if let Err(open) = closed(&triangles) {
        wrong.push(format!("{what}: its triangles open, {open:?}"));
    }
    if let Err(crossing) = uncrossed(&triangles) {
        wrong.push(format!("{what}: its triangles crossing, {crossing:?}"));
    }
    let tolerance = tolerance(body);
    let area: f64 = triangles
        .iter()
        .map(|&[a, b, c]| (b - a).cross(c - a).length() / 2.0)
        .sum();
    let drawn = enclosed(&triangles);
    if (drawn - body.volume()).abs() > SPREAD * tolerance * area {
        wrong.push(format!(
            "{what}: its triangles enclose {drawn:.6} where it holds {:.6}, {:.3} of the \
             drawing's tolerance {tolerance} over their area {area:.4}",
            body.volume(),
            (drawn - body.volume()).abs() / (tolerance * area)
        ));
    }
    let over = |triangle: &Triangle| {
        let middle = (triangle[0] + triangle[1] + triangle[2]).z / 3.0;
        triangle
            .iter()
            .all(|corner| (low - ON..=high + ON).contains(&corner.z))
            && low + ON < middle
            && middle < high - ON
    };
    let covered = |on: &dyn Fn(DVec3) -> bool| {
        triangles
            .iter()
            .any(|triangle| over(triangle) && triangle.iter().all(|&corner| on(corner)))
    };
    let on_the_sphere = |corner: DVec3| (corner.length() - RADIUS).abs() < ON;
    let on_the_wall = |corner: DVec3| (corner.truncate().length() - radius).abs() < ON;
    for (surface, covered) in [
        ("the ball's sphere", covered(&on_the_sphere)),
        ("the shaft's wall", covered(&on_the_wall)),
    ] {
        if !covered {
            wrong.push(format!(
                "{what}: no triangle drawn on {surface} over the band from z = {low} to {high}"
            ));
        }
    }
    wrong
}

/// The ball about z and the ball turned at a slant, each less a shaft a
/// few ten-thousandths under its radius, through it from z = −10 to 10, or
/// from the plane [`BARELY`] inside the band up to z = 10: the ring between
/// the shaft's wall and the sphere, from where the two meet or the end plane
/// stands up to where they meet, is drawn by the view, closed, uncrossed,
/// enclosing what the body holds within the drawing's tolerance over the
/// triangles' area, with triangles on the sphere and on the wall over the
/// band. Every cut that is not is named, with each way it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_a_few_ten_thousandths_under_its_radius_through_it_or_ending_a_hair_inside_the_band_still_has_its_ring_drawn()
 {
    let mut wrong = Vec::new();
    for (about, axis, unders) in rings_drawn() {
        let ball = ball_about(axis);
        for &under in unders {
            let radius = RADIUS - under;
            let reach = (RADIUS * RADIUS - radius * radius).sqrt();
            for (from, to) in [(-10.0, 10.0), (-(reach - BARELY), 10.0)] {
                let what = named(about, radius, from, to);
                match ball.difference(&shaft_along_z(&ball, radius, from, to)) {
                    Err(declined) => wrong.push(format!("{what}: declined, {declined:?}")),
                    Ok(body) => wrong.extend(ring_undrawn(
                        &body,
                        radius,
                        from.max(-reach),
                        to.min(reach),
                        &what,
                    )),
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft a few ten-thousandths under its radius, through it or ending a \
         hair inside the band, still has its ring drawn whatever axis the ball was turned \
         about; not so:\n{}",
        wrong.join("\n")
    );
}

/// The levels of an STL export, coarse, normal and fine: the gaps, in
/// millimetres, `larissa_app`'s `export.rs` asks each for.
const LEVELS: [f64; 3] = [0.1, 0.02, 0.005];

/// How far under the ball's radius each shaft through it stands whose ring
/// is written to STL, and the levels of [`LEVELS`] it is written at: every
/// one about as fine as the ring is thin, or finer. The coarse level's gap
/// is a tenth over the ring a shaft 9e-2 under leaves, and five times the
/// ring of one 2e-2 under, which it drew crossed on #1109's branch: that
/// one is left out.
const WRITTEN: [(f64, &[f64]); 2] = [(9e-2, &LEVELS), (2e-2, &[LEVELS[1], LEVELS[2]])];

/// The triangles a binary STL holds, read from its bytes alone as a slicer
/// reads them. `a_part_written_to_stl.rs`'s, which holds the normals too.
fn read(bytes: &[u8]) -> Vec<Triangle> {
    assert!(
        bytes.len() >= 84,
        "a binary STL opens on 84 bytes, this one has {}",
        bytes.len()
    );
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(
        bytes.len(),
        84 + 50 * count,
        "{count} triangles take {} bytes",
        84 + 50 * count
    );
    let number = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let vector = |at: usize| Vec3::new(number(at), number(at + 4), number(at + 8)).as_dvec3();
    (0..count)
        .map(|index| {
            let at = 84 + 50 * index;
            [vector(at + 12), vector(at + 24), vector(at + 36)]
        })
        .collect()
}

/// The ball about z and the ball turned at a slant, each less a shaft
/// through it from z = −10 to 10 a few hundredths under its radius, so that
/// the ring it leaves is no thicker than the coarse level's gap, or the
/// normal one's: written to STL at each level [`WRITTEN`] names for it, a
/// millimetre a unit, and read back not empty, closed and uncrossed. Every
/// export that is not is named, with each way it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_a_few_hundredths_under_its_radius_through_it_is_written_to_stl_not_empty_closed_and_uncrossed_at_every_level_about_as_fine_as_its_ring_or_finer()
 {
    let mut wrong = Vec::new();
    for (about, axis) in balls() {
        let ball = ball_about(axis);
        for (under, levels) in WRITTEN {
            let radius = RADIUS - under;
            let what = named(about, radius, -10.0, 10.0);
            let body = match ball.difference(&shaft_along_z(&ball, radius, -10.0, 10.0)) {
                Err(declined) => {
                    wrong.push(format!("{what}: declined, {declined:?}"));
                    continue;
                }
                Ok(body) => body,
            };
            for &gap in levels {
                let triangles = match stl::of(&body, gap, 1.0) {
                    Err(uncovered) => {
                        wrong.push(format!("{what}, at {gap} mm: not written, {uncovered:?}"));
                        continue;
                    }
                    Ok(bytes) => read(&bytes),
                };
                if triangles.is_empty() {
                    wrong.push(format!("{what}, at {gap} mm: written with nothing"));
                    continue;
                }
                if let Err(open) = closed(&triangles) {
                    wrong.push(format!("{what}, at {gap} mm: its triangles open, {open:?}"));
                }
                if let Err(crossing) = uncrossed(&triangles) {
                    wrong.push(format!(
                        "{what}, at {gap} mm: its triangles crossing, {crossing:?}"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft a few hundredths under its radius, through it, is written to STL \
         not empty, closed and uncrossed at every level about as fine as its ring or finer, \
         whatever axis the ball was turned about; not so:\n{}",
        wrong.join("\n")
    );
}

/// The ball about z and the ball turned at a slant, each less a shaft
/// through it from z = −10 to 10, [`UNDER`] of the tolerance at its reach of
/// 10 under the ball's radius: the ring it leaves, a few ten-millionths
/// thick, is built, exact, and drawn closed and uncrossed — or not drawn at
/// all, which is closed and uncrossed too — in under [`QUICK`], the cut
/// timed as the criterion's are. Every cut that is not is named, with each
/// way it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_forty_tolerances_under_its_radius_through_it_is_drawn_closed_and_uncrossed_in_under_a_second()
 {
    let mut wrong = Vec::new();
    let radius = RADIUS - UNDER * Scale::of(10.0).eps();
    for (about, axis) in balls() {
        let ball = ball_about(axis);
        let what = named(about, radius, -10.0, 10.0);
        let shaft = shaft_along_z(&ball, radius, -10.0, 10.0);
        let started = Instant::now();
        let built = ball.difference(&shaft);
        let took = started.elapsed();
        if took > QUICK {
            wrong.push(format!("{what}: cut in {took:?}, past {QUICK:?}"));
        }
        match built {
            Err(declined) => wrong.push(format!("{what}: declined, {declined:?}")),
            Ok(body) => {
                if let Some(why) = unsound(&body) {
                    wrong.push(format!("{what}: {why}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft forty tolerances under its radius, through it, is drawn closed \
         and uncrossed in under a second whatever axis the ball was turned about; not so:\n{}",
        wrong.join("\n")
    );
}

/// How far each shaft reaching far past the ball stands out either way
/// along z, and how far under the ball's radius it stands: a thousand or ten
/// thousand times the ball's radius, so that the ball it cuts keeps that
/// reach as its scale (#824), the ring it leaves a few hundred of the
/// kernel's tolerances thick at that reach, and a quarter or three quarters
/// tall, which the view, at its tolerance of a thousandth at the ball's own
/// reach, drew closed and uncrossed on #1109's branch.
const FAR: [(f64, f64); 3] = [(5000.0, 1.5e-3), (50_000.0, 5e-3), (50_000.0, 1.5e-2)];

/// The ball about z and the ball turned at a slant, each less each shaft of
/// [`FAR`], through it from one end to the other, or from the plane
/// [`BARELY`] inside the band out to its far end: the ring between the
/// shaft's wall and the sphere is drawn by the view as
/// `a_ball_turned_about_z_or_at_a_slant_less_a_shaft_a_few_ten_thousandths_under_its_radius_through_it_or_ending_a_hair_inside_the_band_still_has_its_ring_drawn`
/// reads it, closed, uncrossed, enclosing what the body holds within the
/// drawing's tolerance over the triangles' area, with triangles on the
/// sphere and on the wall over the band. Every cut that is not is named,
/// with each way it is not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_reaching_a_thousand_or_ten_thousand_times_further_than_it_still_has_its_ring_drawn()
 {
    let mut wrong = Vec::new();
    for (about, axis) in balls() {
        let ball = ball_about(axis);
        for (far, under) in FAR {
            let radius = RADIUS - under;
            let reach = (RADIUS * RADIUS - radius * radius).sqrt();
            for (from, to) in [(-far, far), (-(reach - BARELY), far)] {
                let what = named(about, radius, from, to);
                match ball.difference(&shaft_along_z(&ball, radius, from, to)) {
                    Err(declined) => wrong.push(format!("{what}: declined, {declined:?}")),
                    Ok(body) => wrong.extend(ring_undrawn(
                        &body,
                        radius,
                        from.max(-reach),
                        to.min(reach),
                        &what,
                    )),
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft reaching a thousand or ten thousand times further than it, \
         through it or ending a hair inside the band, still has its ring drawn whatever axis \
         the ball was turned about; not so:\n{}",
        wrong.join("\n")
    );
}

/// How far each shaft [`UNDER`] of the cut's tolerances under the ball's
/// radius stands out either way along z: twenty and forty times that
/// radius. The cut keeps the shaft's reach as its scale (#824), and the
/// tolerances are counted at it: a ring of 4e-6 and 8e-6, ten and twenty
/// times as thick as the ring the criterion's shafts leave.
const LONG: [f64; 2] = [100.0, 200.0];

/// Why `body`, the ball less a shaft of `radius` from z = `from` to `to`,
/// does not hold what the arithmetic leaves, if it does not: within a
/// billionth of the ball and the shaft, with the shaft as drawn or laid onto
/// the touch, as the criterion reads it.
fn off_the_arithmetic(body: &Body, radius: f64, from: f64, to: f64) -> Option<String> {
    let [held, drawn] = shaft_and_its_share_of_the_ball(radius, from, to);
    let [_, laid] = shaft_and_its_share_of_the_ball(RADIUS, from, to);
    let [drawn, laid] = [BALL - drawn, BALL - laid];
    [drawn, laid]
        .iter()
        .all(|volume| (body.volume() - volume).abs() > EXACT * (BALL + held))
        .then(|| {
            format!(
                "holds {}, where the arithmetic leaves {drawn} as drawn or {laid} laid onto the \
                 touch",
                body.volume()
            )
        })
}

/// The ball about z and the ball turned at a slant, each less a shaft along
/// z through its centre [`UNDER`] of the tolerance at the reach of each of
/// [`LONG`] under the ball's radius, through it from one end to the other or
/// from the plane [`INSIDE`] inside the band out to its far end: every cut
/// built, exact, its triangles closed and uncrossed — none at all allowed —
/// holding what the arithmetic leaves, and made within [`QUICK`], as the
/// criterion's cuts are. Every cut that is not is named, with each way it is
/// not.
#[test]
fn a_ball_turned_about_z_or_at_a_slant_less_a_shaft_reaching_twenty_or_forty_times_its_radius_forty_of_the_cut_s_tolerances_under_it_through_it_or_ending_inside_the_band_is_built_exact_closed_uncrossed_and_of_the_arithmetic_s_volume_each_cut_in_under_a_second()
 {
    let mut wrong = Vec::new();
    let balls = balls().map(|(about, axis)| (about, ball_about(axis)));
    for far in LONG {
        let radius = RADIUS - UNDER * Scale::of(far).eps();
        let reach = (RADIUS * RADIUS - radius * radius).sqrt();
        for (about, ball) in &balls {
            for (from, to) in [(-far, far), (-(reach - INSIDE), far)] {
                let what = named(about, radius, from, to);
                let shaft = shaft_along_z(ball, radius, from, to);
                let started = Instant::now();
                let built = ball.difference(&shaft);
                let took = started.elapsed();
                if took > QUICK {
                    wrong.push(format!("{what}: cut in {took:?}, past {QUICK:?}"));
                }
                let body = match built {
                    Err(declined) => {
                        wrong.push(format!("{what}: declined, {declined:?}"));
                        continue;
                    }
                    Ok(body) => body,
                };
                if let Some(why) = unsound(&body) {
                    wrong.push(format!("{what}: {why}"));
                }
                if let Some(why) = off_the_arithmetic(&body, radius, from, to) {
                    wrong.push(format!("{what}: {why}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ball less a shaft reaching twenty or forty times its radius, forty of the cut's \
         tolerances under it, through it or ending inside the band, is built exact, closed, \
         uncrossed and of the arithmetic's volume, each cut in under a second, whatever axis the \
         ball was turned about; not so:\n{}",
        wrong.join("\n")
    );
}
