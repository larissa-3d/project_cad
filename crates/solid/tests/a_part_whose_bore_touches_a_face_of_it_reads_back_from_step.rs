//! A part whose bore touches one of its faces is read back from the STEP file
//! written of it.
//!
//! Where a wall only touches a face, the solid is pinched along a line, or
//! along a circle, or at a point: four faces meet on one line, and the rims
//! the wall is cut by run from the end of that line back to it, each closed
//! and with one corner. Each part is built by the kernel, written by our own
//! export and read again; it is held to the volume its shape has, and to the
//! faces, the edges and the corners it was built with.
//!
//! Closes #1334.
//! - The half ball above, bored at (1, 2.5) and at (1, 1), is written to STEP
//!   and read back at its volume, exact, closed and uncrossed —
//!   `a_half_ball_whose_bore_touches_its_flat_reads_back_as_it_was_built`, the
//!   half ball turned in one piece or cut from a ball, and bored at (1, 0) too;
//!   and of the issue's table, the bores that do not touch —
//!   `a_half_ball_bored_a_hair_clear_of_its_flat_or_through_it_reads_back_as_it_was_built`
//! - What it does: a part whose bore touches one of its faces is read back from
//!   the STEP file written of it —
//!   `a_wall_touching_another_face_along_a_line_reads_back_as_it_was_built`; and
//!   the parts that touch themselves and were read already —
//!   `a_part_touching_itself_at_a_point_or_along_an_edge_reads_back_as_it_was_built`
//! - What must not break: a file whose body is wrong stays refused —
//!   `a_half_ball_whose_bore_touches_its_flat_stays_refused_once_its_file_is_wrong`
//! - What must not break beside it: the corner a file gives a circle nothing
//!   else reaches says nothing of the solid —
//!   `the_corner_a_file_gives_a_whole_circle_changes_nothing_of_the_part_read`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Declined};
use step_reader::hand_written::{cylinder, half_a_ball};
use step_reader::held::{alone, encloses, instances, is_sound, naming, told};
use step_reader::thin_features::{cuboid, post, raised};
use step_reader::turned_features::{ball, ring, turned_about};
use step_reader::whole_circles::closing_towards;

/// Half a ball of radius 5.
const HALF_BALL: f64 = 250.0 * PI / 3.0;

/// A plate 20 by 16 and 10 thick, and a shaft of radius 10 and 20 long.
const PLATE: f64 = 20.0 * 16.0 * 10.0;
const SHAFT: f64 = 2000.0 * PI;

