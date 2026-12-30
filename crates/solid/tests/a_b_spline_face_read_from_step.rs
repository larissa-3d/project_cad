//! A STEP solid with faces on B-spline surfaces opens as one exact body, each
//! of its files written by hand here and held to a closed form.
//!
//! Closes #1457.
//! - A box of 30 by 20 by 10 whose top and bottom bulge opens with 6 faces and
//!   a volume of 6666.6667; its bulge measures 604.78528 in area and stands
//!   1.25 above the box —
//!   `a_box_whose_top_and_bottom_bulge_opens_exact`; its bulge written in many
//!   pieces at uneven knots, it is the same body, so that the work a patch may
//!   ask for is no reason to decline an ordinary one —
//!   `a_bulge_written_in_many_pieces_at_uneven_knots_opens_as_the_same_body`
//! - A 40 cube with a rational dome opens with a volume of 65686.10847 — no
//!   test: here; held in
//!   `crates/solid/tests/a_part_other_cad_programs_wrote_reads_from_step.rs` by
//!   `a_cube_whose_top_is_a_rational_dome_opens_exact`, on the file whose
//!   decline it asserted until now
//! - A box with one long edge rounded by a rational patch opens with a volume
//!   of 5896.99112, and as the same body with the patch transposed, reversed,
//!   with unclamped knots, or in inches —
//!   `a_box_rounded_by_a_rational_patch_opens_exact`,
//!   `a_rounding_patch_written_otherwise_or_in_inches_opens_as_the_same_body`
//! - Closed, creased, folded, pointed, a weight of nought, a wrong count, no
//!   area, too much work: each is declined by its name, and no broken file
//!   panics — no test: here; held in
//!   `crates/solid/tests/a_step_face_on_a_b_spline_surface_not_held_is_declined_by_its_name.rs`,
//!   for what is written badly in
//!   `crates/solid/tests/a_b_spline_surface_written_badly_in_a_step_file_is_malformed_and_never_panics.rs`,
//!   and, for the edges standing off such a face, in
//!   `crates/solid/tests/an_edge_standing_off_its_b_spline_face_declines_the_step_solid.rs`
//! - The part is measured, picked, placed in an assembly, saved and reopened —
//!   its areas, its lengths and its distances are read, and a line meets it
//!   where it is — `a_bulge_and_a_round_are_measured_and_met_where_they_are`;
//!   an assembly's file places it twice —
//!   `a_bulging_box_an_assembly_places_twice_opens_twice_where_it_is_placed`;
//!   saved and reopened, in
//!   `crates/part/tests/a_reference_with_a_b_spline_face_reopens.rs`; picked in
//!   the view, in `crates/app/tests/an_imported_b_spline_face_is_measured.rs`
//! - found in review: a surface written as a complex instance with its knots and
//!   no weights is not rational, and opens as the simple form does —
//!   `a_bulge_written_as_a_complex_instance_without_weights_opens_as_the_same_body`
//! - found in review: a part with a face on such a surface is not written to
//!   STEP yet, and is refused for that by a name of its own —
//!   `a_body_with_a_b_spline_face_is_not_written_to_step_and_says_it_is_a_free_form`
//! - What the application says of the surfaces it reads is true again — no
//!   test: here; held in `crates/app/src/wording/part_file/tests.rs`
//!
//! What must not break: every STEP file that opens today opens as the same
//! body, and every other decline keeps its name —
//! `crates/solid/tests/every_step_fixture_opens_as_the_body_it_was.rs`.

mod measuring;
mod patches;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::step::{self, Unwritten};
use larissa_solid::{Body, Element};

use measuring::{edge_through, reads, vertex_at};
use patches::draft::Unit;
use patches::{
    BULGE_AREA, BULGING_BOX_VOLUME, Patch, ROUND_AREA, ROUNDED_BOX_VOLUME, box_with_a_top,
    bulging_box, rounded_box, the_round,
};

/// How far apart two measures of one body may stand, relative to their size.
const EXACT: f64 = 1e-9;

fn opened(text: &str, what: &str) -> Body {
    let mut bodies =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("{what} does not open: {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what} is read as several solids");
    let body = bodies.remove(0);
    assert!(body.is_exact(), "{what} is on the flats, not exact");
    body
}

fn areas(body: &Body) -> Vec<f64> {
    let mut areas: Vec<f64> = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .map(|face| body.area_of(face).expect("a face has an area"))
        .collect();
    areas.sort_by(f64::total_cmp);
    areas
}

