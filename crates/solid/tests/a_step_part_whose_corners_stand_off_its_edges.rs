//! A STEP file whose corners stand a hair off the edges that end there, by
//! less than the uncertainty it declares allows, opens as a body every later
//! step takes; one whose corners stand further off than the kernel can take is
//! refused when it is opened.
//!
//! Three parts are off that way, `step_reader/off_its_edges.rs` holding each
//! with the matter it encloses and the tools it is cut by: FreeCAD's box with
//! a hole, one corner moved along x; a plate whose two rounds, side by side,
//! are centred 4e-6 apart, so that no point is the tip of both; and a bar
//! whose round is a few hundred-millionths too wide, as single precision
//! writes it, which crosses the flanks it should touch four ten-thousandths
//! further along. The last two are written by hand,
//! `step_reader/hand_written.rs`.
//!
//! Closes #1290.
//! - The box above with `#96` at `40.00000006` and at `40.0000001` is bored,
//!   and the volume is the plain box's within the offset. Held closer than it
//!   is asked: the volume is the plain box's to a millionth of a mm³, whatever
//!   the offset. The faces lie on the planes the file gives them, the plain
//!   box's, and an edge that ends short of the corner is run on to it (#1317):
//!   that adds no matter where the corner is off along an axis, and the product
//!   of its three offsets, some 1e-9 mm³, where it is off askew. The two boxes
//!   built before, `#96` at `40.` and at `40.00000003`, stay so —
//!   `a_box_whose_corner_stands_a_hair_off_its_edges_is_bored`; the same holds
//!   wherever the box stands, its corner off along each axis or askew, by up to
//!   nearly as much as the kernel takes —
//!   `a_box_whose_corner_stands_off_its_edges_encloses_the_plain_box_s_matter_wherever_it_stands`;
//!   and so does a step at the corner's edges or at the corner itself —
//!   `a_box_whose_corner_stands_a_hair_off_its_edges_is_notched_along_each_of_them`,
//!   `a_box_whose_corner_stands_a_hair_off_its_edges_loses_all_of_it_when_it_is_cut_off`
//! - A plate with two tangent rounds whose centres are written 4e-6 apart is
//!   bored and joined, closed and uncrossed on both kernels —
//!   `a_plate_whose_two_rounds_are_centred_a_hair_apart_is_bored_and_joined`,
//!   `a_plate_whose_two_rounds_are_centred_a_hair_apart_is_cut_at_an_edge_and_at_a_corner`.
//!   The corners furthest off seen in a real part come of another cause, a
//!   round's radius written in single precision —
//!   `a_round_written_in_single_precision_is_cut`. Here the kernel is the one
//!   behind the application's body; the exact kernel alone, which no test
//!   outside the crate reaches in a body read from a file, is held to the same
//!   parts in `src/body/tests/corners_off_their_edges.rs`
//! - A file whose corners are past the cap is refused on opening, with a
//!   reason of its own —
//!   `a_file_whose_corner_is_past_the_cap_is_refused_naming_its_edge`, held on
//!   the three edges that end at the corner of FreeCAD's box; and the
//!   cap follows the part's own features, a step or a wall as thin as its
//!   corners are off being lost otherwise —
//!   `a_file_whose_corner_is_off_by_the_depth_of_a_real_step_is_refused`, up to
//!   three times as deep, one and a half the slack the corner asks for,
//!   `a_step_between_two_ovals_or_two_meets_as_deep_as_a_corner_is_off_is_never_lost`,
//!   `a_wall_thin_away_from_the_middle_of_its_faces_is_never_lost`,
//!   `a_thin_feature_beside_a_thick_one_of_the_same_face_is_never_lost`. A
//!   feature some times deeper than the corner is off is no reason to refuse —
//!   `a_feature_some_times_deeper_than_a_corner_is_off_is_kept_and_bored`. The
//!   blocks they are cut in are built in `step_reader/thin_features.rs`
//! - Every fixture that opens today opens as the same body —
//!   `every_fixture_that_opens_opens_as_the_same_body`: its faces, its edges,
//!   its corners and the matter it encloses, `step_reader/fixtures.rs` holding
//!   what each opened as before a body could carry a slack, the matter held but
//!   for its rounding. That none is given a slack, and so is laid as
//!   it was, is held in `src/step/tests.rs`, which sees the tolerance a body is
//!   laid at. Read with one exception, named there: `nist_ctc_03_asme1_rc.stp`
//!   writes its own corners off its edges, ten times what a part of its reach
//!   allows, so it is given a slack; its faces, its edges and its corners are
//!   the same, the triangles it is drawn by are not, and its volume is the one
//!   #1317 reads over its closed boundary, not the one it opened with before
//! - decided on the way: such a body is written to STEP declaring how far its
//!   corners stand off, since the file would be refused when read back
//!   otherwise —
//!   `a_part_whose_corners_stand_off_its_edges_written_to_step_reads_back_and_is_bored`,
//!   `a_box_far_off_its_edges_is_written_with_a_sound_one_and_both_read_back_and_are_bored`,
//!   whichever of the two is written first, the corner off by a thousand times
//!   what a sound box of that reach declares
//! - such a part is chamfered and rounded like any other, as the issue says and
//!   none of its criteria does. Every edge of the box is, with its corner off by
//!   up to nearly as much as the kernel takes —
//!   `a_box_whose_corner_stands_off_its_edges_is_chamfered_and_rounded_along_each_of_them`;
//!   as small as the slack leaves room for, and declined for its size alone
//!   under that —
//!   `the_least_chamfer_and_fillet_of_a_box_follow_how_far_its_corner_is_off`;
//!   the three edges of any of its corners in one step, the one that is off and
//!   the two beside it among them, and its twelve edges in one step —
//!   `a_box_whose_corner_stands_off_its_edges_is_chamfered_at_each_corner_and_all_round_in_one_step`,
//!   `a_box_whose_corner_stands_off_its_edges_is_rounded_at_each_corner_and_all_round_in_one_step`.
//!   So is a corner of mixed sense, where convex and concave edges meet, the
//!   foot of a block standing on a plate and the inner corner of an L's top:
//!   off along each axis and askew, its three edges or any two of them in one
//!   step —
//!   `a_corner_of_mixed_sense_that_stands_off_its_edges_is_chamfered_in_one_step`,
//!   `a_corner_of_mixed_sense_that_stands_off_its_edges_is_rounded_in_one_step`.
//!   And so are the plates and the bars round their square end, one edge or
//!   several in one step —
//!   `a_plate_or_a_bar_whose_corners_stand_off_is_chamfered_and_rounded_round_its_square_end`,
//!   `a_plate_or_a_bar_whose_corners_stand_off_is_chamfered_and_rounded_along_several_edges_of_its_square_end`.
//!   The third edge at each corner of that end runs tangent into a round, which
//!   the kernel declines on a part whose corners are right too:
//!   `step_reader/off_its_edges.rs` names those, and they are left to the issue
//!   that builds them
//! - a ball or a ring far from the corner is bored and cut a few hundredths of a
//!   millimetre across or deep, more than the slack and less than twenty of it —
//!   `a_ball_or_a_ring_of_a_block_whose_corner_stands_off_is_bored_and_cut`; and
//!   so are two round faces as near one another, and a ring an earlier notch
//!   ends as near where a slant cut crosses it —
//!   `round_faces_a_hair_apart_on_a_block_whose_corner_stands_off_are_bored_and_cut`.
//!   The blocks are built in `step_reader/turned_features.rs`
//! - decided on the way: such a body keeps its slack in the geometry cache,
//!   one of no slack is written there as it always was, and the refusal is told
//!   by a sentence of its own — no test: here, each being held beside what
//!   writes it, `crates/part/tests/an_exact_body_comes_back_from_json.rs` and
//!   `crates/app/src/wording/part_file/tests.rs`; the scale by itself is held
//!   in `src/brep/scale/tests.rs`

