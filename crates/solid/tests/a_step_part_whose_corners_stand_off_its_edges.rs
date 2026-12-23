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
//!   and the volume is the plain box's within the offset. Read as: the plain
//!   box's and the pyramid the corner raises on the end face it is pulled out
//!   of, a third of that face times the offset. The two boxes built before,
//!   `#96` at `40.` and at `40.00000003`, stay so —
//!   `a_box_whose_corner_stands_a_hair_off_its_edges_is_bored`; and so is a
//!   step at the corner's edges or at the corner itself —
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
//!   `a_file_whose_corner_is_past_the_cap_is_refused_naming_its_edge`; and the
//!   cap follows the part's own features, a step or a wall as thin as its
//!   corners are off being lost otherwise —
//!   `a_file_whose_corner_is_off_by_the_depth_of_a_real_step_is_refused`,
//!   `a_step_between_two_ovals_or_two_meets_as_deep_as_a_corner_is_off_is_never_lost`,
//!   `a_wall_thin_away_from_the_middle_of_its_faces_is_never_lost`,
//!   `a_thin_feature_beside_a_thick_one_of_the_same_face_is_never_lost`. A
//!   feature some times deeper than the corner is off is no reason to refuse —
//!   `a_feature_some_times_deeper_than_a_corner_is_off_is_kept_and_bored`. The
//!   blocks they are cut in are built in `step_reader/thin_features.rs`
//! - Every fixture that opens today opens as the same body —
//!   `every_fixture_that_opens_opens_as_the_same_body`: its faces, its edges,
//!   its corners and the matter it encloses, `step_reader/fixtures.rs` holding
//!   what each opened as before. That none is given a slack, and so is laid as
//!   it was, is held in `src/step/tests.rs`, which sees the tolerance a body is
//!   laid at. Read with one exception, named there: `nist_ctc_03_asme1_rc.stp`
//!   writes its own corners off its edges, ten times what a part of its reach
//!   allows, so it is given a slack; its faces and its volume are the same,
//!   the triangles it is drawn by are not
//! - decided on the way: such a body is written to STEP declaring how far its
//!   corners stand off, since the file would be refused when read back
//!   otherwise —
//!   `a_part_whose_corners_stand_off_its_edges_written_to_step_reads_back_and_is_bored`,
//!   `a_box_far_off_its_edges_is_written_with_a_sound_one_and_both_read_back_and_are_bored`
//! - decided on the way: such a body keeps its slack in the geometry cache,
//!   one of no slack is written there as it always was, and the refusal is told
//!   by a sentence of its own — no test: here, each being held beside what
//!   writes it, `crates/part/tests/an_exact_body_comes_back_from_json.rs` and
//!   `crates/app/src/wording/part_file/tests.rs`; the scale by itself is held
//!   in `src/brep/scale/tests.rs`

mod step_reader;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Loop};

use step_reader::fixtures::{DECLINED, OPEN};
use step_reader::off_its_edges::{self, Part, Step, Tool};
use step_reader::thin_features::{
    BESIDE_A_THICK_ONE, Feature, LANDS, PLAIN, WALLS, Written, clear_post, post,
};

/// How close two volumes worked out apart are to come.
const WITHIN: f64 = 1e-6;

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

/// The three edges of the box ending at its corner: #94 along y, #102 along x
/// and #137 upright. The one refused by is the one the corner stands furthest
/// off, the first of them where it stands as far off two.
#[test]
fn a_file_whose_corner_is_past_the_cap_is_refused_naming_its_edge() {
    let bored = (40.0 * 30.0 - std::f64::consts::PI * (36.0 + 9.0)) * 20.0;
    for x in [40.0024, 40.002475] {
        let read = step::read(&box_with_its_corner_at([x, 30.0, 20.0]), 1.0);
        let body = read
            .unwrap_or_else(|unread| panic!("the box whose corner is at x {x}: {unread:?}"))
            .remove(0);
        let cut = body
            .difference(&post([8.0, 8.0], 3.0, -1.0, 21.0))
            .unwrap_or_else(|declined| panic!("the box whose corner is at x {x}: {declined:?}"));

        let expected = bored + 30.0 * 20.0 * (x - 40.0) / 3.0;
        assert!(
            (cut.volume() - expected).abs() <= WITHIN,
            "the box whose corner is at x {x} encloses {} mm³ bored, not {expected}",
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
                 that corner stands furthest off"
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

/// How far along x the corner of a block is moved, in millimetres.
const OFF: [f64; 2] = [1e-5, 1e-3];

fn opened_alone(text: &str) -> Result<Body, Unread> {
    step::read(text, 1.0).map(|mut bodies| bodies.remove(0))
}

/// What is wrong with a body made of the file whose corner is moved, against
/// the same made of the file as it was drawn: whatever that corner was off by,
/// it stands where the file writes it or where its faces meet, and nothing
/// else of the block has moved.
fn strays(made: &Body, drawn: &Body, written: &Written) -> Option<String> {
    let triangles = made.triangles();
    if let Err(open) = closed(&triangles) {
        return Some(format!("is not closed: {open:?}"));
    }
    if let Err(crossed) = uncrossed(&triangles) {
        return Some(format!("crosses itself: {crossed:?}"));
    }
    let [made, drawn] = [made, drawn].map(Body::volume);
    let held = [drawn, drawn + written.raised]
        .iter()
        .any(|expected| (made - expected).abs() <= WITHIN);
    (!held).then(|| {
        format!(
            "encloses {made} mm³, neither the {drawn} drawn nor that and the {} its corner raises",
            written.raised
        )
    })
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
            let how = strays(&body, &drawn, written).unwrap_or("is right".to_owned());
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
            strays(&body, &drawn, written).map(|how| format!("opens and {how}"))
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
    if let Some(how) = strays(&body, &drawn, written) {
        return Some(format!("opens and {how}"));
    }
    let [bored, expected] = [&body, &drawn].map(|body| body.difference(&clear_post()));
    let expected = expected.expect("the block is bored as it was drawn");
    match bored {
        Ok(bored) => strays(&bored, &expected, written).map(|how| format!("bored {how}")),
        Err(declined) => Some(format!("is not bored: {declined:?}")),
    }
}

/// Up to three times as deep as the corner is off, one and a half the slack it
/// asks for.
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

/// Each fixture opens as the one body it opened as before a body could carry a
/// slack: as many faces, edges and corners, and the same matter but for its
/// rounding.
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

/// The corner is off by nearly as much as the kernel takes, a thousand times
/// what a sound box of that reach declares: the file is refused when it is
/// read back unless it says so, whichever of the two is written first.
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
