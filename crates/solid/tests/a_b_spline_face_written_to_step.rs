//! A body with faces on B-spline surfaces is written to STEP, each surface as
//! it was read, and the file is read again: by the kernel, and by the reader of
//! `step_reader`, which evaluates the surfaces itself.
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is the export.
//! - The bulging box, the domed cube and the rounded box are written, read and
//!   written again: the same bodies, checked by a reader of STEP that is not the
//!   kernel's —
//!   `each_solid_with_a_free_form_face_is_written_read_and_written_again_the_same`;
//!   the surface is written as it was read, weights included, whichever way it
//!   runs and wherever its knots are —
//!   `a_b_spline_surface_is_written_with_the_poles_the_weights_and_the_knots_it_was_read_with`;
//!   in the unit of the file —
//!   `a_free_form_part_drawn_in_another_unit_is_written_in_millimetres`; beside
//!   a part without one —
//!   `a_file_of_two_solids_holds_the_free_form_one_beside_the_other`
//! - a section filled on its triangles is a drawing, and is not written —
//!   `the_filled_section_of_a_free_form_part_is_not_written_and_says_it_is_faceted`

mod patches;
mod step_reader;

use std::f64::consts::PI;

use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::brep::Scale;
use larissa_solid::step::{self, Unwritten};
use patches::draft::Unit;
use patches::{
    BULGE_AREA, BULGING_BOX_VOLUME, DOMED_CUBE_VOLUME, Patch, ROUND_AREA, ROUNDED_BOX_VOLUME,
    box_with_a_top, bulging_box, domed_cube, prism, rounded_box, the_bulge, the_bulge_in_pieces,
    the_round,
};

/// How far apart two measures of one body may stand, relative to their size.
const EXACT: f64 = 1e-9;

/// How far a number may move by being read in one unit and written in another,
/// in millimetres.
const ROUNDED: f64 = 1e-12;

/// A file, the surfaces it holds, and what its solid encloses and measures.
struct Case {
    what: &'static str,
    text: String,
    patches: Vec<Patch>,
    faces: usize,
    volume: f64,
    area: f64,
}