mod step_reader;

use std::collections::BTreeMap;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Declined, EdgeName, Loop, VertexName};

use step_reader::carried;
use step_reader::fixtures::{DECLINED, OPEN};
use step_reader::off_its_edges::{self, Part, Step, Tool};
use step_reader::thin_features::{
    BESIDE_A_THICK_ONE, Feature, LANDS, PLAIN, WALLS, Written, block, clear_post, cuboid, post,
    with_its_corner_moved,
};
use step_reader::turned_features::{Turned, crossed, turned};

/// How close two volumes worked out apart are to come.
const WITHIN: f64 = 1e-6;

/// Why a body is not drawn whole, where it is not.
fn unsound(body: &Body) -> Option<String> {
    let triangles = body.triangles();
    if let Err(open) = closed(&triangles) {
        return Some(format!("is not closed: {open:?}"));
    }
    if let Err(crossed) = uncrossed(&triangles) {
        return Some(format!("crosses itself: {crossed:?}"));
    }
    None
}

fn opened(part: &Part) -> Body {
    let mut bodies = step::read(&part.text, 1.0)
        .unwrap_or_else(|unread| panic!("{} does not open: {unread:?}", part.what));
    assert_eq!(bodies.len(), 1, "{} opens as several solids", part.what);
    bodies.remove(0)
}

fn raised(tool: &Tool) -> Body {
    let (outline, low, high) = match *tool {
        Tool::Post {
            at,
            radius,
            low,
            high,
        } => (Contour::circle(DVec2::from(at), radius), low, high),
        Tool::Block {
            low: [left, front, low],
            high: [right, back, high],
        } => (
            Contour::rectangle(DVec2::new(left, front), DVec2::new(right, back)),
            low,
            high,
        ),
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: DVec3::Z * low,
        u: DVec3::X,
        v: DVec3::Y,
    };
    Body::default()
        .tool_raised(&profile, frame, DVec3::Z * (high - low))
        .expect("the exact kernel raises the tool")
}

/// Cuts each part by each of its tools and joins it to each, and holds what
/// comes of it closed, uncrossed and enclosing what the shapes say.
fn cut_and_joined(parts: Vec<(Part, Vec<Step>)>) {
    for (part, steps) in &parts {
        let body = opened(part);
        for step in steps {
            let tool = raised(&step.tool);
            let made = [
                ("cut by", body.difference(&tool)),
                ("joined to", body.union(&tool)),
            ]
            .map(|(how, made)| {
                let made = made.unwrap_or_else(|declined| {
                    panic!("{} is not {how} {}: {declined:?}", part.what, step.what)
                });
                let triangles = made.triangles();
                for (rule, held) in [
                    ("closed", closed(&triangles)),
                    ("uncrossed", uncrossed(&triangles)),
                ] {
                    assert_eq!(
                        held,
                        Ok(()),
                        "{} {how} {} is not drawn {rule}",
                        part.what,
                        step.what
                    );
                }
                made.volume()
            });
            part.encloses(step, [body.volume(), made[0], made[1]]);
        }
    }
}

#[test]
fn a_box_whose_corner_stands_a_hair_off_its_edges_is_bored() {
    cut_and_joined(off_its_edges::boxes_bored());
}

