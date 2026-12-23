//! A part a commercial CAD program wrote, built of planes, cylinders, cones,
//! spheres and tori only, opens from STEP as one exact body, or is declined by
//! a case that says what is missing.
//!
//! The parts are test parts of the NIST MBE PMI Validation and Conformance
//! Testing project, courtesy of the National Institute of Standards and
//! Technology, which states that they can be used without any restriction. What
//! each of them fails on is held here on the smallest body that fails the same
//! way, its volume known from arithmetic.
//!
//! Closes #1209.
//! - Each part above opens exact, with its face count, or is declined by a
//!   named case that has its own follow-up issue — no test: the parts
//!   themselves are not read here yet, only what was found on the way, below;
//!   a later step of the same issue reads them
//! - CTC-04 reads in a time a user can wait for — no test: a later step of the
//!   same issue, with the parts themselves; what made it wait, the walls faced
//!   with one another pair by pair and every pair looked for among them all,
//!   is held on a plate of as many bores —
//!   `a_plate_of_four_times_the_bores_opens_in_less_than_sixteen_times_as_long`
//! - The files are in NIST's public set, "usable without restriction" (see
//!   #1198's decision comment); a test credits NIST — no test: the credit is
//!   the paragraph above
//! - found on the way, in CTC-01's AP242 file: a saved view of the part, which
//!   is a mapped item whose map starts from a camera, places no solid —
//!   `a_saved_view_of_a_solid_does_not_place_it`;
//!   and a solid placed a second time is still declined as one, a saved view
//!   beside it or not —
//!   `a_solid_placed_a_second_time_beside_a_saved_view_is_declined_as_placed`
//! - found on the way, in every version of CTC-01: an edge ends where the curve
//!   it runs on crosses itself, as where two rounds run into one side, and is
//!   read on the passage it takes there —
//!   `two_rounds_running_into_one_side_read_back_from_our_own_file`,
//!   `two_rounds_running_into_one_side_and_slotted_read_back_from_our_own_file`,
//!   whichever way the file runs the edge —
//!   `an_edge_ending_where_its_curve_crosses_itself_reads_back_written_against_its_curve`;
//!   the same body can then be cut across that edge and at the crossing —
//!   `a_bore_across_the_edge_two_rounds_meet_along_cuts_the_body_read_back`
//! - found beside it: an edge that leaves the crossing round one lobe of its
//!   curve and ends on the same crossing runs that lobe alone —
//!   `a_block_whose_two_bores_touch_reads_back_from_our_own_file`,
//!   `a_bore_across_either_lobe_two_bores_meet_along_cuts_the_block_read_back`
//! - found on the way, in FTC-06's AP242 file: a rim written in several arcs,
//!   each on a circle whose centre stands an ulp off the others', is one rim,
//!   round a torus —
//!   `a_rounded_rim_written_in_arcs_an_ulp_apart_reads_exact`
//!   and round a ball —
//!   `a_rim_round_a_ball_written_in_arcs_an_ulp_apart_reads_exact`;
//!   the ball can then be bored through that rim —
//!   `a_bore_through_a_rim_round_a_ball_written_in_arcs_an_ulp_apart_cuts_the_body_read`
//!   and the rounded shaft halved through it, along its axis, every bore tried
//!   across a rounded rim being declined, be that rim in one arc or in several
//!   on one circle —
//!   `a_shaft_whose_rounded_rim_is_written_in_arcs_an_ulp_apart_is_halved_through_that_rim`
//! - found beside it: two equal bores crossing in a block, whose curves are two
//!   ellipses crossing at two points and whose edges each run half an ellipse
//!   from one crossing to the other, read back as the faces and the volume
//!   they were written with, and bored across the crossing —
//!   `two_equal_bores_crossing_read_back_from_our_own_file_are_cut_across_their_crossing`
//! - found on the way, in the drawing of that rim: the angle of a round's
//!   latitude circles is made one only within what the kernel's tolerance
//!   leaves at the round's radius, never within the billionth of a radian the
//!   meridians' is — no test: held beside the drawing of rounds, not here, as
//!   a dome of ours is no part another program wrote, by
//!   `a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn_closed_uncrossed_and_of_its_volume`
//!   in `a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn.rs`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::time::{Duration, Instant};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Loop};
use step_reader::hand_written::{self, Head, a_shaft_in_parts};

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The block of 100 by 100 by 60 less what its two rounds take off its edges,
/// 100 (1 - PI/4) 10² and 60 (1 - PI/4) 25², what both take off counted once:
/// the integral over x from 0 to 10 of (25 - sqrt(25² - (25 - x)²)) by
/// (10 - sqrt(10² - (10 - x)²)).
const ROUNDED: f64 = 590_144.799_518;