/// The faces of each kind a body has, its edges and its corners.
type Count = [(&'static str, usize); 7];

/// Whether a file is refused for what it is wrong by.
type Asked<'a> = &'a dyn Fn(&Unread) -> bool;

/// A file, and what the body read from it is to be.
struct Part {
    what: String,
    text: String,
    count: Count,
    volume: f64,
}

/// The file our export writes of what the kernel made.
fn part(what: impl Into<String>, made: Result<Body, Declined>, volume: f64) -> Part {
    let what = what.into();
    let built = made.unwrap_or_else(|declined| panic!("{what}: not built, {declined:?}"));
    encloses(&format!("{what}, as built"), &built, volume);
    Part {
        text: written(&what, &built),
        count: count(&what, &built),
        what,
        volume,
    }
}

/// A file written by hand of a shape the kernel makes too.
fn by_hand(what: &str, text: String, made: &Body, volume: f64) -> Part {
    let what = format!("{what}, written by hand");
    Part {
        count: count(&what, made),
        what,
        text,
        volume,
    }
}

impl Part {
    /// The same part, the corner of each whole circle of its file moved round.
    fn closing_towards(&self, way: DVec3) -> Part {
        Part {
            what: format!("{}, its circles closing towards {way}", self.what),
            text: closing_towards(&self.text, way),
            ..*self
        }
    }
}

fn written(what: &str, body: &Body) -> String {
    let written = step::of(body, 1.0);
    written.unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"))
}

fn count(what: &str, body: &Body) -> Count {
    let text = written(what, body);
    let of = |keyword| instances(&text, keyword).len();
    [
        ("faces", of("ADVANCED_FACE")),
        ("planes", of("PLANE")),
        ("cylinders", of("CYLINDRICAL_SURFACE")),
        ("balls", of("SPHERICAL_SURFACE")),
        ("rings", of("TOROIDAL_SURFACE")),
        ("edges", body.edge_names().len()),
        ("corners", body.vertex_names().len()),
    ]
}

fn plate() -> Body {
    cuboid([0.0; 3], [20.0, 16.0, 10.0])
}

fn shaft() -> Body {
    post([0.0; 2], 10.0, 0.0, 20.0)
}

/// The plate bored through upright.
fn plate_bored(at: [f64; 2], radius: f64) -> Result<Body, Declined> {
    plate().difference(&post(at, radius, -1.0, 11.0))
}

/// Where two level rims cross, from the middle of the second, the first's
/// standing `apart` before it along x.
fn where_rims_cross(apart: f64, [first, second]: [f64; 2]) -> DVec3 {
    let along = (apart * apart + first * first - second * second) / (2.0 * apart);
    DVec3::new(along - apart, (first * first - along * along).sqrt(), 0.0)
}

/// A rod along x about the line at `at`, its y and its z.
fn level_rod(at: [f64; 2], radius: f64, from: f64, to: f64) -> Body {
    let across = Frame {
        origin: DVec3::X * from,
        u: DVec3::Y,
        v: DVec3::Z,
    };
    raised(Contour::circle(DVec2::from(at), radius), across, to - from)
}

/// The half of the ball of radius 5 about the origin that stands along +Y,
/// its rim one circle.
fn half_ball_turned() -> Body {
    let quarter = Contour {
        corners: vec![DVec2::ZERO, DVec2::X * 5.0, DVec2::Y * 5.0],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: FRAC_PI_2,
            },
            Run::Straight,
        ],
    };
    let about_y = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: DVec3::Y,
    };
    turned_about(about_y, quarter, &[])
}

/// The same half ball, its rim two arcs joined at the poles of the ball.
fn half_ball_cut() -> Body {
    let below = cuboid([-9.0; 3], [9.0, 0.0, 9.0]);
    let half = ball(DVec3::ZERO, 5.0).difference(&below);
    half.expect("the ball is cut in half")
}

/// The half ball, built each way, bored by radius 1 along x at each `[y, z]`.
fn half_balls_bored(places: &[[f64; 2]]) -> Vec<Part> {
    [("turned", half_ball_turned()), ("cut", half_ball_cut())]
        .iter()
        .flat_map(|(how, half)| {
            places.iter().map(move |&at| {
                part(
                    format!("the half ball {how}, bored at {at:?}"),
                    half.difference(&level_rod(at, 1.0, -8.0, 8.0)),
                    HALF_BALL - bored_out_of_the_half_ball(at),
                )
            })
        })
        .collect()
}

/// What that bore takes out of the half ball, whose flat it stands clear of or
/// opens: over its width, y = `at[0]` - cos t, the integral of
/// 2 sqrt(25 - y² - z²) up its height, which is
/// z sqrt(k² - z²) + k² asin(z / k) where k² = 25 - y².
fn bored_out_of_the_half_ball([y, z]: [f64; 2]) -> f64 {
    let up_to = |k_squared: f64, z: f64| {
        z * (k_squared - z * z).sqrt() + k_squared * (z / k_squared.sqrt()).asin()
    };
    let steps = 4096;
    let from = y.min(1.0).acos();
    let step = (PI - from) / f64::from(steps);
    let slices = (0..=steps).map(|rank| {
        let (sin, cos) = (from + step * f64::from(rank)).sin_cos();
        let k_squared = 25.0 - (y - cos).powi(2);
        let weight = match rank {
            _ if rank == 0 || rank == steps => 1.0,
            _ if rank % 2 == 1 => 4.0,
            _ => 2.0,
        };
        weight * sin * (up_to(k_squared, z + sin) - up_to(k_squared, z - sin))
    });
    slices.sum::<f64>() * step / 3.0
}