fn is_near(read: f64, expected: f64) -> bool {
    (read - expected).abs() <= EXACT * expected.abs()
}

/// Held to its faces' areas, its volume and its box from the origin to `high`,
/// or from `low`.
#[track_caller]
fn is_the_body(body: &Body, what: &str, volume: f64, faces: &[f64], (low, high): (DVec3, DVec3)) {
    let read = areas(body);
    let mut expected = faces.to_vec();
    expected.sort_by(f64::total_cmp);
    assert!(
        read.len() == expected.len()
            && (read.iter().zip(&expected)).all(|(&read, &expected)| is_near(read, expected)),
        "{what} has faces of {read:?} mm², not {expected:?}"
    );
    assert!(
        is_near(body.volume(), volume),
        "{what} encloses {} mm³, not {volume}",
        body.volume()
    );
    let (read_low, read_high) = body.bounds().expect("the body holds matter");
    assert!(
        read_low.distance(low) <= 1e-6 && read_high.distance(high) <= 1e-6,
        "{what} spans {read_low} to {read_high}, not {low} to {high}"
    );
}

#[test]
fn a_box_whose_top_and_bottom_bulge_opens_exact() {
    let body = opened(&bulging_box(), "the bulging box");

    is_the_body(
        &body,
        "the bulging box",
        BULGING_BOX_VOLUME,
        &[200.0, 200.0, 300.0, 300.0, BULGE_AREA, BULGE_AREA],
        (DVec3::new(0.0, 0.0, -1.25), DVec3::new(30.0, 20.0, 11.25)),
    );
}

/// The top's bulge cut at knots of its own each way, twelve pieces by nine,
/// the pole of a quadratic between two knots being its blossom there.
fn the_bulge_in_pieces() -> Patch {
    let inner = [
        vec![
            0.02, 0.11, 0.17, 0.3, 0.31, 0.45, 0.58, 0.66, 0.8, 0.93, 0.99,
        ],
        vec![0.1, 0.25, 0.26, 0.5, 0.61, 0.7, 0.9, 0.95],
    ];
    let knots = inner.map(|inner| {
        let once = inner.into_iter().map(|knot| (knot, 1));
        std::iter::once((0.0, 3))
            .chain(once)
            .chain([(1.0, 3)])
            .collect::<Vec<(f64, usize)>>()
    });
    let between = |knots: &[(f64, usize)]| -> Vec<(f64, f64)> {
        let each: Vec<f64> = (knots.iter())
            .flat_map(|&(knot, count)| vec![knot; count])
            .collect();
        (1..each.len() - 2)
            .map(|at| (each[at], each[at + 1]))
            .collect()
    };
    let place = |(s, t): (f64, f64)| (s + t) / 2.0;
    let lift = |(s, t): (f64, f64)| s * (1.0 - t) + t * (1.0 - s);
    let [first, second] = [0, 1].map(|way| between(&knots[way]));
    let poles = (first.iter())
        .map(|&u| {
            (second.iter())
                .map(|&v| {
                    let across = DVec2::new(30.0 * place(u), 20.0 * place(v));
                    across.extend(10.0 + 5.0 * lift(u) * lift(v))
                })
                .collect()
        })
        .collect();
    Patch {
        degrees: [2, 2],
        poles,
        weights: None,
        knots,
    }
}

#[test]
fn a_bulge_written_in_many_pieces_at_uneven_knots_opens_as_the_same_body() {
    let body = opened(
        &box_with_a_top(&the_bulge_in_pieces()),
        "the bulge in pieces",
    );

    is_the_body(
        &body,
        "the bulge in pieces",
        6000.0 + 5.0 * 600.0 / 9.0,
        &[200.0, 200.0, 300.0, 300.0, 600.0, BULGE_AREA],
        (DVec3::ZERO, DVec3::new(30.0, 20.0, 11.25)),
    );
}

#[track_caller]
fn is_the_rounded_box(text: &str, what: &str) {
    let end = 200.0 - (16.0 - 4.0 * PI);
    is_the_body(
        &opened(text, what),
        what,
        ROUNDED_BOX_VOLUME,
        &[
            ROUND_AREA,
            end,
            end,
            30.0 * 6.0,
            30.0 * 10.0,
            30.0 * 16.0,
            30.0 * 20.0,
        ],
        (DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0)),
    );
}

#[test]
fn a_box_rounded_by_a_rational_patch_opens_exact() {
    is_the_rounded_box(
        &rounded_box(Unit::Millimetres, &the_round()),
        "the rounded box",
    );
}