#[test]
fn a_box_whose_corner_stands_a_hair_off_its_edges_is_notched_along_each_of_them() {
    cut_and_joined(off_its_edges::boxes_notched_along_an_edge());
}

#[test]
fn a_box_whose_corner_stands_a_hair_off_its_edges_loses_all_of_it_when_it_is_cut_off() {
    cut_and_joined(off_its_edges::boxes_with_the_corner_cut_off());
}

#[test]
fn a_plate_whose_two_rounds_are_centred_a_hair_apart_is_bored_and_joined() {
    cut_and_joined(off_its_edges::plates_bored());
}

#[test]
fn a_plate_whose_two_rounds_are_centred_a_hair_apart_is_cut_at_an_edge_and_at_a_corner() {
    cut_and_joined(off_its_edges::plates_cut_at_an_edge_and_at_a_corner());
}

#[test]
fn a_round_written_in_single_precision_is_cut() {
    cut_and_joined(off_its_edges::bars_cut());
}

/// FreeCAD's box with a hole, its corner #96 at (40, 30, 20) written at `at`,
/// and its uncertainty wide enough that the reader does not refuse the edges
/// there for standing off their faces first.
fn box_with_its_corner_at([x, y, z]: [f64; 3]) -> String {
    let mut text = include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step").to_owned();
    for (from, to) in [
        (
            "#96 = CARTESIAN_POINT('',(40.,30.,20.));",
            format!("#96 = CARTESIAN_POINT('',({x:?},{y:?},{z:?}));"),
        ),
        (
            "LENGTH_MEASURE(1.E-07)",
            "LENGTH_MEASURE(1.E-04)".to_owned(),
        ),
    ] {
        assert!(text.contains(from), "the box no longer writes {from}");
        text = text.replace(from, &to);
    }
    text
}

/// What the box encloses, wherever its corner stands, and what it does bored
/// by a post of radius 3.
const BOX: [f64; 2] = [
    (40.0 * 30.0 - std::f64::consts::PI * 36.0) * 20.0,
    (40.0 * 30.0 - std::f64::consts::PI * (36.0 + 9.0)) * 20.0,
];

/// Where the box is carried, in millimetres: about its own size away, and ten
/// times as far.
const PLACES: [DVec3; 3] = [
    DVec3::ZERO,
    DVec3::new(70.0, -90.0, 110.0),
    DVec3::new(700.0, -900.0, 1100.0),
];