fn each_reads_back(parts: &[Part]) {
    let refused: Vec<String> = (parts.iter())
        .map(|part| (part, step::read(&part.text, 1.0)))
        .filter(|(_, read)| read.is_err())
        .map(|(part, read)| format!("{}: {}", part.what, told(&read)))
        .collect();
    assert!(
        refused.is_empty(),
        "{} of {} parts not read back:\n{}",
        refused.len(),
        parts.len(),
        refused.join("\n")
    );
    for part in parts {
        let what = &part.what;
        let read = alone(what, &part.text);
        is_sound(what, &read, part.count[0].1, part.volume);
        assert_eq!(count(what, &read), part.count, "{what}: what it is made of");
    }
}

/// The line of the file that instance `number` is written on.
fn line_of(text: &str, number: usize) -> &str {
    let opening = format!("#{number}=");
    (text.lines())
        .find(|line| line.starts_with(&opening))
        .unwrap_or_else(|| panic!("no instance is numbered #{number}"))
}

/// The file with `from` written `to` on the line of instance `number`.
fn rewritten(text: &str, number: usize, from: &str, to: &str) -> String {
    let line = line_of(text, number);
    assert_eq!(line.matches(from).count(), 1, "{from} on the line {line}");
    text.replacen(line, &line.replacen(from, to, 1), 1)
}

/// The instances named on the line of instance `number`, in its order.
fn named_by(text: &str, number: usize) -> Vec<usize> {
    let line = line_of(text, number);
    let (_, named) = line.split_once('=').expect("an instance line");
    (named.split('#').skip(1))
        .map(|after| {
            let digits = after.split(|sign: char| !sign.is_ascii_digit()).next();
            let digits = digits.expect("a number follows");
            digits.parse().expect("an instance number")
        })
        .collect()
}

/// The first face of the file on a surface of `keyword`.
fn face_on(text: &str, keyword: &str) -> usize {
    naming(text, "ADVANCED_FACE", "),", instances(text, keyword)[0])
}

/// The one loop of a face, and the first of its oriented edges that runs along
/// a curve of `keyword`.
fn used_by(text: &str, face: usize, keyword: &str) -> (usize, usize) {
    let bound = named_by(text, face)[0];
    let edge_loop = named_by(text, bound)[0];
    let curves = instances(text, keyword);
    let along = named_by(text, edge_loop).into_iter().find(|&oriented| {
        let edge = named_by(text, oriented)[0];
        let curve = named_by(text, edge)[2];
        curves.contains(&curve)
    });
    let along = along.unwrap_or_else(|| panic!("#{face} has no edge along a {keyword}"));
    (edge_loop, along)
}

/// The file with a face, or an oriented edge, taken off the list that
/// instance `number` holds it in.
fn without(text: &str, number: usize, named: usize) -> String {
    let line = line_of(text, number);
    let listed = if line.contains(&format!("#{named},")) {
        format!("#{named},")
    } else {
        format!(",#{named}")
    };
    rewritten(text, number, &listed, "")
}

fn turned_over(text: &str, number: usize) -> String {
    let line = line_of(text, number);
    let [sense, other] = if line.contains(".T.") {
        [".T.", ".F."]
    } else {
        [".F.", ".T."]
    };
    rewritten(text, number, sense, other)
}

#[test]
fn a_half_ball_whose_bore_touches_its_flat_reads_back_as_it_was_built() {
    let parts = half_balls_bored(&[[1.0, 2.5], [1.0, 1.0], [1.0, 0.0]]);

    each_reads_back(&parts);
}

#[test]
fn a_half_ball_bored_a_hair_clear_of_its_flat_or_through_it_reads_back_as_it_was_built() {
    let parts = half_balls_bored(&[[0.99, 2.5], [1.01, 2.5], [1.5, 0.0]]);

    each_reads_back(&parts);
}