#[test]
fn a_rounding_patch_written_otherwise_or_in_inches_opens_as_the_same_body() {
    let millimetres = Unit::Millimetres;
    for (what, unit, round) in [
        ("transposed", millimetres, the_round().transposed()),
        ("reversed", millimetres, the_round().reversed()),
        (
            "transposed then reversed",
            millimetres,
            the_round().transposed().reversed(),
        ),
        ("with unclamped knots", millimetres, the_round().unclamped()),
        (
            "with unclamped knots, transposed",
            millimetres,
            the_round().unclamped().transposed(),
        ),
        ("in inches", Unit::Inches, the_round()),
        ("in inches, reversed", Unit::Inches, the_round().reversed()),
    ] {
        is_the_rounded_box(
            &rounded_box(unit, &round),
            &format!("the rounded box, its patch written {what}"),
        );
    }
}

/// The bulge is met at the middle of its top, a quarter of its middle pole's
/// rise up, and the round at the middle of its turn.
#[test]
fn a_bulge_and_a_round_are_measured_and_met_where_they_are() {
    let bulging = opened(&bulging_box(), "the bulging box");
    let rounded = opened(
        &rounded_box(Unit::Millimetres, &the_round()),
        "the rounded box",
    );
    let lean = DVec3::new(0.0, 1.0, -1.0).normalize();
    let axis = DVec3::new(12.0, 4.0, 6.0);

    for (what, body, from, along, away, area) in [
        (
            "the bulge",
            &bulging,
            DVec3::new(15.0, 10.0, 50.0),
            DVec3::NEG_Z,
            38.75,
            BULGE_AREA,
        ),
        (
            "the round",
            &rounded,
            axis - lean * 20.0,
            lean,
            16.0,
            ROUND_AREA,
        ),
    ] {
        let hit = (body.ray_hit(from, along))
            .unwrap_or_else(|| panic!("a line down onto {what} meets nothing"));
        // The hand is told by the triangles, a drawing's tolerance off.
        assert!(
            (hit.distance - away).abs() <= 0.05 && hit.normal.dot(along) < -0.99,
            "{what} is met {} mm away facing {}, not {away} mm away facing back",
            hit.distance,
            hit.normal
        );
        let read = body.area_of(hit.face);
        assert!(
            read.is_some_and(|read| is_near(read, area)),
            "{what} measures {read:?} mm², not {area}"
        );
    }

    let rim = edge_through(&bulging, DVec3::new(15.0, 0.0, 10.0));
    let corner = vertex_at(&bulging, DVec3::new(30.0, 20.0, 0.0));
    let arc = edge_through(&rounded, axis.with_x(30.0) - lean * 4.0);
    let post = edge_through(&rounded, DVec3::new(30.0, 20.0, 5.0));
    for (what, read, expected) in [
        (
            "the length of the bulge's rim",
            bulging.length_of(&rim.name),
            30.0,
        ),
        (
            "how far a corner is from that rim",
            bulging.distance_between(&Element::Vertex(corner.name), &Element::Edge(rim.name)),
            500.0_f64.sqrt(),
        ),
        (
            "the length of the round's end",
            rounded.length_of(&arc.name),
            TAU,
        ),
        (
            "how far the round's end is from the back",
            rounded.distance_between(&Element::Edge(arc.name), &Element::Edge(post.name)),
            16.0,
        ),
    ] {
        assert!(
            reads(read, expected),
            "{what} reads {read:?}, not {expected}"
        );
    }
}

