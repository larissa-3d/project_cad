//! A ring or a ball whose own chart is cut, or has its pole, where an edge of
//! its face runs opens from STEP as the solid its file describes; and a solid
//! read at another volume than the one it is drawn at is declined, never
//! handed over.
//!
//! A file says where a ring's axis and a ball's axis run and nothing of where
//! their charts are cut. A ring is cut round its inner equator, which is the
//! edge a rounded hole leaves the bore along, and where the corners of the rim
//! of a bent rod may stand; a ball written about an axis lying in its own flat
//! has both poles on the rim of that flat. Read as they stand, such faces were
//! declined, or measured as another face of the same surface: the solid was
//! drawn right and said to be exact, at half its volume or at twice.
//!
//! Every part is written by hand, `step_reader/hand_written.rs`, or by our own
//! export, its volume worked out from its shape.
//!
//! Closes #1209 — the parts themselves and what else was found on them are
//! transcribed in
//! `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`;
//! this is what a ring was declined or read wrong by, seen first on CTC-04,
//! FTC-06, FTC-08, STC-06 and STC-08, and a ball, seen first on FTC-06.
//! - found on the way: a solid read at another volume than its own is worse
//!   than one declined, and is never handed over — here on the solids that
//!   were, each now read at its volume or declined —
//!   `a_solid_with_an_edge_on_the_cut_of_a_chart_is_read_at_its_volume_or_declined`;
//!   the check itself, which compares the volume of a body with that of its
//!   drawing and which no file known would trip once the two causes below are
//!   gone, is held in `src/step/tests.rs`
//! - found on the way, on every rounded hole: a ring bounded by its own inner
//!   equator is read, its centre an ulp above or below the height its edges
//!   stand at —
//!   `a_slab_whose_bore_has_a_rounded_rim_reads_exact_with_its_ring_an_ulp_off`,
//!   and in a quarter, its axis leaning by a rounding —
//!   `a_quarter_of_a_bore_with_a_rounded_rim_reads_exact_its_ring_leaning_a_rounding`;
//!   and the body read can then be cut through that round —
//!   `a_bore_with_a_rounded_rim_is_halved_and_lowered_through_its_round`
//! - found beside it: a ring bounded by two rims across it, a corner of either
//!   on the inner equator —
//!   `a_rod_bent_once_or_twice_reads_exact_wherever_the_corners_of_its_rims_stand`;
//!   and the rod can then be cut across its bend, and along it through both
//!   equators — `a_bent_rod_is_halved_across_its_bend_and_along_it`. Read of
//!   rods lying square to the file's axes or turned about the ring's own: one
//!   leaning any other way is declined as a face that cannot be drawn,
//!   wherever the corners of its rims stand, and is held above to that or to
//!   its volume
//! - found by a review: half a ball whose rim is two half circles joined at its
//!   poles, a pole on the circle or a ten-thousandth of a millimetre off it, is
//!   read exact and at its volume —
//!   `half_a_ball_whose_rim_is_two_arcs_joined_at_its_poles_reads_exact_a_pole_on_its_circle_or_off_it`
//! - found on the way, on the round ends of pins and slots: a ball whose flat,
//!   or whose rim, runs through the poles of its own axis is read —
//!   `half_a_ball_reads_exact_whichever_way_the_axis_of_its_sphere_runs`,
//!   `a_pin_under_half_a_ball_reads_exact_whichever_way_the_axis_of_its_sphere_runs`;
//!   and the body read can then be cut through that ball, across the rim and
//!   at the poles —
//!   `half_a_ball_is_halved_and_bored_whichever_way_the_axis_of_its_sphere_runs`,
//!   `a_pin_under_half_a_ball_is_halved_and_bored_whichever_way_the_axis_of_its_sphere_runs`