#[test]
fn a_wall_touching_another_face_along_a_line_reads_back_as_it_was_built() {
    let bored_twice = |at, radius| {
        plate_bored([6.0, 8.0], 2.0)
            .and_then(|plate| plate.difference(&post(at, radius, -1.0, 11.0)))
    };
    let parts = [
        part(
            "a plate bored through along its floor",
            plate().difference(&level_rod([8.0, 2.0], 2.0, -1.0, 21.0)),
            PLATE - 80.0 * PI,
        ),
        part(
            "a plate bored half way along its floor",
            plate().difference(&level_rod([8.0, 2.0], 2.0, -1.0, 10.0)),
            PLATE - 40.0 * PI,
        ),
        part(
            "a shaft bored through along its wall",
            shaft().difference(&post([7.0, 0.0], 3.0, -1.0, 21.0)),
            SHAFT - 180.0 * PI,
        ),
        part(
            "a shaft bored part way along its wall",
            shaft().difference(&post([7.0, 0.0], 3.0, 5.0, 21.0)),
            SHAFT - 135.0 * PI,
        ),
        part(
            "two bores of one radius side by side",
            bored_twice([10.0, 8.0], 2.0),
            PLATE - 80.0 * PI,
        ),
        part(
            "two bores of two radii side by side",
            bored_twice([11.0, 8.0], 3.0),
            PLATE - 130.0 * PI,
        ),
        part(
            "a boss reaching the edge of a plate",
            plate().union(&post([17.0, 8.0], 3.0, 10.0, 15.0)),
            PLATE + 45.0 * PI,
        ),
        part(
            "a pocket reaching the edge of a plate",
            plate().difference(&post([17.0, 8.0], 3.0, 5.0, 15.0)),
            PLATE - 45.0 * PI,
        ),
        part(
            "a pin standing against the side of a plate",
            plate().union(&post([23.0, 8.0], 3.0, 0.0, 10.0)),
            PLATE + 90.0 * PI,
        ),
    ];

    each_reads_back(&parts);
}

#[test]
fn a_part_touching_itself_at_a_point_or_along_an_edge_reads_back_as_it_was_built() {
    let parts = [
        part(
            "a plate bored along its floor and its side at once",
            plate().difference(&level_rod([2.0, 2.0], 2.0, -1.0, 21.0)),
            PLATE - 80.0 * PI,
        ),
        part(
            "a hollow ball reaching the top of a plate at a point",
            plate().difference(&ball(DVec3::new(8.0, 8.0, 7.0), 3.0)),
            PLATE - 36.0 * PI,
        ),
        part(
            "a hollow ring reaching the top of a plate along a circle",
            plate().difference(&ring(DVec3::new(10.0, 8.0, 8.0), 5.0, 2.0)),
            PLATE - 40.0 * PI * PI,
        ),
        part(
            "two boxes joined along an edge",
            plate().union(&cuboid([20.0, 16.0, 0.0], [30.0, 26.0, 10.0])),
            PLATE + 1000.0,
        ),
    ];

    each_reads_back(&parts);
}

#[test]
fn a_half_ball_whose_bore_touches_its_flat_stays_refused_once_its_file_is_wrong() {
    let half = half_ball_turned().difference(&level_rod([1.0, 2.5], 1.0, -8.0, 8.0));
    let text = step::of(&half.expect("the half ball is bored"), 1.0).expect("it is written");
    let (rims, line) = ("B_SPLINE_CURVE_WITH_KNOTS", "LINE");
    let [flat, wall, round] = ["PLANE", "CYLINDRICAL_SURFACE", "SPHERICAL_SURFACE"]
        .map(|keyword| face_on(&text, keyword));
    let shell = instances(&text, "CLOSED_SHELL")[0];
    let bore = instances(&text, "CYLINDRICAL_SURFACE")[0];
    let without_a_rim = |face| {
        let (edge_loop, rim) = used_by(&text, face, rims);
        without(&text, edge_loop, rim)
    };
    let unverified = |answer: &Unread| *answer == Unread::Declined(Declined::Unverified);
    let a_rim_unheld =
        |answer: &Unread| matches!(answer, Unread::Unheld { keyword, .. } if keyword == rims);
    let off_its_faces = |answer: &Unread| matches!(answer, Unread::EdgeOffItsFaces { .. });
    let any = |_: &Unread| true;
    let wrong: [(&str, String, Asked); 9] = [
        (
            "one of its flats left out",
            without(&text, shell, flat),
            &unverified,
        ),
        ("its bore left out", without(&text, shell, wall), &any),
        ("a rim left out round its bore", without_a_rim(wall), &any),
        (
            "a rim left out round its ball",
            without_a_rim(round),
            &a_rim_unheld,
        ),
        (
            "the line it touches along run backwards by a flat",
            turned_over(&text, used_by(&text, flat, line).1),
            &unverified,
        ),
        (
            "its bore a tenth narrower than its rims",
            rewritten(&text, bore, ",1.0)", ",0.9)"),
            &off_its_faces,
        ),
        ("its bore inside out", turned_over(&text, wall), &any),
        ("its ball inside out", turned_over(&text, round), &any),
        (
            "one of its flats inside out",
            turned_over(&text, flat),
            &any,
        ),
    ];

    let amiss: Vec<String> = (wrong.iter())
        .map(|(what, text, asked)| (what, step::read(text, 1.0), asked))
        .filter(|(_, answered, asked)| !answered.as_ref().is_err_and(asked))
        .map(|(what, answered, _)| format!("{what}: {}", told(&answered)))
        .collect();

    assert!(amiss.is_empty(), "{}", amiss.join("\n"));
}