#[test]
fn a_box_whose_corner_stands_off_its_edges_encloses_the_plain_box_s_matter_wherever_it_stands() {
    let mut wrong = Vec::new();
    for by in (BOX_OFF.iter()).flat_map(|off| ways().map(|way| way * *off)) {
        let text = box_with_its_corner_at((DVec3::new(40.0, 30.0, 20.0) + by).to_array());
        for place in PLACES {
            let body = opened_alone(&carried(&text, place)).unwrap_or_else(|unread| {
                panic!("the box, its corner moved by {by}, carried by {place}: {unread:?}")
            });
            let through = post(
                [place.x + 8.0, place.y + 8.0],
                3.0,
                place.z - 1.0,
                place.z + 21.0,
            );
            let bored = body.difference(&through).unwrap_or_else(|declined| {
                panic!("the box, its corner moved by {by}, carried by {place}: {declined:?}")
            });
            let made = [body.volume(), bored.volume()];
            if (made.iter().zip(BOX)).any(|(made, held)| (made - held).abs() > WITHIN) {
                wrong.push(format!(
                    "its corner moved by {:?}, carried by {place}, the box encloses {} mm³, and \
                     {} bored",
                    by.to_array(),
                    made[0],
                    made[1]
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "not {BOX:?}:\n{}", wrong.join("\n"));
}

#[test]
fn a_file_whose_corner_is_past_the_cap_is_refused_naming_its_edge() {
    let [_, bored] = BOX;
    for x in [40.0024, 40.002475] {
        let read = step::read(&box_with_its_corner_at([x, 30.0, 20.0]), 1.0);
        let body = read
            .unwrap_or_else(|unread| panic!("the box whose corner is at x {x}: {unread:?}"))
            .remove(0);
        let cut = body
            .difference(&post([8.0, 8.0], 3.0, -1.0, 21.0))
            .unwrap_or_else(|declined| panic!("the box whose corner is at x {x}: {declined:?}"));

        assert!(
            (cut.volume() - bored).abs() <= WITHIN,
            "the box whose corner is at x {x} encloses {} mm³ bored, not {bored}",
            cut.volume()
        );
    }

    for (at, edge) in [
        ([40.0025, 30.0, 20.0], 94),
        ([39.9975, 30.0, 20.0], 94),
        ([40.0025, 30.0, 20.001], 94),
        ([40.0025, 30.001, 20.0], 137),
        ([40.0, 30.003, 20.003], 102),
        ([40.02, 30.0, 20.0], 94),
    ] {
        for (unit, millimetres) in [("millimetres", 1.0), ("inches", 25.4), ("metres", 1e3)] {
            assert_eq!(
                step::read(&box_with_its_corner_at(at), millimetres).err(),
                Some(Unread::CornerOffItsEdges { edge }),
                "the box whose corner is at {at:?}, read in {unit}, is not refused by the edge \
                 that corner stands furthest off, or by the first of them where it stands as far \
                 off two: #94 along y, #102 along x, #137 upright"
            );
        }
    }
    for (unit, millimetres) in [("inches", 25.4), ("metres", 1e3)] {
        let read = step::read(&box_with_its_corner_at([40.0024, 30.0, 20.0]), millimetres);
        assert_eq!(
            read.err(),
            None,
            "the box whose corner is at x 40.0024 opens in millimetres and not in {unit}"
        );
    }
}

/// How an edge is broken: cut off by a flat set back as far on both of its
/// faces, or rounded off.
#[derive(Clone, Copy, Debug)]
enum Broken {
    Chamfered,
    Filleted,
}

const BROKEN: [Broken; 2] = [Broken::Chamfered, Broken::Filleted];

impl Broken {
    /// The edges broken in one step by the whole of `size`.
    fn along(self, body: &Body, edges: &[EdgeName], size: f64) -> Result<Body, Declined> {
        let (body, taken) = match self {
            Broken::Chamfered => {
                let made = body.chamfer_edges(edges, size)?;
                (made.body, made.taken)
            }
            Broken::Filleted => {
                let made = body.fillet_edges(edges, size)?;
                (made.body, made.taken)
            }
        };
        assert!(
            (taken - size).abs() <= 1e-9 * size,
            "the edges between the faces {:?} are {self:?} by {taken}, not by the {size} asked for",
            between(edges)
        );
        Ok(body)
    }

    /// The least size a square edge is broken by on a body whose places are
    /// told apart from `hair` on: the kernel takes a flat set back by four
    /// hairs or more, and a round that bows by as much from the flat between
    /// its two sides, which is 1 − √½ of its radius.
    fn least(self, hair: f64) -> f64 {
        match self {
            Broken::Chamfered => 4.0 * hair,
            Broken::Filleted => 4.0 * hair / (1.0 - std::f64::consts::FRAC_1_SQRT_2),
        }
    }

    /// What it takes of a square edge, by the length of it.
    fn takes(self, size: f64) -> f64 {
        match self {
            Broken::Chamfered => size * size / 2.0,
            Broken::Filleted => size * size * (1.0 - std::f64::consts::FRAC_PI_4),
        }
    }

    /// What two square edges meeting at a square corner, their third edge
    /// there left sharp, both take: the square of what one takes across, summed
    /// along the third.
    fn shared(self, size: f64) -> f64 {
        let cube = size * size * size;
        match self {
            Broken::Chamfered => cube / 3.0,
            Broken::Filleted => cube * (5.0 / 3.0 - std::f64::consts::FRAC_PI_2),
        }
    }
}

fn between(edges: &[EdgeName]) -> Vec<&[Vec<u32>; 2]> {
    edges.iter().map(|edge| &edge.between).collect()
}

/// Those of `edges` that end at `corner`, by the faces round it.
fn edges_at(corner: &VertexName, edges: &[EdgeName]) -> Vec<EdgeName> {
    (edges.iter())
        .filter(|edge| edge.between.iter().all(|side| corner.faces.contains(side)))
        .cloned()
        .collect()
}

/// What is wrong with a part broken along edges of it, which is to enclose no
/// less than `least` and no more than `most`. The volume of whatever a chamfer
/// or a fillet makes in this file is held here.
fn astray(made: &Body, [least, most]: [f64; 2]) -> Option<String> {
    if let Some(unsound) = unsound(made) {
        return Some(unsound);
    }
    let volume = made.volume();
    (!(least..=most).contains(&volume))
        .then(|| format!("encloses {volume} mm³, not between {least} and {most}"))
}

fn about(volume: f64) -> [f64; 2] {
    [volume - WITHIN, volume + WITHIN]
}

/// How far the box's corner is moved: nothing, as little as in the issue, then
/// up to nearly as far as the kernel takes.
const BOX_OFF: [f64; 8] = [0.0, 3e-8, 6e-8, 1e-7, 5e-5, 5e-4, 1e-3, 2e-3];

/// How close two places of the box are taken for one, its corner `off`: a
/// fifty-millionth of its reach, 40, or a hundredth more than twice what the
/// corner stands off the end face.
fn box_hair(off: f64) -> f64 {
    (2e-8 * 40.0_f64).max(2.02 * off)
}

/// The ways a corner is moved: along each axis, and askew to all three.
fn ways() -> [DVec3; 4] {
    [DVec3::X, DVec3::Y, DVec3::Z, DVec3::ONE.normalize()]
}

/// The wall of the box's hole.
const HOLE: u32 = 6;

/// Breaks the box, its corner off by each of [`BOX_OFF`], along all the edges
/// of each of `sets` in one step, by each size `sizes` gives for that much, and
/// holds what comes of it to the matter the plain box broken the same way
/// keeps, whether the step takes the corner away or leaves it, or to the
/// reason it is to be declined for.
fn box_broken(
    breaks: &[Broken],
    sets: impl Fn(&Body) -> Vec<Vec<EdgeName>>,
    sizes: impl Fn(Broken, f64) -> Vec<(f64, Result<(), Declined>)>,
) {
    let boxed = |off| {
        opened_alone(&box_with_its_corner_at([40.0 + off, 30.0, 20.0]))
            .unwrap_or_else(|unread| panic!("the box whose corner is {off:e} off: {unread:?}"))
    };
    let plain = boxed(0.0);
    let names = plain.edge_names();
    assert_eq!(names.len(), 14, "the box and its hole have fourteen edges");
    let sets = sets(&plain);
    let mut plain_broken = BTreeMap::new();
    let mut wrong = Vec::new();
    for off in BOX_OFF {
        let body = boxed(off);
        assert_eq!(
            body.edge_names(),
            names,
            "the edges of the box are named otherwise, its corner {off:e} off"
        );
        for how in breaks {
            for (size, expected) in sizes(*how, off) {
                for (rank, edges) in sets.iter().enumerate() {
                    let why = match (how.along(&body, edges, size), expected) {
                        (Ok(made), Ok(())) => {
                            let plain = plain_broken
                                .entry((*how as u8, size.to_bits(), rank))
                                .or_insert_with(|| {
                                    how.along(&plain, edges, size).unwrap_or_else(|declined| {
                                        panic!(
                                            "the plain box is not {how:?} by {size:e}: {declined:?}"
                                        )
                                    })
                                });
                            astray(&made, about(plain.volume()))
                        }
                        (Ok(_), Err(declined)) => Some(format!("is built, not {declined:?}")),
                        (Err(declined), Ok(())) => Some(format!("is declined: {declined:?}")),
                        (Err(declined), Err(expected)) => (declined != expected)
                            .then(|| format!("is declined for {declined:?}, not {expected:?}")),
                    };
                    wrong.extend(why.map(|why| {
                        format!(
                            "the box whose corner is {off:e} off, {how:?} by {size:.4e} between \
                             its faces {:?}, {why}",
                            between(edges)
                        )
                    }));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn each_edge_alone(body: &Body) -> Vec<Vec<EdgeName>> {
    let edges = body.edge_names().into_iter();
    edges.map(|edge| vec![edge]).collect()
}

/// The three edges of each of the box's eight corners, then its twelve edges.
fn each_corner_and_all_round(body: &Body) -> Vec<Vec<EdgeName>> {
    let mut edges = body.edge_names();
    edges.retain(|edge| !edge.between.iter().flatten().any(|face| *face == HOLE));
    assert_eq!(edges.len(), 12, "a box has twelve edges");
    let mut sets: Vec<Vec<EdgeName>> = (body.vertex_names().iter())
        .map(|corner| edges_at(corner, &edges))
        .collect();
    assert_eq!(
        sets.iter().map(Vec::len).collect::<Vec<_>>(),
        [3; 8],
        "a box has eight corners of three edges"
    );
    sets.push(edges);
    sets
}

#[test]
fn a_box_whose_corner_stands_off_its_edges_is_chamfered_and_rounded_along_each_of_them() {
    box_broken(&BROKEN, each_edge_alone, |_, _| {
        vec![(0.5, Ok(())), (3.0, Ok(()))]
    });
}

#[test]
fn a_box_whose_corner_stands_off_its_edges_is_chamfered_at_each_corner_and_all_round_in_one_step() {
    box_broken(&[Broken::Chamfered], each_corner_and_all_round, |_, _| {
        vec![(1.0, Ok(()))]
    });
}

#[test]
fn a_box_whose_corner_stands_off_its_edges_is_rounded_at_each_corner_and_all_round_in_one_step() {
    box_broken(&[Broken::Filleted], each_corner_and_all_round, |_, _| {
        vec![(1.0, Ok(()))]
    });
}

#[test]
fn the_least_chamfer_and_fillet_of_a_box_follow_how_far_its_corner_is_off() {
    box_broken(&BROKEN, each_edge_alone, |how, off| {
        let least = how.least(box_hair(off));
        vec![
            (0.95 * least, Err(Declined::Distance)),
            (1.05 * least, Ok(())),
        ]
    });
}

#[test]
fn a_plate_or_a_bar_whose_corners_stand_off_is_chamfered_and_rounded_round_its_square_end() {
    let mut wrong = Vec::new();
    for end in off_its_edges::square_ends() {
        let part = &end.part;
        let body = opened(part);
        let names = body.edge_names();
        for (between, length) in end.edges {
            let edge = [named(&names, between, part)];
            for how in BROKEN {
                let least = how.least(end.hair);
                let mut say = |size: f64, why: String| {
                    wrong.push(format!(
                        "{} {how:?} by {size:.4e} between its faces {between:?} {why}",
                        part.what
                    ));
                };
                for size in [1.05 * least, 0.5, 3.0] {
                    let why = match how.along(&body, &edge, size) {
                        Ok(made) => astray(&made, part.left_by(how.takes(size) * length)),
                        Err(declined) => Some(format!("is declined: {declined:?}")),
                    };
                    why.into_iter().for_each(|why| say(size, why));
                }
                let small = how.along(&body, &edge, 0.95 * least).err();
                if small != Some(Declined::Distance) {
                    say(0.95 * least, format!("comes to {small:?}, not to Distance"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The edge of `part` between two of its faces.
fn named(names: &[EdgeName], between: [u32; 2], part: &Part) -> EdgeName {
    (names.iter())
        .find(|name| name.between == between.map(|face| vec![face]))
        .unwrap_or_else(|| panic!("{} has no edge between {between:?}", part.what))
        .clone()
}

#[test]
fn a_plate_or_a_bar_whose_corners_stand_off_is_chamfered_and_rounded_along_several_edges_of_its_square_end()
 {
    let size = 1.0;
    let mut wrong = Vec::new();
    for end in off_its_edges::square_ends() {
        let part = &end.part;
        let body = opened(part);
        let names = body.edge_names();
        let tangent = (end.into_a_round).map(|between| named(&names, between, part));
        let round = (end.edges).map(|(between, length)| (named(&names, between, part), length));
        let all = round.clone().map(|(edge, _)| edge);
        let mut corners = body.vertex_names();
        corners.retain(|corner| corner.faces.contains(&vec![end.face]));
        let mut sets: Vec<Vec<EdgeName>> = (corners.iter())
            .map(|corner| edges_at(corner, &names))
            .collect();
        for set in &mut sets {
            set.retain(|edge| !tangent.contains(edge));
        }
        assert_eq!(
            sets.iter().map(Vec::len).collect::<Vec<_>>(),
            [2; 4],
            "{} has four corners at its square end, and one edge at each that runs into a round",
            part.what
        );
        sets.extend(all.iter().map(|left| {
            let others = all.iter().filter(|edge| *edge != left);
            others.cloned().collect()
        }));
        sets.push(all.to_vec());
        for edges in &sets {
            let length: f64 = (round.iter())
                .filter(|(edge, _)| edges.contains(edge))
                .map(|(_, length)| length)
                .sum();
            let mitred = (corners.iter())
                .filter(|corner| edges_at(corner, edges).len() == 2)
                .count();
            for how in BROKEN {
                let takes = how.takes(size) * length - how.shared(size) * mitred as f64;
                let why = match how.along(&body, edges, size) {
                    Ok(made) => astray(&made, part.left_by(takes)),
                    Err(declined) => Some(format!("is declined: {declined:?}")),
                };
                wrong.extend(why.map(|why| {
                    format!(
                        "{} {how:?} by {size} between its faces {:?} {why}",
                        part.what,
                        between(edges)
                    )
                }));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A part, and where the one corner of it stands that is moved: two of the
/// three edges that end there are of one sense, convex or concave, and the
/// third of the other.
struct Mixed {
    what: &'static str,
    part: Result<Body, Declined>,
    at: DVec3,
}

fn of_mixed_sense() -> [Mixed; 2] {
    [
        Mixed {
            what: "the foot of a block standing on a plate",
            part: cuboid([0.0; 3], [40.0, 30.0, 10.0])
                .union(&cuboid([10.0, 10.0, 10.0], [30.0, 20.0, 20.0])),
            at: DVec3::new(30.0, 20.0, 10.0),
        },
        Mixed {
            what: "the inner corner of an L's top",
            part: block().difference(&cuboid([20.0, 15.0, -1.0], [41.0, 31.0, 21.0])),
            at: DVec3::new(20.0, 15.0, 20.0),
        },
    ]
}

/// Breaks each part of [`of_mixed_sense`] along the three edges at its corner,
/// then along any two of them, the corner moved each of [`ways`] by the least
/// and by the most of [`BOX_OFF`], and holds what comes of it to the matter the
/// part with its corner in place keeps: every one of these steps takes the
/// corner away. A large size and a small one take turns from one way to the
/// next and from one set of edges to the next, so that every way and every set
/// meets both at either offset. Every size at every offset takes a quarter of a
/// minute and turns red for nothing more; the offsets between are the box's to
/// hold.
fn broken_at_a_corner_of_mixed_sense(how: Broken) {
    let sizes = [1.0, 0.1];
    let offs = [BOX_OFF[1], BOX_OFF[BOX_OFF.len() - 1]];
    let mut wrong = Vec::new();
    for Mixed { what, part, at } in of_mixed_sense() {
        let part = part.unwrap_or_else(|declined| panic!("no part with {what}: {declined:?}"));
        let moved = |by| {
            opened_alone(&with_its_corner_moved(&part, at, by))
                .unwrap_or_else(|unread| panic!("{what} moved by {by} does not open: {unread:?}"))
        };
        let plain = moved(DVec3::ZERO);
        let names = plain.edge_names();
        let corner = (plain.drawn_vertices().into_iter())
            .find(|vertex| vertex.point == at)
            .unwrap_or_else(|| panic!("{what} is not at {at}"));
        let all = edges_at(&corner.name, &names);
        let [one, other, third] = &all[..] else {
            panic!("{what} has {} edges, not three", all.len());
        };
        let pairs = [[one, other], [other, third], [third, one]].map(|pair| pair.map(Clone::clone));
        let sets: Vec<&[EdgeName]> = (pairs.iter().map(|pair| &pair[..]))
            .chain([&all[..]])
            .collect();
        let kept: Vec<[f64; 2]> = (sets.iter())
            .map(|edges| {
                sizes.map(|size| {
                    let made = how.along(&plain, edges, size).unwrap_or_else(|declined| {
                        panic!("{what}, in place, is not {how:?} by {size}: {declined:?}")
                    });
                    made.volume()
                })
            })
            .collect();
        for (turn, by) in
            (offs.iter()).flat_map(|off| ways().map(|way| way * *off).into_iter().enumerate())
        {
            let body = moved(by);
            assert_eq!(
                body.edge_names(),
                names,
                "the edges of the part with {what} are named otherwise, that corner moved by {by}"
            );
            for (rank, (edges, kept)) in sets.iter().zip(&kept).enumerate() {
                let which = (turn + rank) % sizes.len();
                let size = sizes[which];
                let why = match how.along(&body, edges, size) {
                    Ok(made) => astray(&made, about(kept[which])),
                    Err(declined) => Some(format!("is declined: {declined:?}")),
                };
                wrong.extend(why.map(|why| {
                    format!(
                        "{what}, moved by {:?}, {how:?} by {size} between its faces {:?}, {why}",
                        by.to_array(),
                        between(edges)
                    )
                }));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_corner_of_mixed_sense_that_stands_off_its_edges_is_chamfered_in_one_step() {
    broken_at_a_corner_of_mixed_sense(Broken::Chamfered);
}

#[test]
fn a_corner_of_mixed_sense_that_stands_off_its_edges_is_rounded_in_one_step() {
    broken_at_a_corner_of_mixed_sense(Broken::Filleted);
}

/// How far along x the corner of a block is moved, in millimetres.
const OFF: [f64; 2] = [1e-5, 1e-3];

fn opened_alone(text: &str) -> Result<Body, Unread> {
    step::read(text, 1.0).map(|mut bodies| bodies.remove(0))
}

/// What is wrong with a body made of the file whose corner is moved, against
/// the same made of the file as it was drawn: whatever that corner was off by,
/// its faces lie where they were drawn and hold the same matter.
fn strays(made: &Body, drawn: &Body) -> Option<String> {
    if let Some(unsound) = unsound(made) {
        return Some(unsound);
    }
    let [made, drawn] = [made, drawn].map(Body::volume);
    ((made - drawn).abs() > WITHIN)
        .then(|| format!("encloses {made} mm³, not the {drawn} of the block as it was drawn"))
}

/// Opens the file of each block whose feature is each number of `times` as
/// thin as its corner is off, and hands it to `wrong` to be judged.
fn none_is_lost(
    features: &[Feature],
    times: &[f64],
    wrong: impl Fn(&Written, Result<Body, Unread>) -> Option<String>,
) {
    let mut lost = Vec::new();
    for feature in features {
        for off in OFF {
            for thin in times.iter().map(|times| times * off) {
                let written = feature.written(thin, off);
                if let Some(why) = wrong(&written, opened_alone(&written.moved)) {
                    lost.push(format!(
                        "the block with {} {thin:.1e} thin, its corner {off:e} off, {why}",
                        feature.what
                    ));
                }
            }
        }
    }
    assert!(lost.is_empty(), "\n{}", lost.join("\n"));
}

fn refused(written: &Written, read: Result<Body, Unread>) -> Option<String> {
    let edge = written.edge;
    match read {
        Err(Unread::CornerOffItsEdges { edge: named }) if named == edge => None,
        Err(unread) => Some(format!("is refused by {unread:?}, not by its edge #{edge}")),
        Ok(body) => {
            let drawn = opened_alone(&written.drawn).expect("the block opens as it was drawn");
            let how = strays(&body, &drawn).unwrap_or("is right".to_owned());
            Some(format!(
                "is not refused by its edge #{edge}: it opens and {how}"
            ))
        }
    }
}

fn refused_or_right(written: &Written, read: Result<Body, Unread>) -> Option<String> {
    match read {
        Ok(body) => {
            let drawn = opened_alone(&written.drawn).expect("the block opens as it was drawn");
            strays(&body, &drawn).map(|how| format!("opens and {how}"))
        }
        refusal => refused(written, refusal),
    }
}

fn right_and_bored(written: &Written, read: Result<Body, Unread>) -> Option<String> {
    let body = match read {
        Ok(body) => body,
        Err(unread) => return Some(format!("does not open: {unread:?}")),
    };
    let drawn = opened_alone(&written.drawn).expect("the block opens as it was drawn");
    if let Some(how) = strays(&body, &drawn) {
        return Some(format!("opens and {how}"));
    }
    let [bored, expected] = [&body, &drawn].map(|body| body.difference(&clear_post()));
    let expected = expected.expect("the block is bored as it was drawn");
    match bored {
        Ok(bored) => strays(&bored, &expected).map(|how| format!("bored {how}")),
        Err(declined) => Some(format!("is not bored: {declined:?}")),
    }
}

#[test]
fn a_file_whose_corner_is_off_by_the_depth_of_a_real_step_is_refused() {
    none_is_lost(&PLAIN, &[1.0, 2.0, 3.0], refused);
}

/// Thinner than the slack a corner asks for, about it, and between it and
/// where two places a slack apart are told from one another.
const ABOUT_THE_SLACK: [f64; 6] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0];

#[test]
fn a_step_between_two_ovals_or_two_meets_as_deep_as_a_corner_is_off_is_never_lost() {
    none_is_lost(&LANDS, &ABOUT_THE_SLACK, refused_or_right);
}

#[test]
fn a_wall_thin_away_from_the_middle_of_its_faces_is_never_lost() {
    none_is_lost(&WALLS, &ABOUT_THE_SLACK, refused_or_right);
}

#[test]
fn a_thin_feature_beside_a_thick_one_of_the_same_face_is_never_lost() {
    none_is_lost(&BESIDE_A_THICK_ONE, &ABOUT_THE_SLACK, refused_or_right);
}

#[test]
fn a_feature_some_times_deeper_than_a_corner_is_off_is_kept_and_bored() {
    none_is_lost(&PLAIN, &[5.0, 20.0, 500.0], right_and_bored);
    for features in [&LANDS[..], &WALLS, &BESIDE_A_THICK_ONE] {
        none_is_lost(features, &[20.0, 500.0], right_and_bored);
    }
}

#[test]
fn every_fixture_that_opens_opens_as_the_same_body() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let mut written: Vec<String> = std::fs::read_dir(folder)
        .expect("the fixtures are in their folder")
        .map(|entry| entry.expect("a fixture has a name").file_name())
        .map(|name| name.into_string().expect("a fixture is named in letters"))
        .filter(|name| name.ends_with(".step") || name.ends_with(".stp"))
        .collect();
    written.sort();
    let mut held: Vec<&str> = (OPEN.iter().map(|fixture| fixture.name))
        .chain(DECLINED)
        .collect();
    held.sort();
    assert_eq!(
        written, held,
        "a STEP fixture is missing from step_reader/fixtures.rs, or is there twice"
    );

    let mut changed = Vec::new();
    for fixture in &OPEN {
        let bodies = match step::read(fixture.text, 1.0) {
            Ok(bodies) => bodies,
            Err(unread) => {
                changed.push(format!("{} does not open: {unread:?}", fixture.name));
                continue;
            }
        };
        let [body] = &bodies[..] else {
            changed.push(format!("{} opens as {} solids", fixture.name, bodies.len()));
            continue;
        };
        let counts = [
            body.faces_end(),
            body.edge_names().len(),
            body.vertex_names().len(),
        ];
        let volume = body.volume();
        if counts != fixture.counts || (volume - fixture.volume).abs() > 1e-12 * fixture.volume {
            changed.push(format!(
                "{} opens with {counts:?} faces, edges and corners and {volume} mm³, not {:?} and \
                 {}",
                fixture.name, fixture.counts, fixture.volume
            ));
        }
    }
    assert!(changed.is_empty(), "\n{}", changed.join("\n"));
}

/// The solid the file writes, read off its text alone: whole, and none of its
/// corners further off than it declares.
fn declaring_what_it_is_off_by(body: &Body, what: &str) -> String {
    let text = step::of(body, 1.0)
        .unwrap_or_else(|unwritten| panic!("{what} is not written: {unwritten:?}"));
    let solid = step_reader::read(&text)
        .unwrap_or_else(|why| panic!("{what} is not written as one exact solid: {why}"));
    assert!(
        solid.worst <= solid.uncertainty,
        "{what} is written with a corner {} off, declaring {}",
        solid.worst,
        solid.uncertainty
    );
    text
}

#[test]
fn a_part_whose_corners_stand_off_its_edges_written_to_step_reads_back_and_is_bored() {
    let parts = [
        off_its_edges::boxes_bored(),
        off_its_edges::plates_bored(),
        off_its_edges::bars_cut(),
    ];
    let mut parts: Vec<_> = parts.into_iter().flatten().collect();
    for (part, _) in &mut parts {
        part.text = declaring_what_it_is_off_by(&opened(part), &part.what);
        part.what += " written to STEP and read back,";
    }

    cut_and_joined(parts);
}

#[test]
fn a_box_far_off_its_edges_is_written_with_a_sound_one_and_both_read_back_and_are_bored() {
    let boxes = [("off", 40.0024), ("sound", 40.0)].map(|(what, x)| {
        let body = opened_alone(&box_with_its_corner_at([x, 30.0, 20.0])).expect("the box opens");
        declaring_what_it_is_off_by(&body, &format!("the {what} box"));
        (what, body)
    });
    let post = post([8.0, 8.0], 3.0, -1.0, 21.0);
    let [off, sound] = boxes;

    for written in [
        vec![off.clone()],
        vec![off.clone(), sound.clone()],
        vec![sound, off],
    ] {
        let order: Vec<&str> = written.iter().map(|(what, _)| *what).collect();
        let bodies: Vec<Body> = written.iter().map(|(_, body)| body.clone()).collect();
        let text = step::of_bodies(&bodies, 1.0).expect("the boxes are written");
        let read = step::read(&text, 1.0)
            .unwrap_or_else(|unread| panic!("{order:?} are not read back: {unread:?}"));
        assert_eq!(read.len(), bodies.len(), "{order:?}");
        for (what, (was, is)) in order.iter().zip(bodies.iter().zip(&read)) {
            let [was, is] = [was, is].map(|body| {
                let bored = body.difference(&post).unwrap_or_else(|declined| {
                    panic!("the {what} box of {order:?} is not bored: {declined:?}")
                });
                [body.volume(), bored.volume()]
            });
            assert!(
                was.iter()
                    .zip(is)
                    .all(|(was, is)| (was - is).abs() <= WITHIN),
                "the {what} box of {order:?} encloses {was:?} mm³ before and after it is bored, \
                 and {is:?} once read back"
            );
        }
    }
}

/// Nearly as far as the kernel takes a corner off: it asks for a slack of
/// 0.0048, twenty of which are nearly a tenth of a millimetre.
const NEARLY_TOO_FAR: f64 = 0.0024;

/// Takes each block's tools out of it, its corner off, and holds what is left
/// against the same block's with its corner where it was drawn.
fn bored_and_cut_as_drawn(blocks: impl IntoIterator<Item = Turned>) {
    let mut wrong = Vec::new();
    for turned in blocks {
        let what = turned.what;
        let block =
            (turned.block).unwrap_or_else(|declined| panic!("no block with {what}: {declined:?}"));
        let written = Written::of(&block, NEARLY_TOO_FAR);
        let [drawn, moved] = [&written.drawn, &written.moved].map(|text| {
            opened_alone(text)
                .unwrap_or_else(|unread| panic!("the block with {what} does not open: {unread:?}"))
        });
        for (by, tool) in &turned.tools {
            let expected = drawn.difference(tool).unwrap_or_else(|declined| {
                panic!("the block with {what}, its corner right, given {by}: {declined:?}")
            });
            let why = match moved.difference(tool) {
                Ok(made) => strays(&made, &expected),
                Err(declined) => Some(format!("is declined: {declined:?}")),
            };
            wrong.extend(why.map(|why| {
                format!("the block with {what}, its corner {NEARLY_TOO_FAR} off, given {by}, {why}")
            }));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_ball_or_a_ring_of_a_block_whose_corner_stands_off_is_bored_and_cut() {
    bored_and_cut_as_drawn(turned());
}

#[test]
fn round_faces_a_hair_apart_on_a_block_whose_corner_stands_off_are_bored_and_cut() {
    bored_and_cut_as_drawn(crossed());
}