/// The bulging box, its representation placed twice in an assembly's: forty
/// along X, and turned a quarter about Z.
fn an_assembly_of_two() -> String {
    let text = bulging_box();
    let line = (text.lines())
        .find(|line| line.contains("=ADVANCED_BREP_SHAPE_REPRESENTATION("))
        .expect("the solid's representation");
    let (head, context) = line.rsplit_once(",#").expect("its context");
    let context = context.trim_end_matches(");");
    let (part, _) = line.split_once('=').expect("its number");
    let placed = head.replacen("(#", "(#9004,#", 1);
    let assembled = format!(
        "{placed},#{context});\n\
         #9001=CARTESIAN_POINT('',(0.,0.,0.));\n#9002=DIRECTION('',(0.,0.,1.));\n\
         #9003=DIRECTION('',(1.,0.,0.));\n#9004=AXIS2_PLACEMENT_3D('',#9001,#9002,#9003);\n\
         #9005=CARTESIAN_POINT('',(40.,0.,0.));\n#9006=DIRECTION('',(0.,1.,0.));\n\
         #9007=AXIS2_PLACEMENT_3D('',#9005,#9002,#9003);\n\
         #9008=AXIS2_PLACEMENT_3D('',#9001,#9002,#9006);\n\
         #9009=SHAPE_REPRESENTATION('',(#9007,#9008),#{context});\n\
         #9010=ITEM_DEFINED_TRANSFORMATION('','',#9004,#9007);\n\
         #9011=ITEM_DEFINED_TRANSFORMATION('','',#9004,#9008);\n\
         #9012=(REPRESENTATION_RELATIONSHIP('','',{part},#9009)\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#9010)\
         SHAPE_REPRESENTATION_RELATIONSHIP());\n\
         #9013=(REPRESENTATION_RELATIONSHIP('','',{part},#9009)\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#9011)\
         SHAPE_REPRESENTATION_RELATIONSHIP());"
    );
    text.replace(line, &assembled)
}

#[test]
fn a_bulging_box_an_assembly_places_twice_opens_twice_where_it_is_placed() {
    let bodies = step::read(&an_assembly_of_two(), 1.0)
        .unwrap_or_else(|unread| panic!("the assembly does not open: {unread:?}"));

    let mut spans: Vec<(DVec3, DVec3)> = (bodies.iter())
        .map(|body| body.bounds().expect("the body holds matter"))
        .collect();
    spans.sort_by(|one, other| one.0.x.total_cmp(&other.0.x));
    let expected = [
        (DVec3::new(-20.0, 0.0, -1.25), DVec3::new(0.0, 30.0, 11.25)),
        (DVec3::new(40.0, 0.0, -1.25), DVec3::new(70.0, 20.0, 11.25)),
    ];
    assert!(
        spans.len() == 2
            && (spans.iter().zip(&expected)).all(|(read, expected)| {
                read.0.distance(expected.0) <= 1e-6 && read.1.distance(expected.1) <= 1e-6
            }),
        "the assembly's boxes span {spans:?}, not {expected:?}"
    );
    for body in &bodies {
        assert!(
            is_near(body.volume(), BULGING_BOX_VOLUME) && areas(body).len() == 6,
            "a box placed encloses {} mm³ in {} faces",
            body.volume(),
            areas(body).len()
        );
    }
}

/// The box's two patches each written record by record, as a rational one is,
/// with no record of weights.
fn the_bulging_box_in_records() -> String {
    let simple = "=B_SPLINE_SURFACE_WITH_KNOTS('',";
    let form = ",.UNSPECIFIED.,.F.,.F.,.F.,";
    let mut rewritten = 0;
    let lines: Vec<String> = (bulging_box().lines())
        .map(|line| {
            let Some((number, held)) = line.split_once(simple) else {
                return line.to_owned();
            };
            rewritten += 1;
            let (poles, knots) = held.split_once(form).expect("the form, then the knots");
            let knots = knots.trim_end_matches(");");
            format!(
                "{number}=(BOUNDED_SURFACE()B_SPLINE_SURFACE({poles},.UNSPECIFIED.,.F.,.F.,.F.)\
                 B_SPLINE_SURFACE_WITH_KNOTS({knots})GEOMETRIC_REPRESENTATION_ITEM()\
                 REPRESENTATION_ITEM('')SURFACE());"
            )
        })
        .collect();
    assert_eq!(rewritten, 2, "the box has two patches");
    lines.join("\n") + "\n"
}

#[test]
fn a_bulge_written_as_a_complex_instance_without_weights_opens_as_the_same_body() {
    let what = "the bulging box, its patches in records with no weights";
    is_the_body(
        &opened(&the_bulging_box_in_records(), what),
        what,
        BULGING_BOX_VOLUME,
        &[200.0, 200.0, 300.0, 300.0, BULGE_AREA, BULGE_AREA],
        (DVec3::new(0.0, 0.0, -1.25), DVec3::new(30.0, 20.0, 11.25)),
    );
}

#[test]
fn a_body_with_a_b_spline_face_is_not_written_to_step_and_says_it_is_a_free_form() {
    for (what, text) in [
        ("the bulging box", bulging_box()),
        (
            "the rounded box",
            rounded_box(Unit::Millimetres, &the_round()),
        ),
    ] {
        assert_eq!(
            step::of(&opened(&text, what), 1.0).err(),
            Some(Unwritten::FreeForm),
            "{what}"
        );
    }
}