#[test]
fn the_corner_a_file_gives_a_whole_circle_changes_nothing_of_the_part_read() {
    let drilled = || plate_bored([5.0, 8.0], 3.0);
    let step_in_line = cuboid([5.0, 12.0, -1.0], [21.0, 17.0, 11.0]);
    let pocket_under = plate().difference(&post([8.0, 8.0], 3.0, -1.0, 4.0));
    let pocket_over = post([12.0, 8.0], 2.0, 6.0, 11.0);
    let sunk = plate().difference(&post([5.0, 8.0], 3.0, 5.0, 11.0));
    let ball_on_the_rim = ball(DVec3::new(8.0, 8.0, 13.0), 3.0);
    let hollow_under_the_foot = ball(DVec3::new(8.0, 8.0, 3.0), 2.0);
    let upright = [
        part("a plate drilled", drilled(), PLATE - 90.0 * PI),
        part(
            "a plate drilled in line with the side of a step",
            drilled().and_then(|plate| plate.difference(&step_in_line)),
            PLATE - 90.0 * PI - 15.0 * 4.0 * 10.0,
        ),
        part(
            "a plate with a pocket over the wall of another",
            pocket_under.and_then(|plate| plate.difference(&pocket_over)),
            PLATE - 36.0 * PI - 16.0 * PI,
        ),
        part(
            "a plate drilled, a ball standing on the rim",
            drilled().and_then(|plate| plate.union(&ball_on_the_rim)),
            PLATE - 90.0 * PI + 36.0 * PI,
        ),
        part(
            "a plate with a pocket, a hollow ball under its foot",
            sunk.and_then(|plate| plate.difference(&hollow_under_the_foot)),
            PLATE - 45.0 * PI - 32.0 / 3.0 * PI,
        ),
        part("a shaft", Ok(shaft()), SHAFT),
        by_hand(
            "a shaft",
            cylinder(),
            &post([1.0; 2], 2.0, 0.0, 5.0),
            20.0 * PI,
        ),
    ];
    let onto_the_ball = DVec3::X;
    let onto_the_step = DVec3::Y;
    let onto_the_wall_under = where_rims_cross(4.0, [3.0, 2.0]);
    let half = half_ball_turned();
    let by_hand_about = |axis| {
        by_hand(
            &format!("half a ball about {axis}"),
            half_a_ball(axis),
            &half,
            HALF_BALL,
        )
    };
    let halves = [
        part("half a ball", Ok(half_ball_turned()), HALF_BALL),
        by_hand_about(DVec3::X),
        by_hand_about(DVec3::Y),
        by_hand_about(DVec3::Z),
    ];

    each_reads_back(&upright);
    each_reads_back(&halves);
    for way in [onto_the_ball, onto_the_step, onto_the_wall_under] {
        each_reads_back(&upright.each_ref().map(|part| part.closing_towards(way)));
    }
    for way in [DVec3::X, DVec3::Z, DVec3::X + DVec3::Z] {
        each_reads_back(&halves.each_ref().map(|part| part.closing_towards(way)));
    }
}