/// `ROUNDED` less a slot 40 deep, 10 wide and 30 high, but for the
/// 10 (1 - PI/4) 10² the round had taken from it.
const SLOTTED: f64 = 578_359.401_354;

/// The block of 80 by 80 by 60 less its two bores, 60 PI 25² and 80 PI 10²,
/// what both take off counted once: the integral over x from 5 to 25 of
/// 4 sqrt(25² - x²) sqrt(10² - (x - 15)²).
const TWICE_BORED: f64 = 252_886.442_934;

/// The block of 80 by 80 by 60 less its two bores of equal radius, 80 PI 10²
/// along Y and 60 PI 10² along Z, what both take off counted once: the two
/// bores meet in a solid of 16 10³ / 3 that the block holds whole.
const EQUALLY_BORED: f64 = 345_351.036_183;

fn raised(outline: Contour, frame: Frame, travel: DVec3) -> Body {
    raised_round(outline, Vec::new(), frame, travel)
}

fn raised_round(outline: Contour, holes: Vec<Contour>, frame: Frame, travel: DVec3) -> Body {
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

fn rod(foot: DVec3, (u, v): (DVec3, DVec3), radius: f64, length: f64) -> Body {
    let outline = Contour {
        corners: vec![DVec2::X * radius],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let frame = Frame { origin: foot, u, v };
    raised(outline, frame, u.cross(v) * length)
}

const BORE: f64 = 2.0;

/// A bore along X, through anything within 200 of the origin.
fn bore_along_x((y, z): (f64, f64), radius: f64) -> Body {
    let foot = DVec3::new(-200.0, y, z);
    rod(foot, (DVec3::Y, DVec3::Z), radius, 400.0)
}

/// What `bore_along_x` takes from a body whose matter along X at a height is
/// `matter` long: the sum over the disc, ring by ring.
fn taken_by_the_bore((y, z): (f64, f64), radius: f64, matter: impl Fn(f64, f64) -> f64) -> f64 {
    const RINGS: u32 = 600;
    const SPOKES: u32 = 600;
    let (deep, wide) = (radius / f64::from(RINGS), TAU / f64::from(SPOKES));
    let mut taken = 0.0;
    for ring in 0..RINGS {
        let reach = (f64::from(ring) + 0.5) * deep;
        for spoke in 0..SPOKES {
            let (sin, cos) = ((f64::from(spoke) + 0.5) * wide).sin_cos();
            taken += matter(y + reach * cos, z + reach * sin) * reach * deep * wide;
        }
    }
    taken
}

/// A block of 100 by 100 by 60, its edge along Z at the origin rounded at 25,
/// its edge along Y above it rounded at 10: both rounds end on the side x = 0,
/// so the curve they meet along is a figure of eight crossing itself there, at
/// (0, 25, 50), and the edge runs on it from that crossing to the top.
fn two_rounds_running_into_one_side() -> Body {
    let (radius, beyond) = (25.0, 1.0);
    let block = Contour {
        corners: vec![
            DVec2::new(radius, 0.0),
            DVec2::new(100.0, 0.0),
            DVec2::splat(100.0),
            DVec2::new(0.0, 100.0),
            DVec2::new(0.0, radius),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::splat(radius),
                turn: FRAC_PI_2,
            },
        ],
    };
    let off_the_edge = Contour {
        corners: vec![
            DVec2::new(-beyond, -beyond),
            DVec2::new(10.0, -beyond),
            DVec2::new(10.0, 0.0),
            DVec2::new(0.0, 10.0),
            DVec2::new(-beyond, 10.0),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::splat(10.0),
                turn: -FRAC_PI_2,
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    let down_from_the_top = Frame {
        origin: DVec3::new(0.0, -beyond, 60.0),
        u: DVec3::X,
        v: DVec3::NEG_Z,
    };
    raised(block, GROUND, DVec3::Z * 60.0)
        .difference(&raised(
            off_the_edge,
            down_from_the_top,
            DVec3::Y * (100.0 + 2.0 * beyond),
        ))
        .expect("the edge is rounded")
}

fn slotted(body: &Body) -> Body {
    let slot = Contour::rectangle(DVec2::new(-1.0, 55.0), DVec2::new(40.0, 65.0));
    let floor = Frame {
        origin: DVec3::Z * 30.0,
        ..GROUND
    };
    body.difference(&raised(slot, floor, DVec3::Z * 40.0))
        .expect("the slot is cut")
}

/// How much matter the two rounds leave along X, the slot being elsewhere.
fn along_x_between_the_rounds(y: f64, z: f64) -> f64 {
    let off = |radius: f64, into: f64| radius - (radius.powi(2) - into.max(0.0).powi(2)).sqrt();
    100.0 - off(25.0, 25.0 - y).max(off(10.0, z - 50.0))
}

/// A block of 80 by 80 by 60 about the origin, bored at 25 along Z, then at 10
/// along Y with its axis 15 aside: the second bore touches the first from
/// within along no more than the point (25, 0, 0), where the figure of eight
/// they meet along crosses itself. Each lobe of it is one edge, from that
/// point back to it.
fn a_block_whose_two_bores_touch() -> Body {
    let block = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    let ground = Frame {
        origin: DVec3::Z * -30.0,
        ..GROUND
    };
    let upright = rod(DVec3::Z * -31.0, (DVec3::X, DVec3::Y), 25.0, 62.0);
    let across = rod(
        DVec3::new(15.0, -41.0, 0.0),
        (DVec3::Z, DVec3::X),
        10.0,
        82.0,
    );
    raised(block, ground, DVec3::Z * 60.0)
        .difference(&upright)
        .and_then(|bored| bored.difference(&across))
        .expect("the block is bored twice")
}

/// How much matter the two bores leave along X, at a height both reach.
fn along_x_beside_the_bores(y: f64, z: f64) -> f64 {
    let upright = (25f64.powi(2) - y.powi(2)).sqrt();
    let across = 15.0 + (10f64.powi(2) - z.powi(2)).sqrt();
    80.0 - upright - upright.max(across)
}

/// A block of 80 by 80 by 60 about the origin, bored at 10 along Y, then at 10
/// along Z through the same point: the two walls are equal cylinders whose
/// axes cross, so they meet along two ellipses, in the planes y = z and
/// y = -z, that cross each other at (10, 0, 0) and (-10, 0, 0). Each edge
/// runs one half of an ellipse, from one crossing to the other.
fn a_block_whose_two_equal_bores_cross() -> Body {
    let block = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    let ground = Frame {
        origin: DVec3::Z * -30.0,
        ..GROUND
    };
    let along_y = rod(
        DVec3::new(0.0, -41.0, 0.0),
        (DVec3::Z, DVec3::X),
        10.0,
        82.0,
    );
    let along_z = rod(
        DVec3::new(0.0, 0.0, -31.0),
        (DVec3::X, DVec3::Y),
        10.0,
        62.0,
    );
    raised(block, ground, DVec3::Z * 60.0)
        .difference(&along_y)
        .and_then(|bored| bored.difference(&along_z))
        .expect("the block is bored twice")
}

/// How much matter the two equal bores leave along X, at a height both reach:
/// the bore along Y is open for |x| under the root of 10² - z², the bore along
/// Z for |x| under the root of 10² - y², and the wider of the two counts.
fn along_x_beside_the_equal_bores(y: f64, z: f64) -> f64 {
    let nearer = y.abs().min(z.abs());
    80.0 - 2.0 * (10f64.powi(2) - nearer.powi(2)).sqrt()
}

/// An ulp of 9.2, the height the rim of `a_shaft_in_parts` stands at.
const ULP: f64 = 1.8e-15;

/// A rim in two arcs, the second an ulp high or an ulp low, and in four.
const RIMS_AN_ULP_APART: [&[f64]; 3] = [
    &[0.0, ULP],
    &[0.0, -ULP],
    &[ULP, -ULP, 2.0 * ULP, -2.0 * ULP],
];

/// The faces `a_shaft_in_parts` is written in, and its volume: the shaft of
/// radius 3 up to 10 less the corner its round takes, a square of 0.8 less its
/// quarter disc carried round the axis, or up to 9.2 with the ball of radius 5
/// on it, 9 of its height left.
fn shaft_as_drawn(head: Head, parts: usize) -> (usize, f64) {
    match head {
        Head::Rounded => {
            let square = 0.8 * 0.8 * TAU * 2.6;
            let quarter = PI * 0.16 * TAU * (2.2 + 3.2 / (3.0 * PI));
            (2 + 2 * parts, 90.0 * PI - (square - quarter))
        }
        Head::Ball => (1 + 2 * parts, 82.8 * PI + 162.0 * PI),
    }
}

/// How much matter the ball on its neck holds along X, the neck up to 9.2 and
/// the ball about 13.2 above.
fn along_x_through_the_neck(y: f64, z: f64) -> f64 {
    let square = if z <= 9.2 {
        9.0
    } else {
        25.0 - (13.2 - z).powi(2)
    };
    2.0 * (square - y * y).sqrt()
}

/// A plate 1 thick through which `bores` holes of radius 1 are bored, twenty
/// to a row.
fn a_plate_of_bores(bores: u32) -> Body {
    let holes = (0..bores)
        .map(|rank| DVec2::new(f64::from(rank % 20), f64::from(rank / 20)) * 3.0)
        .map(|center| Contour::circle(center, 1.0))
        .collect();
    let far = DVec2::new(59.0, f64::from(bores.div_ceil(20)) * 3.0 - 1.0);
    let outline = Contour::rectangle(DVec2::splat(-2.0), far);
    raised_round(outline, holes, GROUND, DVec3::Z)
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

fn is_sound(what: &str, body: &Body, expected_faces: usize, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    assert_eq!(faces(body), expected_faces, "{what}: its faces");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

fn exported(body: &Body) -> String {
    step::of(body, 1.0).expect("a body of ours is written")
}

fn alone(what: &str, text: &str) -> Body {
    let read = step::read(text, 1.0);
    let mut bodies = read.unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// `text` with every edge written from its end to its start, against its curve,
/// and run by each loop the other way: the same solid.
fn against_the_curves(text: &str) -> String {
    let other = |sense: &str| match sense {
        ".T." => ".F.",
        ".F." => ".T.",
        _ => panic!("{sense} is no sense"),
    };
    let turned = |line: &str| {
        let fields: Vec<&str> = line.trim_end_matches(");").split(',').collect();
        match fields[..] {
            [name, start, end, curve, sense] if name.contains("=EDGE_CURVE(") => {
                format!("{name},{end},{start},{curve},{});", other(sense))
            }
            [name, start, end, edge, sense] if name.contains("=ORIENTED_EDGE(") => {
                format!("{name},{start},{end},{edge},{});", other(sense))
            }
            _ => line.to_owned(),
        }
    };
    text.lines().map(turned).collect::<Vec<_>>().join("\n")
}

/// How many edges of `text` run on a B-spline from a vertex back to the same.
fn edges_back_to_their_start(text: &str) -> usize {
    let is_a_spline = |curve: &str| {
        text.lines()
            .any(|line| line.starts_with(&format!("{curve}=B_SPLINE_CURVE")))
    };
    text.lines()
        .filter(|line| line.contains("=EDGE_CURVE("))
        .filter(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            fields[1] == fields[2] && is_a_spline(fields[3])
        })
        .count()
}

/// Entities written after those of a file, numbered far past them.
#[derive(Default)]
struct Added {
    written: usize,
    data: String,
}

impl Added {
    fn add(&mut self, entity: &str) -> usize {
        self.written += 1;
        let number = 900_000 + self.written;
        self.data += &format!("#{number}={entity};\n");
        number
    }

    fn seat(&mut self, origin: DVec3) -> usize {
        let DVec3 { x, y, z } = origin;
        let point = self.add(&format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{point},$,$)"))
    }

    /// A saved view of `shape`, entity for entity as CTC-01's AP242 file writes
    /// its own.
    fn saved_view(&mut self, (shape, context): (usize, usize)) {
        let eye = self.seat(DVec3::splat(9.0));
        let corner = self.seat(DVec3::splat(-9.0));
        let sheet = self.add(&format!("PLANAR_BOX('MBD_0',18.,18.,#{corner})"));
        let center = self.add("CARTESIAN_POINT('',(0.,0.,0.))");
        let volume = self.add(&format!(
            "VIEW_VOLUME(.PARALLEL.,#{center},30.,0.,.F.,0.,.F.,.F.,#{sheet})"
        ));
        let camera = self.add(&format!("CAMERA_MODEL_D3('MBD_0',#{eye},#{volume})"));
        let map = self.add(&format!("REPRESENTATION_MAP(#{camera},#{shape})"));
        let onto = self.seat(DVec3::ZERO);
        let item = self.add(&format!("MAPPED_ITEM('',#{map},#{onto})"));
        self.add(&format!(
            "(CHARACTERIZED_OBJECT(*,*)CHARACTERIZED_REPRESENTATION()DRAUGHTING_MODEL()\
             REPRESENTATION('MBD_0',(#{camera},#{item}),#{context}))"
        ));
    }

    /// `shape` placed a second time, 40 further along X.
    fn second_placement(&mut self, (shape, context): (usize, usize)) {
        let from = self.seat(DVec3::ZERO);
        let map = self.add(&format!("REPRESENTATION_MAP(#{from},#{shape})"));
        let onto = self.seat(DVec3::X * 40.0);
        let item = self.add(&format!("MAPPED_ITEM('',#{map},#{onto})"));
        self.add(&format!("SHAPE_REPRESENTATION('',(#{item}),#{context})"));
    }

    fn to(self, text: &str) -> String {
        let (before, after) = text.rsplit_once("ENDSEC;").expect("the data closes");
        format!("{before}{}ENDSEC;{after}", self.data)
    }
}

/// The number of the representation holding the solid, and of its context.
fn shape_and_context(text: &str) -> (usize, usize) {
    let record = (text.split(';'))
        .find(|record| record.contains("=ADVANCED_BREP_SHAPE_REPRESENTATION("))
        .expect("a representation holds the solid")
        .trim();
    let (shape, rest) = record.split_once('=').expect("it is numbered");
    let (_, context) = rest.rsplit_once(',').expect("it names a context");
    let number = |name: &str| {
        name.trim_matches(['#', ')'])
            .parse()
            .expect("an instance number")
    };
    (number(shape), number(context))
}

#[test]
fn a_saved_view_of_a_solid_does_not_place_it() {
    let shaft = hand_written::cylinder();
    let (shaft_faces, shaft_volume) = (3, 20.0 * PI);
    is_sound(
        "the shaft alone",
        &alone("the shaft alone", &shaft),
        shaft_faces,
        shaft_volume,
    );
    let mut added = Added::default();
    added.saved_view(shape_and_context(&shaft));

    let read = alone("the shaft and a saved view of it", &added.to(&shaft));

    is_sound(
        "the shaft and a saved view of it",
        &read,
        shaft_faces,
        shaft_volume,
    );
}

#[test]
fn a_solid_placed_a_second_time_beside_a_saved_view_is_declined_as_placed() {
    let shaft = hand_written::cylinder();
    let shape = shape_and_context(&shaft);
    let mut placed = Added::default();
    placed.second_placement(shape);
    let mut seen_then_placed = Added::default();
    seen_then_placed.saved_view(shape);
    seen_then_placed.second_placement(shape);
    let mut placed_then_seen = Added::default();
    placed_then_seen.second_placement(shape);
    placed_then_seen.saved_view(shape);

    for (scene, added) in [
        ("no view", placed),
        ("the view first", seen_then_placed),
        ("the placement first", placed_then_seen),
    ] {
        let read = step::read(&added.to(&shaft), 1.0);

        assert_eq!(
            read.map(|bodies| bodies.len()),
            Err(Unread::PlacedSolids),
            "{scene}: a shaft placed 40 further is not declined as placed"
        );
    }
}

#[test]
fn two_rounds_running_into_one_side_read_back_from_our_own_file() {
    let body = two_rounds_running_into_one_side();
    is_sound("the body exported", &body, 8, ROUNDED);

    let read = alone("the body read back", &exported(&body));

    is_sound("the body read back", &read, 8, ROUNDED);
}

#[test]
fn two_rounds_running_into_one_side_and_slotted_read_back_from_our_own_file() {
    let body = slotted(&two_rounds_running_into_one_side());
    is_sound("the body exported", &body, 13, SLOTTED);

    let read = alone("the body read back", &exported(&body));

    is_sound("the body read back", &read, 13, SLOTTED);
}

#[test]
fn a_bore_across_the_edge_two_rounds_meet_along_cuts_the_body_read_back() {
    let rounded = two_rounds_running_into_one_side();
    let slotted = slotted(&rounded);
    for (shape, body, faces, volume) in [
        ("the two rounds", rounded, 8, ROUNDED),
        ("the two rounds slotted", slotted, 13, SLOTTED),
    ] {
        let read = alone(shape, &exported(&body));
        for (place, at) in [
            ("across the edge", (13.0, 57.0)),
            ("where the curve crosses itself", (25.0, 50.0)),
        ] {
            let what = format!("{shape}, bored {place}");
            let left = volume - taken_by_the_bore(at, BORE, along_x_between_the_rounds);

            let bored = read
                .difference(&bore_along_x(at, BORE))
                .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

            is_sound(&what, &bored, faces + 1, left);
        }
    }
}

#[test]
fn a_block_whose_two_bores_touch_reads_back_from_our_own_file() {
    let body = a_block_whose_two_bores_touch();
    is_sound("the block exported", &body, 9, TWICE_BORED);
    let text = exported(&body);
    assert_eq!(
        edges_back_to_their_start(&text),
        2,
        "each lobe is no longer written as one edge from the crossing back to it"
    );

    let read = alone("the block read back", &text);

    is_sound("the block read back", &read, 9, TWICE_BORED);
}

#[test]
fn a_bore_across_either_lobe_two_bores_meet_along_cuts_the_block_read_back() {
    let read = alone(
        "the block read back",
        &exported(&a_block_whose_two_bores_touch()),
    );
    for (place, at) in [
        ("across one lobe", (15.0, 7.5)),
        ("across the other lobe", (-15.0, 7.5)),
        ("where the lobes cross", (0.0, 0.0)),
    ] {
        let what = format!("the block bored {place}");
        let left = TWICE_BORED - taken_by_the_bore(at, BORE, along_x_beside_the_bores);

        let bored = read
            .difference(&bore_along_x(at, BORE))
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &bored, 11, left);
    }
}

#[test]
fn two_equal_bores_crossing_read_back_from_our_own_file_are_cut_across_their_crossing() {
    let body = a_block_whose_two_equal_bores_cross();
    is_sound("the block exported", &body, 10, EQUALLY_BORED);

    let read = alone("the block read back", &exported(&body));

    is_sound("the block read back", &read, 10, EQUALLY_BORED);
    let at = (0.0, 0.0);
    let left = EQUALLY_BORED - taken_by_the_bore(at, BORE, along_x_beside_the_equal_bores);
    let bored = read
        .difference(&bore_along_x(at, BORE))
        .unwrap_or_else(|declined| panic!("the block bored across the crossing: {declined:?}"));
    is_sound("the block bored across the crossing", &bored, 12, left);
}

#[test]
fn an_edge_ending_where_its_curve_crosses_itself_reads_back_written_against_its_curve() {
    for (what, body, faces, volume) in [
        (
            "the two rounds",
            two_rounds_running_into_one_side(),
            8,
            ROUNDED,
        ),
        (
            "the block bored twice",
            a_block_whose_two_bores_touch(),
            9,
            TWICE_BORED,
        ),
    ] {
        let text = against_the_curves(&exported(&body));

        is_sound(what, &alone(what, &text), faces, volume);
    }
}

fn reads_as_drawn(head: Head, hairs: &[f64]) {
    let what = format!("{head:?}, its rim in arcs {hairs:?} off");
    let (faces, volume) = shaft_as_drawn(head, hairs.len());

    let read = alone(&what, &a_shaft_in_parts(head, hairs));

    is_sound(&what, &read, faces, volume);
}

#[test]
fn a_rounded_rim_written_in_arcs_an_ulp_apart_reads_exact() {
    reads_as_drawn(Head::Rounded, &[0.0; 2]);
    for hairs in RIMS_AN_ULP_APART {
        reads_as_drawn(Head::Rounded, hairs);
    }
}

#[test]
fn a_rim_round_a_ball_written_in_arcs_an_ulp_apart_reads_exact() {
    reads_as_drawn(Head::Ball, &[0.0; 2]);
    for hairs in RIMS_AN_ULP_APART {
        reads_as_drawn(Head::Ball, hairs);
    }
}

#[test]
fn a_bore_through_a_rim_round_a_ball_written_in_arcs_an_ulp_apart_cuts_the_body_read() {
    let (at, radius) = ((1.0, 9.2), 0.3);
    let taken = taken_by_the_bore(at, radius, along_x_through_the_neck);
    for hairs in RIMS_AN_ULP_APART {
        let what = format!("a ball, its rim in arcs {hairs:?} off, bored");
        let (faces, volume) = shaft_as_drawn(Head::Ball, hairs.len());
        let read = alone(&what, &a_shaft_in_parts(Head::Ball, hairs));

        let bored = read
            .difference(&bore_along_x(at, radius))
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &bored, faces + 1, volume - taken);
    }
}

#[test]
fn a_shaft_whose_rounded_rim_is_written_in_arcs_an_ulp_apart_is_halved_through_that_rim() {
    let half = Contour::rectangle(DVec2::new(-20.0, 0.0), DVec2::splat(20.0));
    let under = Frame {
        origin: DVec3::NEG_Z * 20.0,
        ..GROUND
    };
    let beyond = raised(half, under, DVec3::Z * 40.0);
    for hairs in RIMS_AN_ULP_APART {
        let what = format!("a rounded shaft, its rim in arcs {hairs:?} off, halved");
        let (faces, volume) = shaft_as_drawn(Head::Rounded, hairs.len());
        let read = alone(&what, &a_shaft_in_parts(Head::Rounded, hairs));

        let halved = read
            .difference(&beyond)
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &halved, faces + 1, volume / 2.0);
    }
}

#[test]
fn a_plate_of_four_times_the_bores_opens_in_less_than_sixteen_times_as_long() {
    let opening = |bores: u32| -> Duration {
        let text = exported(&a_plate_of_bores(bores));
        let started = Instant::now();
        let read = alone("the plate", &text);
        let took = started.elapsed();
        assert_eq!(faces(&read), 6 + bores as usize, "{bores} bores");
        took
    };

    let runs: Vec<[Duration; 2]> = (0..3).map(|_| [opening(80), opening(320)]).collect();

    let [few, many] = [0, 1].map(|size| runs.iter().map(|run| run[size]).min().unwrap());
    assert!(many < few * 16, "80 bores in {few:?}, 320 in {many:?}");
}