mod step_reader;

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use glam::{DAffine3, DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step;
use larissa_solid::{Body, Declined, Loop};
use step::Unread;
use step_reader::hand_written::{
    Past, a_bent_rod, a_pin_under_half_a_ball, a_quarter_of_a_rounded_bore, half_a_ball,
    half_a_ball_in_two_arcs_joined_at_its_poles,
};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The height the rim of a rounded bore leaves its wall at, and the round.
const RIM: f64 = 9.2;
const ROUND: f64 = 0.8;

/// `RIM`, and the numbers next below it and above it.
const RIM_AND_AN_ULP_OFF: [f64; 3] = [RIM, 9.199999999999998, 9.200000000000002];

/// How far the axis of a round leans: not at all, or by a rounding.
const LEANS: [f64; 3] = [0.0, 2e-16, -2e-16];

/// Half a ball of radius 5, and a pin of that radius 10 high under it.
const HALF_BALL: f64 = 250.0 * PI / 3.0;
const PIN: f64 = 250.0 * PI + HALF_BALL;

/// Half a ball of radius 9.
const HALF_BALL_OF_NINE: f64 = 486.0 * PI;

/// What a bore of radius 2 through the centre of a ball of radius 5 takes out
/// of either half of it.
fn bored_out_of_half_a_ball() -> f64 {
    TAU / 3.0 * (125.0 - 21f64.powf(1.5))
}

/// How much is missing within a bore of radius 3 whose rim is rounded at 0.8
/// from 9.2 up, from the ground to `above` that rim: there it is open to
/// 3.8 - sqrt(0.8² - s²) at a height s.
fn open_up_to(above: f64) -> f64 {
    let across = 3.0 + ROUND;
    let under_the_round = (above * (ROUND * ROUND - above * above).sqrt()
        + ROUND * ROUND * (above / ROUND).asin())
        / 2.0;
    let round = (across * across + ROUND * ROUND) * above
        - 2.0 * across * under_the_round
        - above.powi(3) / 3.0;
    PI * (9.0 * RIM + round)
}

/// The volume of [`a_bent_rod`]: its discs, 25 PI, carried along its axis.
fn bent_rod(past: Past) -> f64 {
    let (disc, bend) = (25.0 * PI, 4.0 * PI);
    match past {
        Past::Straight => disc * (10.0 + bend + 10.0),
        Past::Bent => disc * (10.0 + bend + bend),
    }
}

/// How a rod may stand with the axis of its first ring along the file's own:
/// as it is drawn, moved, and turned about that axis.
fn upright() -> [(&'static str, DAffine3); 3] {
    [
        ("as drawn", DAffine3::IDENTITY),
        (
            "moved",
            DAffine3::from_translation(DVec3::new(31.0, -57.0, 83.0)),
        ),
        ("turned about its ring", DAffine3::from_rotation_z(0.9)),
    ]
}

/// The ways in the plane of `u` and `v`, every fifteen degrees.
fn all_round(u: DVec3, v: DVec3) -> impl Iterator<Item = DVec3> {
    (0..24).map(move |step| {
        let (sin, cos) = (f64::from(step) * TAU / 24.0).sin_cos();
        u * cos + v * sin
    })
}

fn raised(outline: Contour, holes: Vec<Contour>, frame: Frame, travel: DVec3) -> Body {
    let profile = Profile {
        exact: Some((outline, holes)),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, travel)
        .expect("the outline is raised")
}

/// Everything a part holds past the plane through `at` square to `away`.
fn past_the_plane(at: DVec3, away: DVec3) -> Body {
    let u = away.any_orthonormal_vector();
    let frame = Frame {
        origin: at,
        u,
        v: away.cross(u),
    };
    let side = Contour::rectangle(DVec2::splat(-60.0), DVec2::splat(60.0));
    raised(side, Vec::new(), frame, away * 60.0)
}

/// A bore of radius 2 along `u` by `v`, through the origin and all within 20
/// of it.
fn bore((u, v): (DVec3, DVec3)) -> Body {
    let outline = Contour {
        corners: vec![DVec2::X * 2.0],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let along = u.cross(v);
    let frame = Frame {
        origin: along * -20.0,
        u,
        v,
    };
    raised(outline, Vec::new(), frame, along * 40.0)
}

/// A slab of 20 by 20 by 10 bored through its middle at radius 3, the top rim
/// of the bore rounded, exported by us.
fn a_slab_with_a_rounded_bore() -> String {
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let hole = Contour::circle(DVec2::splat(10.0), 3.0);
    let side = Contour::rectangle(DVec2::ZERO, DVec2::splat(20.0));
    let slab = raised(side, vec![hole], ground, DVec3::Z * 10.0);
    let rim = (slab.edge_names().into_iter())
        .find(|edge| {
            let round = |long: f64| (long - 6.0 * PI).abs() < 1e-6;
            slab.length_of(edge).is_some_and(round)
                && slab.middle_of(edge).is_some_and(|middle| middle.z > 9.0)
        })
        .expect("the bore has a rim at the top");
    let rounded = slab.fillet(&rim, ROUND).expect("the rim is rounded").body;
    step::of(&rounded, 1.0).expect("a body of ours is written")
}

/// `text` with its one ring placed anew, about the same axis at `center`.
fn with_its_ring_at(text: &str, center: DVec3) -> String {
    let after = |text: &str, start: &str| -> String {
        let (_, rest) = text.split_once(start).expect("the file holds a ring");
        rest.to_owned()
    };
    let ring = "=TOROIDAL_SURFACE('',#";
    let rest = after(text, ring);
    let (seat, _) = rest.split_once(',').expect("the ring is placed");
    let rest = after(text, &format!("\n#{seat}=AXIS2_PLACEMENT_3D("));
    let (placed, _) = rest.split_once(");").expect("the placement closes");
    let ways: Vec<&str> = placed.split(',').skip(2).collect();
    let (before, end) = text.rsplit_once("ENDSEC;").expect("the data closes");
    let DVec3 { x, y, z } = center;
    format!(
        "{before}#900001=CARTESIAN_POINT('',({x:?},{y:?},{z:?}));\n\
         #900002=AXIS2_PLACEMENT_3D('',#900001,{});\nENDSEC;{end}",
        ways.join(",")
    )
    .replace(&format!("{ring}{seat},"), &format!("{ring}900002,"))
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

fn is_sound(what: &str, body: &Body, expected_faces: usize, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    assert_eq!(faces(body), expected_faces, "{what}: its faces");
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

fn alone(what: &str, text: &str) -> Body {
    let read = step::read(text, 1.0);
    let mut bodies = read.unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// Holds that `body` less `tool` is sound, of `faces` faces and `volume`.
fn is_cut(what: &str, body: &Body, tool: &Body, faces: usize, volume: f64) {
    let cut = body
        .difference(tool)
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
    is_sound(what, &cut, faces, volume);
}

/// What is wrong with how `text` is read: a volume that is not its own, or no
/// reason given for declining it.
fn read_wrong(what: &str, text: &str, volume: f64) -> Option<String> {
    match step::read(text, 1.0) {
        Ok(bodies) => {
            let read: f64 = bodies.iter().map(Body::volume).sum();
            ((read - volume).abs() > WITHIN * volume)
                .then(|| format!("{what}: read at {read} mm³ instead of {volume}"))
        }
        Err(unread @ (Unread::Malformed { .. } | Unread::Declined(Declined::Panicked))) => {
            Some(format!("{what}: a sound file declined as {unread:?}"))
        }
        Err(_) => None,
    }
}

#[test]
fn a_solid_with_an_edge_on_the_cut_of_a_chart_is_read_at_its_volume_or_declined() {
    let leaning = DAffine3::from_rotation_translation(
        DQuat::from_axis_angle(DVec3::new(1.0, 2.0, 3.0).normalize(), 0.9),
        DVec3::new(31.0, -57.0, 83.0),
    );
    let [as_drawn, moved, _] = upright();
    let stands = [as_drawn, moved, ("leaning", leaning)];
    let mut wrong = Vec::new();

    for past in [Past::Straight, Past::Bent] {
        for arcs in [1, 2, 4] {
            for (stood, stand) in stands {
                let what = format!("a rod bent, then {past:?}, its rims in {arcs} arcs, {stood}");
                wrong.extend(read_wrong(
                    &what,
                    &a_bent_rod(past, arcs, stand),
                    bent_rod(past),
                ));
            }
        }
    }
    for lean in LEANS {
        let what = format!("a quarter of a rounded bore, its ring leaning {lean}");
        let volume = 160.0 * PI - open_up_to(ROUND) / 4.0;
        wrong.extend(read_wrong(
            &what,
            &a_quarter_of_a_rounded_bore(lean),
            volume,
        ));
    }
    for axis in all_round(DVec3::X, DVec3::Z) {
        let what = format!("half a ball written about {axis}");
        wrong.extend(read_wrong(&what, &half_a_ball(axis), HALF_BALL));
    }
    for axis in all_round(DVec3::X, DVec3::Y) {
        let what = format!("a pin under half a ball written about {axis}");
        wrong.extend(read_wrong(&what, &a_pin_under_half_a_ball(axis), PIN));
    }

    assert!(
        wrong.is_empty(),
        "{} solids read wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_slab_whose_bore_has_a_rounded_rim_reads_exact_with_its_ring_an_ulp_off() {
    let text = a_slab_with_a_rounded_bore();
    let volume = 4000.0 - open_up_to(ROUND);
    let what = "the slab as we write it";
    is_sound(what, &alone(what, &text), 8, volume);

    for height in RIM_AND_AN_ULP_OFF {
        let what = format!("the slab, its ring centred at {height:?}");

        let read = alone(
            &what,
            &with_its_ring_at(&text, DVec3::new(10.0, 10.0, height)),
        );

        is_sound(&what, &read, 8, volume);
    }
}

#[test]
fn a_quarter_of_a_bore_with_a_rounded_rim_reads_exact_its_ring_leaning_a_rounding() {
    for lean in LEANS {
        let what = format!("the quarter, its ring leaning {lean}");

        let read = alone(&what, &a_quarter_of_a_rounded_bore(lean));

        is_sound(&what, &read, 7, 160.0 * PI - open_up_to(ROUND) / 4.0);
    }
}

#[test]
fn a_bore_with_a_rounded_rim_is_halved_and_lowered_through_its_round() {
    let above = 0.3;
    let lowered = past_the_plane(DVec3::Z * (RIM + above), DVec3::Z);
    let beyond_the_middle = past_the_plane(DVec3::splat(10.0), DVec3::X);
    let slab = a_slab_with_a_rounded_bore();
    for height in RIM_AND_AN_ULP_OFF {
        let what = format!("the slab, its ring centred at {height:?}");
        let ring = DVec3::new(10.0, 10.0, height);
        let read = alone(&what, &with_its_ring_at(&slab, ring));

        let halved = (4000.0 - open_up_to(ROUND)) / 2.0;
        is_cut(
            &format!("{what}, halved"),
            &read,
            &beyond_the_middle,
            9,
            halved,
        );
        let left = 400.0 * (RIM + above) - open_up_to(above);
        is_cut(&format!("{what}, lowered"), &read, &lowered, 8, left);
    }

    let beyond_the_corner = past_the_plane(DVec3::ZERO, DVec3::new(-1.0, 1.0, 0.0).normalize());
    for lean in LEANS {
        let what = format!("the quarter, its ring leaning {lean}");
        let read = alone(&what, &a_quarter_of_a_rounded_bore(lean));

        let halved = (160.0 * PI - open_up_to(ROUND) / 4.0) / 2.0;
        is_cut(
            &format!("{what}, halved"),
            &read,
            &beyond_the_corner,
            7,
            halved,
        );
        let left = 16.0 * PI * (RIM + above) - open_up_to(above) / 4.0;
        is_cut(&format!("{what}, lowered"), &read, &lowered, 7, left);
    }
}

#[test]
fn a_rod_bent_once_or_twice_reads_exact_wherever_the_corners_of_its_rims_stand() {
    for past in [Past::Straight, Past::Bent] {
        for arcs in [1, 2, 4] {
            for (stood, stand) in upright() {
                let what = format!("a rod bent, then {past:?}, its rims in {arcs} arcs, {stood}");

                let read = alone(&what, &a_bent_rod(past, arcs, stand));

                is_sound(&what, &read, 5, bent_rod(past));
            }
        }
    }
}

#[test]
fn a_bent_rod_is_halved_across_its_bend_and_along_it() {
    let half_a_bend = 25.0 * PI * (10.0 + 2.0 * PI);
    let across = past_the_plane(DVec3::ZERO, DVec3::new(-1.0, 1.0, 0.0).normalize());
    let along = past_the_plane(DVec3::ZERO, DVec3::Z);
    for arcs in [1, 2, 4] {
        for past in [Past::Straight, Past::Bent] {
            let what = format!("a rod bent, then {past:?}, its rims in {arcs} arcs, cut across");
            let read = alone(&what, &a_bent_rod(past, arcs, DAffine3::IDENTITY));
            is_cut(&what, &read, &across, 4, half_a_bend);
        }
        let what = format!("a rod bent once, its rims in {arcs} arcs, cut along");
        let read = alone(&what, &a_bent_rod(Past::Straight, arcs, DAffine3::IDENTITY));
        is_cut(&what, &read, &along, 6, bent_rod(Past::Straight) / 2.0);
    }
}

#[test]
fn half_a_ball_reads_exact_whichever_way_the_axis_of_its_sphere_runs() {
    let across_the_flat = [DVec3::Y, DVec3::new(0.0, 0.8, 0.6)];
    for axis in all_round(DVec3::X, DVec3::Z).chain(across_the_flat) {
        let what = format!("half a ball written about {axis}");

        let read = alone(&what, &half_a_ball(axis));

        is_sound(&what, &read, 2, HALF_BALL);
    }
}

#[test]
fn half_a_ball_whose_rim_is_two_arcs_joined_at_its_poles_reads_exact_a_pole_on_its_circle_or_off_it()
 {
    for off in [0.0, 1e-4] {
        let what = format!("half a ball in two arcs, a pole {off:e} off its circle");

        let read = alone(&what, &half_a_ball_in_two_arcs_joined_at_its_poles(off));

        is_sound(&what, &read, 2, HALF_BALL_OF_NINE);
    }
}

#[test]
fn half_a_ball_is_halved_and_bored_whichever_way_the_axis_of_its_sphere_runs() {
    let bored = HALF_BALL - bored_out_of_half_a_ball();
    let cuts = [
        (
            "halved across X",
            past_the_plane(DVec3::ZERO, DVec3::X),
            3,
            HALF_BALL / 2.0,
        ),
        (
            "halved across Z",
            past_the_plane(DVec3::ZERO, DVec3::Z),
            3,
            HALF_BALL / 2.0,
        ),
        (
            "bored through its flat",
            bore((DVec3::Z, DVec3::X)),
            3,
            bored,
        ),
        (
            "bored along its flat, out through the rim",
            bore((DVec3::X, DVec3::Y)),
            4,
            bored,
        ),
    ];
    let slant = FRAC_1_SQRT_2;
    for axis in [
        DVec3::Y,
        DVec3::Z,
        DVec3::X,
        DVec3::new(slant, 0.0, slant),
        DVec3::new(0.6, 0.0, 0.8),
    ] {
        let read = alone("half a ball", &half_a_ball(axis));
        for (how, tool, faces, volume) in &cuts {
            let what = format!("half a ball written about {axis}, {how}");
            is_cut(&what, &read, tool, *faces, *volume);
        }
    }
}

#[test]
fn a_pin_under_half_a_ball_reads_exact_whichever_way_the_axis_of_its_sphere_runs() {
    let leaning = [DVec3::Z, DVec3::new(0.0, 0.8, 0.6)];
    for axis in all_round(DVec3::X, DVec3::Y).chain(leaning) {
        let what = format!("a pin under half a ball written about {axis}");

        let read = alone(&what, &a_pin_under_half_a_ball(axis));

        is_sound(&what, &read, 3, PIN);
    }
}

#[test]
fn a_pin_under_half_a_ball_is_halved_and_bored_whichever_way_the_axis_of_its_sphere_runs() {
    let slant = DVec3::new(-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0);
    let cuts = [
        (
            "halved aslant",
            past_the_plane(DVec3::ZERO, slant),
            PIN / 2.0,
        ),
        (
            "halved across Y",
            past_the_plane(DVec3::ZERO, DVec3::Y),
            PIN / 2.0,
        ),
        (
            "bored from the ground out through its top",
            bore((DVec3::X, DVec3::Y)),
            PIN - 40.0 * PI - bored_out_of_half_a_ball(),
        ),
    ];
    for axis in [
        DVec3::Z,
        DVec3::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0),
        slant,
        DVec3::new(0.6, 0.8, 0.0),
        DVec3::X,
    ] {
        let read = alone("a pin", &a_pin_under_half_a_ball(axis));
        for (how, tool, volume) in &cuts {
            let what = format!("a pin under half a ball written about {axis}, {how}");
            is_cut(&what, &read, tool, 4, *volume);
        }
    }
}