fn opened(text: &str, millimetres: f64, what: &str) -> Body {
    let mut bodies = step::read(text, millimetres)
        .unwrap_or_else(|unread| panic!("{what} does not open: {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what} is read as several solids");
    bodies.remove(0)
}

fn written(body: &Body, millimetres: f64, what: &str) -> String {
    step::of(body, millimetres).unwrap_or_else(|unwritten| panic!("{what}: {unwritten:?}"))
}

fn the_dome() -> Patch {
    let row = |x: f64| {
        [0.0, 20.0, 40.0]
            .map(|y| DVec3::new(x, y, if x == 20.0 && y == 20.0 { 50.0 } else { 40.0 }))
            .to_vec()
    };
    let weights = vec![vec![1.0; 3], vec![1.0, 2.0, 1.0], vec![1.0; 3]];
    Patch::bezier(vec![row(0.0), row(20.0), row(40.0)]).weighing(weights)
}

fn the_three_solids() -> [Case; 3] {
    let size = DVec2::new(30.0, 20.0);
    let end = ROUNDED_BOX_VOLUME / 30.0;
    [
        Case {
            what: "the bulging box",
            text: bulging_box(),
            patches: vec![the_bulge(size, 0.0, -5.0), the_bulge(size, 10.0, 5.0)],
            faces: 6,
            volume: BULGING_BOX_VOLUME,
            area: 1000.0 + 2.0 * BULGE_AREA,
        },
        Case {
            what: "the domed cube",
            text: domed_cube(),
            patches: vec![the_dome()],
            faces: 12,
            volume: DOMED_CUBE_VOLUME,
            area: 5.0 * 1600.0 + 600.0 + 1_640.520_470_744_667,
        },
        rounded("the rounded box", the_round(), end),
    ]
}

fn rounded(what: &'static str, round: Patch, end: f64) -> Case {
    Case {
        what,
        text: rounded_box(Unit::Millimetres, &round),
        patches: vec![round],
        faces: 7,
        volume: ROUNDED_BOX_VOLUME,
        area: ROUND_AREA + 2.0 * end + 30.0 * (6.0 + 10.0 + 16.0 + 20.0),
    }
}

fn a_box_under(what: &'static str, top: Patch, area: f64, volume: f64) -> Case {
    Case {
        what,
        text: box_with_a_top(&top),
        patches: vec![top],
        faces: 6,
        volume,
        area: 1600.0 + area,
    }
}

fn is_near(read: f64, expected: f64) -> bool {
    (read - expected).abs() <= EXACT * expected.abs()
}

/// Whether the reader found `patch` written pole for pole, weight for weight
/// and knot for knot, its lengths within `within`.
fn holds(solid: &step_reader::Solid, patch: &Patch, within: f64) -> bool {
    solid.patches.iter().any(|read| {
        read.degrees == patch.degrees
            && read.knots == patch.knots
            && read.weights == patch.weights
            && read.poles.len() == patch.poles.len()
            && (read.poles.iter().zip(&patch.poles)).all(|(read, written)| {
                read.len() == written.len()
                    && (read.iter().zip(written))
                        .all(|(read, written)| read.distance(*written) <= within)
            })
    })
}

/// The file as the reader finds it, on its own evaluation: closed, each loop on
/// its face, its surfaces those the part was read with, and of the measures of
/// the case, `scale` times as large.
#[track_caller]
fn is_read_as(text: &str, case: &Case, scale: f64) -> step_reader::Solid {
    let what = case.what;
    let solid = step_reader::read(text)
        .unwrap_or_else(|fault| panic!("{what} does not read back: {fault}\n{text}"));
    assert_eq!(solid.metres_per_unit, 1e-3, "{what} is not in millimetres");
    let reach = solid.low.abs().max(solid.high.abs()).max_element() * 1.5;
    let kernel = Scale::HAIR * Scale::of(reach).eps();
    assert!(
        solid.uncertainty <= kernel && solid.worst <= solid.uncertainty,
        "{what}: a loop stands {} off its face, the file declares {}, the kernel {kernel}",
        solid.worst,
        solid.uncertainty
    );
    assert_eq!(solid.faces, case.faces, "{what}");
    let (volume, area) = (case.volume * scale.powi(3), case.area * scale.powi(2));
    assert!(
        is_near(solid.volume, volume) && is_near(solid.area, area),
        "{what} is written as {} mm³ under {} mm², not {volume} under {area}",
        solid.volume,
        solid.area
    );
    assert_eq!(solid.patches.len(), case.patches.len(), "{what}");
    for patch in &case.patches {
        let patch = patch.clone().mapped(|pole| pole * scale);
        assert!(
            holds(&solid, &patch, ROUNDED * reach),
            "{what}: {:?} is written as {:?}",
            patch.poles,
            solid.patches
        );
    }
    solid
}

/// The two bodies' faces, measures and boxes, face for face.
#[track_caller]
fn are_the_same(one: &Body, other: &Body, what: &str) {
    let faces = |body: &Body| -> Vec<(bool, f64)> {
        let mut faces: Vec<(bool, f64)> = (0..body.faces_end())
            .filter(|&face| body.has_face(face))
            .map(|face| {
                let area = body.area_of(face).expect("a face has an area");
                (body.is_flat(face), area)
            })
            .collect();
        faces.sort_by(|one, other| one.1.total_cmp(&other.1));
        faces
    };
    let (read, again) = (faces(one), faces(other));
    assert!(
        read.len() == again.len()
            && (read.iter().zip(&again))
                .all(|(read, again)| read.0 == again.0 && is_near(again.1, read.1)),
        "{what} has faces of {read:?} mm², and once written {again:?}"
    );
    assert!(
        is_near(other.volume(), one.volume()),
        "{what} encloses {} mm³, and once written {}",
        one.volume(),
        other.volume()
    );
    let [(low, high), (low_again, high_again)] =
        [one, other].map(|body| body.bounds().expect("the body holds matter"));
    assert!(
        low.distance(low_again) <= 1e-9 * high.length()
            && high.distance(high_again) <= 1e-9 * high.length(),
        "{what} spans {low} to {high}, and once written {low_again} to {high_again}"
    );
    assert_eq!(
        (one.drawn_edges().len(), one.drawn_vertices().len()),
        (other.drawn_edges().len(), other.drawn_vertices().len()),
        "{what} has not the edges and vertices it had"
    );
}

/// Read, written, read and written again, each file and each body held to what
/// the part was.
#[track_caller]
fn goes_round(case: &Case) {
    let what = case.what;
    let body = opened(&case.text, 1.0, what);

    let once = written(&body, 1.0, what);
    is_read_as(&once, case, 1.0);
    let read = opened(&once, 1.0, what);
    assert!(read.is_exact(), "{what} is read back on the flats");
    are_the_same(&body, &read, what);

    let twice = written(&read, 1.0, what);
    is_read_as(&twice, case, 1.0);
    are_the_same(&read, &opened(&twice, 1.0, what), what);
}

#[test]
fn each_solid_with_a_free_form_face_is_written_read_and_written_again_the_same() {
    for case in the_three_solids() {
        goes_round(&case);
    }
}

#[test]
fn a_b_spline_surface_is_written_with_the_poles_the_weights_and_the_knots_it_was_read_with() {
    let end = 200.0 - (16.0 - 4.0 * PI);
    let size = DVec2::new(30.0, 20.0);
    let bulge = || the_bulge(size, 10.0, 5.0);
    let raised = 6000.0 + 5.0 * 600.0 / 9.0;
    let heavier: Vec<Vec<f64>> = (the_round().weights.expect("the round is rational"))
        .iter()
        .map(|row| row.iter().map(|weight| weight * 3.7).collect())
        .collect();
    for case in [
        rounded("the round transposed", the_round().transposed(), end),
        rounded("the round reversed", the_round().reversed(), end),
        rounded("the round unclamped", the_round().unclamped(), end),
        rounded("the round weighed 3.7", the_round().weighing(heavier), end),
        a_box_under(
            "the bulge transposed",
            bulge().transposed(),
            BULGE_AREA,
            raised,
        ),
        a_box_under("the bulge reversed", bulge().reversed(), BULGE_AREA, raised),
        a_box_under(
            "the bulge in pieces",
            the_bulge_in_pieces(),
            BULGE_AREA,
            raised,
        ),
        a_box_under(
            "the bulge in pieces transposed",
            the_bulge_in_pieces().transposed(),
            BULGE_AREA,
            raised,
        ),
        a_box_under(
            "the bulge weighed one all over",
            bulge().weighing(vec![vec![1.0; 3]; 3]),
            BULGE_AREA,
            raised,
        ),
    ] {
        goes_round(&case);
    }
}

#[test]
fn a_free_form_part_drawn_in_another_unit_is_written_in_millimetres() {
    for case in the_three_solids() {
        // A part whose unit is 2.5 mm reads the file's millimetres into it.
        let body = opened(&case.text, 2.5, case.what);
        is_read_as(&written(&body, 2.5, case.what), &case, 1.0);
        is_read_as(&written(&body, 5.0, case.what), &case, 2.0);
    }
    let inches = opened(
        &rounded_box(Unit::Inches, &the_round()),
        1.0,
        "the rounded box in inches",
    );
    let end = ROUNDED_BOX_VOLUME / 30.0;
    let case = rounded("the rounded box in inches", the_round(), end);
    is_read_as(&written(&inches, 1.0, case.what), &case, 1.0);
}

#[test]
fn a_file_of_two_solids_holds_the_free_form_one_beside_the_other() {
    let bulging = opened(&bulging_box(), 1.0, "the bulging box");
    let base = [(50.0, 0.0), (60.0, 0.0), (60.0, 10.0), (50.0, 10.0)].map(DVec2::from);
    let flat = opened(
        &prism(Unit::Millimetres, &base, 10.0, [None, None]),
        1.0,
        "the plain block",
    );

    let text = step::of_bodies(&[bulging.clone(), flat.clone()], 1.0)
        .unwrap_or_else(|unwritten| panic!("the two are not written: {unwritten:?}"));

    let read = step::read(&text, 1.0).unwrap_or_else(|unread| panic!("not read: {unread:?}"));
    assert_eq!(read.len(), 2);
    are_the_same(&bulging, &read[0], "the bulging box");
    are_the_same(&flat, &read[1], "the plain block");
}

#[test]
fn the_filled_section_of_a_free_form_part_is_not_written_and_says_it_is_faceted() {
    let half = opened(&bulging_box(), 1.0, "the bulging box").behind(DVec3::Y, 10.0);

    assert!(half.is_closed(), "the section is not filled");
    assert_eq!(step::of(&half, 1.0), Err(Unwritten::Faceted));
}
