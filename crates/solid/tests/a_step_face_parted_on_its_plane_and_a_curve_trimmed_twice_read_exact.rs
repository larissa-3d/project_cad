//! A flat face a STEP file parts in two along a curve drawn on it, an edge
//! along a trimmed curve of a trimmed curve, a straight edge written as a
//! polyline of several points in line and a corner off both the conics it
//! stands on open as the solid the file describes; and each form no body of
//! ours can hold, or that says no one solid, is declined by name.
//!
//! Every part is written by hand, by `step_reader/parted_tops.rs` and
//! `step_reader/trimmed_curves.rs`, its volume worked out from its shape, each
//! edge along its bare curve; one of each form is written again by
//! `step_reader/surface_curves.rs` with its edges as OpenCascade writes them.
//! "Reads exact" is what is meant by it since #1185, held by
//! `step_reader/held.rs`: the body is exact, encloses that volume, holds the
//! faces the solid has and is drawn closed and uncrossed.
//!
//! Closes #1210 — the bullets on the surfaces a curve sweeps are in
//! `crates/solid/tests/a_step_surface_swept_from_a_trimmed_curve_reads_exact_or_is_declined_by_its_face.rs`;
//! these are all the others.
//! - Each form above, written the way OpenCascade writes it: it reads exact,
//!   or the issue records why it stays declined — it is answered form by form,
//!   in the bullets below. Found in review: OpenCascade writes the curve of an
//!   edge in a `SURFACE_CURVE`, beside a `PCURVE` on each of its two faces; a
//!   face parted by a B-spline, an edge along a trimmed curve of a trimmed
//!   curve and a polyline in line read so —
//!   `each_form_reads_exact_with_its_edges_written_as_curves_on_their_faces`
//! - a B-spline edge between two faces on one plane: the two faces are one,
//!   whatever the curve does in the plane between its ends, straight, bent, in
//!   several spans or rational, and whether the faces name one plane, two
//!   equal ones, or two facing opposite ways each run its own way —
//!   `a_flat_face_parted_from_side_to_side_by_a_b_spline_reads_as_one`;
//!   its ends on one side of the face —
//!   `a_flat_face_with_a_bite_parted_off_one_side_of_it_reads_as_one`; two
//!   curves between the same two corners, on its sides or in its middle —
//!   `a_flat_face_parted_by_two_b_splines_between_the_same_two_corners_reads_as_one`;
//!   and a curve a hair off the plane, within what the file allows —
//!   `a_b_spline_a_hair_off_the_plane_of_its_two_faces_reads`. The body then
//!   goes on being cut where the curve ran —
//!   `bores_are_taken_where_a_b_spline_parted_a_flat_face`. A curve closed on
//!   one vertex in the middle of a face is declined by the curve —
//!   `a_flat_face_parted_by_a_b_spline_closed_on_one_vertex_is_declined_by_the_curve`
//! - found in review, on the same form: the curve written against its edge
//!   parts the face the same —
//!   `a_flat_face_parted_by_a_b_spline_run_against_its_edge_reads_as_one`; and a
//!   slit, one curve one flat face runs there and back, from its side, in its
//!   middle or out to a hole, opens as the solid without it or is declined by
//!   name, never as another —
//!   `a_flat_face_slit_along_a_b_spline_is_never_read_wrong`
//! - an edge along such a curve that stays once the faces it parts are made one,
//!   which the reader declines by its curve (`gone_between`) — no test: no file
//!   reaching it was found, neither these slits nor two planes a hair apart or
//!   a hair aslant; it is held on a body made so by hand, in
//!   `crates/solid/src/step/tests.rs`
//! - found in review: a curve three faces of one plane run along is declined by
//!   the curve — `a_b_spline_three_faces_run_along_is_declined_by_the_curve`.
//!   It is declined where the curve is read, which takes an edge between two
//!   faces: no file brings three to the shell's own check
//! - what keeps that form from reading a solid the file does not describe: a
//!   curve leaving the plane is declined by its edge —
//!   `a_b_spline_leaving_the_plane_of_its_two_faces_is_declined_by_its_edge`;
//!   and two faces on one plane facing opposite ways, which bound no solid
//!   along one edge, are declined by the curve —
//!   `two_faces_on_one_plane_facing_opposite_ways_across_a_b_spline_are_declined_by_the_curve`
//! - a `TRIMMED_CURVE` of a `TRIMMED_CURVE`: read as an edge's curve, `s` along
//!   each standing `t1 + s` along the one it trims, `t1 - s` where it runs
//!   against it, along a line and round a circle, trimmed by points, by
//!   parameters and by both —
//!   `an_edge_along_a_trimmed_curve_of_a_trimmed_curve_reads_exact`; three deep
//!   — `an_edge_along_a_curve_trimmed_three_times_reads_exact`; and in degrees —
//!   `a_trim_of_a_trimmed_circle_is_read_in_the_unit_of_angle_of_the_file`
//! - found in review: a parameter along a trimmed curve is also read as counted
//!   along the line or the circle underneath, as that counts its own. An edge's
//!   corners say which was meant: it reads exact counted so, each end trimmed
//!   by a point, by a parameter or by both, in radians and in degrees —
//!   `an_edge_whose_trims_are_counted_along_the_curve_underneath_reads_exact`,
//!   `an_edge_trimmed_three_times_and_counted_along_the_curve_underneath_reads_exact`.
//!   Both trims of one curve are counted the same way: one that lands on its
//!   corners by one counting at its first end and by the other at its last is
//!   declined by the edge —
//!   `an_edge_whose_two_trims_are_counted_apart_is_declined_by_its_edge`
//! - found in review: a trimmed curve under the outermost starts where nothing
//!   uses it once points tell the trims over it. Its first trim still has to be
//!   one: naming an instance the file does not hold, naming one that is no
//!   point, empty, or a `PARAMETER_VALUE` of nothing, it is declined for that,
//!   by the instance at fault —
//!   `an_edge_over_a_trimmed_curve_whose_start_is_broken_is_declined_for_it_though_nothing_uses_it`
//! - found in review: trimmed curves nested as deep as they are followed read,
//!   and one deeper is declined by the outermost —
//!   `trimmed_curves_nested_to_the_bound_read_and_one_deeper_is_declined_by_name`
//! - what keeps that form right: trims that land off the edge's corner, by
//!   either counting, are declined by the edge —
//!   `a_trim_of_a_trimmed_curve_landing_off_its_corner_is_declined_by_its_edge`.
//!   One over a curve on surfaces, which may carry a trimmed curve in turn, is
//!   declined by the trimmed curve —
//!   `an_edge_along_a_trimmed_curve_over_a_surface_curve_is_declined_by_name`.
//!   One that names itself round in a loop is declined too, held in
//!   `a_broken_step_file_is_declined_rather_than_crashing.rs`, where a reader
//!   running round the loop takes no other test down with it
//! - a longer polyline: one whose points stand in line, in order, one of
//!   them written twice or not, is a straight edge —
//!   `a_polyline_of_points_in_line_reads_as_a_straight_edge`; one that is
//!   bent, which is several edges' curves and no one curve, or that turns back
//!   on itself, stays declined —
//!   `a_polyline_bent_or_turning_back_on_itself_is_declined_by_name`. Found in
//!   review: its points are the file's own, and are held in line within the
//!   uncertainty the file declares, however much of one it does, and not
//!   within the thousand times that a fitted curve is allowed; or within the
//!   kernel's own tolerance where that is the larger —
//!   `a_polyline_in_line_within_the_kernel_s_tolerance_reads_however_little_the_file_declares`
//! - a vertex shared by two different conics: it opens at the volume the solid
//!   has with the vertex in place, the vertex up to a thousandth of a
//!   millimetre off both its circles in a file declaring a hundredth of that,
//!   and is cut there; the vertex is left where the file puts it, which #1198
//!   holds —
//!   `a_corner_off_both_the_circles_it_stands_on_leaves_the_volume_and_takes_a_bore`
//! - The two decisions: they are confirmed, or changed with a test, once a real
//!   file is found that needs them — no test: both are kept, no real file found
//!   asking for either, and #1198 holds them in
//!   `a_part_other_cad_programs_wrote_reads_from_step.rs`: trims that disagree,
//!   on `a_half_circle_whose_trims_points_and_parameters_disagree_is_declined_as_malformed`,
//!   and a face written facing into its solid, on
//!   `a_face_written_facing_into_its_solid_is_declined_rather_than_read`

mod step_reader;

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Loop};
use step_reader::hand_written::{Angle, Head, a_shaft_in_parts};
use step_reader::held::{
    alone, declaring, instance_of, instances, is_sound, its_first_trim_over_a_surface_curve,
    naming, read_with_its_first_trim_broken, told,
};
use step_reader::parted_tops::{
    Imprint, Planes, Spline, a_cube_with_its_top_parted,
    a_cube_with_its_top_parted_along_curves_run,
};
use step_reader::surface_curves::with_its_edges_on_their_faces;
use step_reader::trimmed_curves::{
    By, Counted, Edges, Trimmed, Walls, a_plate, started_for_nothing,
};

/// The cube whose top is parted: 10 each way, six faces once its top is one.
const CUBE: f64 = 1000.0;
const FACES_OF_THE_CUBE: usize = 6;

/// The plate 10 thick over 30 by 20 and half a disc of radius 10, its two
/// quarter rounds on one cylinder one face.
const PLATE: f64 = (600.0 + 50.0 * PI) * 10.0;
const FACES_OF_THE_PLATE: usize = 6;

const PLANES: [Planes; 3] = [Planes::One, Planes::OneForEach, Planes::TheOthersFacingDown];

const WAYS: [bool; 2] = [true, false];
const TRIMS: [By; 3] = [
    By::Points,
    By::Parameters(Counted::FromItsFirstTrim),
    By::Both(Counted::FromItsFirstTrim),
];

/// The writings of a trim of a trimmed curve whose parameters are counted as
/// the line or the circle underneath counts its own.
const COUNTED_UNDERNEATH: [By; 5] = [
    By::Points,
    By::Parameters(Counted::AlongTheCurveUnderneath),
    By::Both(Counted::AlongTheCurveUnderneath),
    By::PointThenParameter(Counted::AlongTheCurveUnderneath),
    By::ParameterThenPoint(Counted::AlongTheCurveUnderneath),
];

const UNITS: [Angle; 2] = [Angle::Radian, Angle::Degree];

/// How many trimmed curves, each trimming the next, are followed down to the
/// curve underneath.
const FOLLOWED: usize = 17;

/// Uncertainties a file declares, as written and in millimetres.
const DECLARED: [(&str, f64); 3] = [("1.E-07", 1e-7), ("1.E-03", 1e-3), ("1.E-02", 1e-2)];

/// `body` less a bore of `radius` straight down through all of it at `at`.
fn bored(what: &str, body: &Body, at: DVec2, radius: f64) -> Body {
    let profile = Profile {
        exact: Some((Contour::circle(at, radius), Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let under = Frame {
        origin: DVec3::Z * -5.0,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let tool = Body::default()
        .tool_raised(&profile, under, DVec3::Z * 30.0)
        .expect("the bore is raised");
    body.difference(&tool)
        .unwrap_or_else(|declined| panic!("{what}: the bore is declined, {declined:?}"))
}

/// A curve on the cube's top through poles given across it.
fn on_the_top(degree: usize, poles: &[(f64, f64)], weights: &[f64]) -> Spline {
    Spline {
        degree,
        poles: (poles.iter())
            .map(|&(x, y)| DVec3::new(x, y, 10.0))
            .collect(),
        weights: weights.to_vec(),
    }
}

/// Curves from (10, 5) to (0, 5) on the cube's top.
fn side_to_side() -> [(&'static str, Spline); 5] {
    [
        ("straight", on_the_top(1, &[(10.0, 5.0), (0.0, 5.0)], &[])),
        (
            "bent both ways",
            on_the_top(3, &[(10.0, 5.0), (7.0, 8.0), (3.0, 2.0), (0.0, 5.0)], &[]),
        ),
        (
            "bent one way",
            on_the_top(2, &[(10.0, 5.0), (5.0, 9.0), (0.0, 5.0)], &[]),
        ),
        (
            "in four spans",
            on_the_top(
                3,
                &[
                    (10.0, 5.0),
                    (9.0, 8.0),
                    (7.0, 8.0),
                    (5.0, 2.0),
                    (3.0, 2.0),
                    (1.0, 6.0),
                    (0.0, 5.0),
                ],
                &[],
            ),
        ),
        (
            "rational",
            on_the_top(
                2,
                &[(10.0, 5.0), (5.0, 1.0), (0.0, 5.0)],
                &[1.0, FRAC_1_SQRT_2, 1.0],
            ),
        ),
    ]
}

/// Whether a reader's answer names what in the file it does not read, rather
/// than calling a sound file broken, or giving up on a body it built and could
/// not draw, which says nothing of the file.
fn is_named(unread: &Unread) -> bool {
    !matches!(
        unread,
        Unread::Malformed { .. } | Unread::NoSolid | Unread::Declined(_)
    )
}

#[test]
fn a_flat_face_parted_from_side_to_side_by_a_b_spline_reads_as_one() {
    for (shape, curve) in side_to_side() {
        for planes in PLANES {
            let what = format!("a cube parted by a curve {shape}, {planes:?}");
            let imprint = Imprint::Across(vec![curve.clone()]);

            let read = alone(&what, &a_cube_with_its_top_parted(&imprint, planes));

            is_sound(&what, &read, FACES_OF_THE_CUBE, CUBE);
        }
    }
}

#[test]
fn a_flat_face_with_a_bite_parted_off_one_side_of_it_reads_as_one() {
    for planes in PLANES {
        let what = format!("a cube with a bite parted off its top, {planes:?}");
        let imprint = Imprint::Bite(a_bite());

        let read = alone(&what, &a_cube_with_its_top_parted(&imprint, planes));

        is_sound(&what, &read, FACES_OF_THE_CUBE, CUBE);
    }
}

/// A curve parting a corner off the cube's top along one side of it.
fn a_bite() -> Spline {
    on_the_top(3, &[(10.0, 7.0), (4.0, 7.0), (4.0, 3.0), (10.0, 3.0)], &[])
}

#[test]
fn a_flat_face_parted_by_a_b_spline_run_against_its_edge_reads_as_one() {
    let across = side_to_side().map(|(shape, curve)| (shape, Imprint::Across(vec![curve])));
    let bitten = [("off one side", Imprint::Bite(a_bite()))];
    for (shape, imprint) in across.into_iter().chain(bitten) {
        for planes in PLANES {
            let what = format!("a cube parted {shape} by a curve against its edge, {planes:?}");
            let text = a_cube_with_its_top_parted_along_curves_run(&imprint, planes, false);
            let against = (text.lines())
                .filter(|line| line.contains("=EDGE_CURVE(") && line.ends_with(",.F.);"));
            assert_eq!(against.count(), 1, "{what}: its curve runs with its edge");

            let read = alone(&what, &text);

            is_sound(&what, &read, FACES_OF_THE_CUBE, CUBE);
        }
    }
}

#[test]
fn a_flat_face_slit_along_a_b_spline_is_never_read_wrong() {
    let through = [
        ("from a side", 10.0, 4.0, FACES_OF_THE_CUBE, CUBE),
        ("in its middle", 8.0, 4.0, FACES_OF_THE_CUBE, CUBE),
        (
            "from a side to a hole",
            10.0,
            7.0,
            FACES_OF_THE_CUBE + 4,
            CUBE - 80.0,
        ),
    ];
    for (stands, from, to, expected_faces, expected_volume) in through {
        let straight = on_the_top(1, &[(from, 5.0), (to, 5.0)], &[]);
        let bent = on_the_top(3, &[(from, 5.0), (9.0, 8.0), (8.0, 2.0), (to, 5.0)], &[]);
        for (shape, slit) in [("straight", straight), ("bent", bent)] {
            let imprint = if to == 7.0 {
                Imprint::Bridge(slit)
            } else {
                Imprint::Slit(slit)
            };
            for with in WAYS {
                let what = format!("a cube slit {stands} along a {shape} curve, run {with}");
                let text = a_cube_with_its_top_parted_along_curves_run(&imprint, Planes::One, with);

                match step::read(&text, 1.0) {
                    Ok(read) => {
                        assert_eq!(read.len(), 1, "{what}: one solid read as several");
                        is_sound(&what, &read[0], expected_faces, expected_volume);
                    }
                    Err(unread) => assert!(is_named(&unread), "{what}: declined as {unread:?}"),
                }
            }
        }
    }
}

#[test]
fn a_flat_face_parted_by_two_b_splines_between_the_same_two_corners_reads_as_one() {
    let [front, back] =
        [2.0, 8.0].map(|y| on_the_top(2, &[(10.0, 5.0), (5.0, y), (0.0, 5.0)], &[]));
    let [near, far] = [2.0, 8.0].map(|y| on_the_top(2, &[(3.0, 5.0), (5.0, y), (7.0, 5.0)], &[]));
    let imprints = [
        ("from side to side", Imprint::Across(vec![front, back])),
        ("in its middle", Imprint::Island(vec![near, far.reversed()])),
    ];
    for (stands, imprint) in imprints {
        for planes in PLANES {
            let what = format!("a cube with a lens parted off its top {stands}, {planes:?}");

            let read = alone(&what, &a_cube_with_its_top_parted(&imprint, planes));

            is_sound(&what, &read, FACES_OF_THE_CUBE, CUBE);
        }
    }
}

/// The answer that declines `text` for its one B-spline, by the number of the
/// curve and the keyword the reader takes it by.
fn declined_by_its_spline(text: &str) -> Unread {
    let splines: Vec<&str> = (text.lines())
        .filter(|line| line.contains("B_SPLINE_CURVE_WITH_KNOTS("))
        .collect();
    let [spline] = splines[..] else {
        panic!("a file of {} B-splines instead of one", splines.len());
    };
    let rational = spline.contains("RATIONAL_B_SPLINE_CURVE(");
    let keyword = if rational {
        "RATIONAL_B_SPLINE_CURVE"
    } else {
        "B_SPLINE_CURVE_WITH_KNOTS"
    };
    Unread::Unheld {
        entity: instance_of(spline),
        keyword: keyword.to_owned(),
    }
}

#[test]
fn a_flat_face_parted_by_a_b_spline_closed_on_one_vertex_is_declined_by_the_curve() {
    let round = on_the_top(
        3,
        &[
            (7.0, 5.0),
            (7.0, 8.0),
            (3.0, 8.0),
            (3.0, 2.0),
            (7.0, 2.0),
            (7.0, 5.0),
        ],
        &[],
    );
    for planes in PLANES {
        let imprint = Imprint::Island(vec![round.clone()]);
        let text = a_cube_with_its_top_parted(&imprint, planes);

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_by_its_spline(&text)),
            "a cube with an island parted off its top, {planes:?}"
        );
    }
}

#[test]
fn a_b_spline_three_faces_run_along_is_declined_by_the_curve() {
    for (shape, curve) in side_to_side() {
        for planes in PLANES {
            let parted = a_cube_with_its_top_parted(&Imprint::Across(vec![curve.clone()]), planes);
            let top = format!("#{}=", instances(&parted, "ADVANCED_FACE")[0]);
            let text: String = (parted.lines())
                .map(|line| match line.strip_prefix(&top) {
                    Some(face) => format!("{line}\n#9000={face}\n"),
                    None => format!(
                        "{}\n",
                        line.replace("CLOSED_SHELL('',(", "CLOSED_SHELL('',(#9000,")
                    ),
                })
                .collect();
            assert_eq!(
                text.matches("#9000").count(),
                2,
                "a third face in the shell"
            );

            let unread = step::read(&text, 1.0).err();

            assert_eq!(
                unread,
                Some(declined_by_its_spline(&text)),
                "a cube one half of whose top is written twice, parted {shape}, {planes:?}"
            );
        }
    }
}

/// The cube parted by a curve whose two middle poles stand `up` above the
/// plane of its top, the curve's middle three quarters of that.
fn parted_by_a_curve_lifted(up: f64) -> String {
    let mut lifted = on_the_top(3, &[(10.0, 5.0), (7.0, 8.0), (3.0, 2.0), (0.0, 5.0)], &[]);
    for pole in &mut lifted.poles[1..3] {
        pole.z += up;
    }
    a_cube_with_its_top_parted(&Imprint::Across(vec![lifted]), Planes::OneForEach)
}

#[test]
fn a_b_spline_a_hair_off_the_plane_of_its_two_faces_reads() {
    let what = "a cube parted by a curve 7.5e-6 mm off its top, a tenth of what the file allows";

    let read = alone(what, &parted_by_a_curve_lifted(1e-5));

    is_sound(what, &read, FACES_OF_THE_CUBE, CUBE);
}

#[test]
fn a_b_spline_leaving_the_plane_of_its_two_faces_is_declined_by_its_edge() {
    for up in [1e-3, 1.0, -1.0] {
        let text = parted_by_a_curve_lifted(up);
        let curve = instances(&text, "B_SPLINE_CURVE_WITH_KNOTS")[0];
        let edge = naming(&text, "EDGE_CURVE", ",", curve);

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::EdgeOffItsFaces { edge }),
            "a cube parted by a curve leaving its top by {up} is not declined by the edge"
        );
    }
}

#[test]
fn two_faces_on_one_plane_facing_opposite_ways_across_a_b_spline_are_declined_by_the_curve() {
    for (shape, curve) in side_to_side() {
        for planes in PLANES {
            let what = format!("a cube one half of whose top faces down, parted {shape}");
            let imprint = Imprint::Across(vec![curve.clone()]);
            let text = a_cube_with_its_top_parted(&imprint, planes);
            let top = instances(&text, "ADVANCED_FACE")[0];
            let turned: Vec<String> = (text.lines())
                .map(|line| match line.strip_suffix(",.T.);") {
                    Some(face) if instance_of(line) == top => format!("{face},.F.);"),
                    _ => line.to_owned(),
                })
                .collect();
            assert_ne!(turned.join("\n"), text.trim_end(), "{what}: nothing turned");

            let unread = step::read(&turned.join("\n"), 1.0).err();

            assert_eq!(
                unread,
                Some(declined_by_its_spline(&text)),
                "{what}, {planes:?}"
            );
        }
    }
}

#[test]
fn bores_are_taken_where_a_b_spline_parted_a_flat_face() {
    for (shape, curve) in side_to_side() {
        let what = format!("a cube parted by a curve {shape}");
        let imprint = Imprint::Across(vec![curve]);
        let read = alone(
            &what,
            &a_cube_with_its_top_parted(&imprint, Planes::OneForEach),
        );

        let through = bored(&what, &read, DVec2::new(5.0, 5.0), 2.0);
        is_sound(&what, &through, FACES_OF_THE_CUBE + 1, CUBE - 40.0 * PI);

        let what = format!("{what}, bored again through a side, which is two faces then");
        let again = bored(&what, &through, DVec2::new(10.0, 5.0), 1.0);
        is_sound(&what, &again, FACES_OF_THE_CUBE + 3, CUBE - 45.0 * PI);
    }
}

fn trimmed_once() -> impl Iterator<Item = Trimmed> {
    (WAYS.into_iter()).flat_map(|with| TRIMS.map(|by| Trimmed { with, by }))
}

/// Every two ways of trimming a curve twice, the inner first.
fn trimmed_twice() -> Vec<[Trimmed; 2]> {
    trimmed_once()
        .flat_map(|inner| trimmed_once().map(move |outer| [inner, outer]))
        .collect()
}

#[test]
fn an_edge_along_a_trimmed_curve_of_a_trimmed_curve_reads_exact() {
    for chain in trimmed_twice() {
        let what = format!("a plate whose edges are trimmed twice, {chain:?}");
        let edges = Edges::Trimmed {
            chain: &chain,
            past: 0.0,
        };

        let read = alone(&what, &a_plate(edges, Walls::Analytic, Angle::Radian));

        is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
    }
}

#[test]
fn an_edge_along_a_curve_trimmed_three_times_reads_exact() {
    for inner in WAYS {
        for middle in WAYS {
            for outer in WAYS {
                for by in TRIMS {
                    let chain = [inner, middle, outer].map(|with| Trimmed { with, by });
                    let what = format!("a plate whose edges are trimmed three times, {chain:?}");
                    let edges = Edges::Trimmed {
                        chain: &chain,
                        past: 0.0,
                    };

                    let read = alone(&what, &a_plate(edges, Walls::Analytic, Angle::Radian));

                    is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
                }
            }
        }
    }
}

#[test]
fn a_trim_of_a_trimmed_circle_is_read_in_the_unit_of_angle_of_the_file() {
    for chain in trimmed_twice() {
        let what = format!("a plate in degrees whose edges are trimmed twice, {chain:?}");
        let edges = Edges::Trimmed {
            chain: &chain,
            past: 0.0,
        };

        let read = alone(&what, &a_plate(edges, Walls::Analytic, Angle::Degree));

        is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
    }
}

/// How many answers are wrong, and the first of them.
fn first_of(wrong: &[String]) -> String {
    let first = &wrong[..wrong.len().min(8)];
    format!("{} of them, first:\n{}", wrong.len(), first.join("\n"))
}

/// What the plates whose edges are trimmed by each of `chains`, in either unit
/// of angle, are answered by where they are not read; one read is held to the
/// plate.
fn plates_not_read(chains: &[Vec<Trimmed>]) -> Vec<String> {
    let mut unread = Vec::new();
    for chain in chains {
        for unit in UNITS {
            let what = format!("a plate in {unit:?}s whose edges are trimmed {chain:?}");
            let edges = Edges::Trimmed { chain, past: 0.0 };
            match step::read(&a_plate(edges, Walls::Analytic, unit), 1.0) {
                Ok(read) if read.len() == 1 => {
                    is_sound(&what, &read[0], FACES_OF_THE_PLATE, PLATE);
                }
                answered => unread.push(format!("{what}: {}", told(&answered))),
            }
        }
    }
    unread
}

fn counted_underneath() -> impl Iterator<Item = Trimmed> {
    (WAYS.into_iter()).flat_map(|with| COUNTED_UNDERNEATH.map(|by| Trimmed { with, by }))
}

/// Every curve trimmed twice whose outer trims are counted along the curve
/// underneath.
fn trimmed_twice_and_counted_underneath() -> Vec<Vec<Trimmed>> {
    trimmed_once()
        .flat_map(|inner| counted_underneath().map(move |outer| vec![inner, outer]))
        .collect()
}

#[test]
fn an_edge_whose_trims_are_counted_along_the_curve_underneath_reads_exact() {
    let unread = plates_not_read(&trimmed_twice_and_counted_underneath());

    assert!(
        unread.is_empty(),
        "plates whose corners say how their trims are counted, not read: {}",
        first_of(&unread)
    );
}

#[test]
fn an_edge_trimmed_three_times_and_counted_along_the_curve_underneath_reads_exact() {
    let by_points = WAYS.map(|with| Trimmed {
        with,
        by: By::Points,
    });
    let chains: Vec<Vec<Trimmed>> = (by_points.into_iter())
        .flat_map(|inner| counted_underneath().map(move |middle| [inner, middle]))
        .flat_map(|[inner, middle]| {
            counted_underneath().map(move |outer| vec![inner, middle, outer])
        })
        .collect();

    let unread = plates_not_read(&chains);

    assert!(
        unread.is_empty(),
        "plates whose corners say how their trims are counted, not read: {}",
        first_of(&unread)
    );
}

/// What the plates whose edges, or whose round edges alone, are trimmed by each
/// of `chains` and end `past` their corners are answered by, where that is not
/// one of those edges declined for its trim.
fn not_declined_by_their_edge(chains: &[Vec<Trimmed>], past: f64) -> Vec<String> {
    let mut wrong = Vec::new();
    for chain in chains {
        let edges = [
            Edges::Trimmed { chain, past },
            Edges::RoundsTrimmed { chain, past },
        ];
        for (edges, unit) in edges
            .iter()
            .flat_map(|edges| UNITS.map(|unit| (edges, unit)))
        {
            let text = a_plate(*edges, Walls::Analytic, unit);
            let at_fault: Vec<usize> = (instances(&text, "TRIMMED_CURVE").chunks(chain.len()))
                .map(|nested| naming(&text, "EDGE_CURVE", ",", nested[chain.len() - 1]))
                .collect();

            let answered = step::read(&text, 1.0);

            let by_its_edge = matches!(
                &answered,
                Err(Unread::TrimOffItsVertex { edge }) if at_fault.contains(edge)
            );
            if !by_its_edge {
                wrong.push(format!("{edges:?} in {unit:?}s: {}", told(&answered)));
            }
        }
    }
    wrong
}

#[test]
fn an_edge_whose_two_trims_are_counted_apart_is_declined_by_its_edge() {
    let apart = [
        [Counted::FromItsFirstTrim, Counted::AlongTheCurveUnderneath],
        [Counted::AlongTheCurveUnderneath, Counted::FromItsFirstTrim],
    ]
    .map(By::ParametersCountedApart);
    let outer = WAYS.map(|with| apart.map(|by| Trimmed { with, by }));
    let twice = trimmed_once().map(|inner| vec![inner]);
    let by_points = |with| Trimmed {
        with,
        by: By::Points,
    };
    let thrice = (WAYS.into_iter())
        .flat_map(|inner| WAYS.map(|middle| vec![by_points(inner), by_points(middle)]));
    let chains: Vec<Vec<Trimmed>> = (twice.chain(thrice))
        .flat_map(|under| {
            (outer.concat().into_iter()).map(move |outer| [&under[..], &[outer]].concat())
        })
        .collect();

    let wrong = not_declined_by_their_edge(&chains, 0.0);

    assert!(
        wrong.is_empty(),
        "plates whose edges' trims are counted apart, not declined by one of them: {}",
        first_of(&wrong)
    );
}

/// `deep` trimmed curves, each trimming the one before it, some run its way and
/// some against it.
fn nested(deep: usize) -> Vec<Trimmed> {
    (0..deep)
        .map(|rank| Trimmed {
            with: rank % 3 > 0,
            by: By::Both(Counted::FromItsFirstTrim),
        })
        .collect()
}

#[test]
fn trimmed_curves_nested_to_the_bound_read_and_one_deeper_is_declined_by_name() {
    let plate = |deep: usize| {
        let edges = Edges::Trimmed {
            chain: &nested(deep),
            past: 0.0,
        };
        a_plate(edges, Walls::Analytic, Angle::Radian)
    };

    let what = format!("a plate whose edges are trimmed {FOLLOWED} times");
    let read = alone(&what, &plate(FOLLOWED));
    is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);

    let deeper = plate(FOLLOWED + 1);
    assert_eq!(
        step::read(&deeper, 1.0).err(),
        Some(Unread::Unheld {
            entity: instances(&deeper, "TRIMMED_CURVE")[FOLLOWED],
            keyword: "TRIMMED_CURVE".to_owned(),
        }),
        "a plate whose edges are trimmed once more"
    );
}

#[test]
fn an_edge_along_a_trimmed_curve_over_a_surface_curve_is_declined_by_name() {
    let once = trimmed_once().map(|trimmed| vec![trimmed]);
    let chains = once.chain(trimmed_twice().into_iter().map(|chain| chain.to_vec()));
    for chain in chains {
        let edges = Edges::Trimmed {
            chain: &chain,
            past: 0.0,
        };
        let plate = a_plate(edges, Walls::Analytic, Angle::Radian);
        let text = its_first_trim_over_a_surface_curve(&plate);
        let outermost = instances(&text, "TRIMMED_CURVE")[chain.len() - 1];

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::Unheld {
                entity: outermost,
                keyword: "TRIMMED_CURVE".to_owned(),
            }),
            "a plate whose first edge runs along a curve on a surface trimmed {chain:?}"
        );
    }
}

#[test]
fn a_trim_of_a_trimmed_curve_landing_off_its_corner_is_declined_by_its_edge() {
    let mut chains = trimmed_twice_and_counted_underneath();
    chains.extend(trimmed_twice().into_iter().map(|chain| chain.to_vec()));
    for past in [0.1, -0.1] {
        let wrong = not_declined_by_their_edge(&chains, past);

        assert!(
            wrong.is_empty(),
            "plates whose trims land {past} past their corners, not declined by one of those \
             edges: {}",
            first_of(&wrong)
        );
    }
}

#[test]
fn an_edge_over_a_trimmed_curve_whose_start_is_broken_is_declined_for_it_though_nothing_uses_it() {
    let mut wrong = Vec::new();
    for (chain, rank) in started_for_nothing() {
        for unit in UNITS {
            let edges = Edges::Trimmed {
                chain: &chain,
                past: 0.0,
            };
            let text = a_plate(edges, Walls::Analytic, unit);
            let nested = instances(&text, "TRIMMED_CURVE");
            for curve in [nested[rank], nested[chain.len() + rank]] {
                wrong.extend(read_with_its_first_trim_broken(&text, curve));
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "plates with an edge over a curve whose first trim is broken, not declined for it: {}",
        first_of(&wrong)
    );
}

/// The plate, its straight edges polylines, in a file declaring an uncertainty.
fn a_plate_of_polylines(shares: &[f64], aside: f64, declared: &str) -> String {
    let edges = Edges::Polylines { shares, aside };
    declaring(&a_plate(edges, Walls::Analytic, Angle::Radian), declared)
}

#[test]
fn a_polyline_of_points_in_line_reads_as_a_straight_edge() {
    let through: [(&str, &[f64]); 5] = [
        ("one point between", &[0.0, 0.5, 1.0]),
        ("one point between, written twice", &[0.0, 0.5, 0.5, 1.0]),
        ("two points between", &[0.0, 0.2, 0.9, 1.0]),
        (
            "six points between",
            &[0.0, 0.1, 0.2, 0.3, 0.5, 0.8, 0.9, 1.0],
        ),
        ("two points between, from its end", &[1.0, 0.9, 0.2, 0.0]),
    ];
    for (points, shares) in through {
        for (declared, uncertainty) in DECLARED {
            for aside in [0.0, 0.5 * uncertainty] {
                let what =
                    format!("a plate of polylines, {points}, {aside} mm aside of {declared}");

                let read = alone(&what, &a_plate_of_polylines(shares, aside, declared));

                is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
            }
        }
    }
}

#[test]
fn a_polyline_in_line_within_the_kernel_s_tolerance_reads_however_little_the_file_declares() {
    let what = "a plate of polylines a millionth of a micron aside, a tenth of that declared";

    let read = alone(
        what,
        &a_plate_of_polylines(&[0.0, 0.5, 1.0], 1e-9, "1.E-10"),
    );

    is_sound(what, &read, FACES_OF_THE_PLATE, PLATE);
}

#[test]
fn each_form_reads_exact_with_its_edges_written_as_curves_on_their_faces() {
    let cube = |(shape, curve): (&str, Spline)| {
        let imprint = Imprint::Across(vec![curve]);
        let text = a_cube_with_its_top_parted(&imprint, Planes::OneForEach);
        let what = format!("a cube parted by a curve {shape}");
        (what, text, FACES_OF_THE_CUBE, CUBE)
    };
    let twice = |by: By| {
        let trimmed = |with, by| Trimmed { with, by };
        let chain = [trimmed(false, By::Points), trimmed(true, by)];
        let edges = Edges::Trimmed {
            chain: &chain,
            past: 0.0,
        };
        let text = a_plate(edges, Walls::Analytic, Angle::Radian);
        let what = format!("a plate whose edges are trimmed twice, {chain:?}");
        (what, text, FACES_OF_THE_PLATE, PLATE)
    };
    let in_line = a_plate_of_polylines(&[0.0, 0.2, 0.9, 1.0], 0.0, "1.E-07");
    let polylines = (
        "a plate of polylines".to_owned(),
        in_line,
        FACES_OF_THE_PLATE,
        PLATE,
    );
    let trims = [
        By::Points,
        By::Both(Counted::FromItsFirstTrim),
        By::Both(Counted::AlongTheCurveUnderneath),
    ];
    let written = (side_to_side().into_iter().map(cube))
        .chain(trims.into_iter().map(twice))
        .chain([polylines]);
    for (what, bare, faces, volume) in written {
        let edges = instances(&bare, "EDGE_CURVE").len();
        let text = with_its_edges_on_their_faces(&bare);
        let on_their_faces = ["SURFACE_CURVE", "PCURVE"].map(|name| instances(&text, name).len());
        assert_eq!(on_their_faces, [edges, 2 * edges], "{what}: its edges");

        let read = alone(&what, &text);

        is_sound(&what, &read, faces, volume);
    }
}

#[test]
fn a_polyline_bent_or_turning_back_on_itself_is_declined_by_name() {
    let mut wrong = Vec::new();
    for (declared, uncertainty) in DECLARED {
        let past = 1.0 + uncertainty;
        let through: [(&str, &[f64], f64); 9] = [
            ("bent by a millimetre", &[0.0, 0.5, 1.0], 1.0),
            ("bent by half a millimetre", &[0.0, 0.5, 1.0], 0.5),
            (
                "bent by ten times what it declares",
                &[0.0, 0.5, 1.0],
                10.0 * uncertainty,
            ),
            (
                "bent so one way then the other",
                &[0.0, 0.3, 0.7, 1.0],
                10.0 * uncertainty,
            ),
            ("turning back between its ends", &[0.0, 0.7, 0.3, 1.0], 0.0),
            (
                "running a fifth past its end and back",
                &[0.0, 1.2, 1.0],
                0.0,
            ),
            (
                "running past its end by ten times what it declares, or more, and back",
                &[0.0, past, 1.0],
                0.0,
            ),
            ("starting off backwards", &[0.0, -0.25, 1.0], 0.0),
            (
                "starting off backwards by ten times what it declares, or more",
                &[0.0, -uncertainty, 1.0],
                0.0,
            ),
        ];
        for (points, shares, aside) in through {
            let text = a_plate_of_polylines(shares, aside, declared);
            let polylines = instances(&text, "POLYLINE");

            let answered = step::read(&text, 1.0);

            let by_name = matches!(
                &answered,
                Err(Unread::Unheld { entity, keyword })
                    if keyword == "POLYLINE" && polylines.contains(entity)
            );
            if !by_name {
                wrong.push(format!(
                    "{declared} declared, {points}: {}",
                    told(&answered)
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "plates of 7570.8 mm³ whose edges are polylines not declined by one of them:\n{}",
        wrong.join("\n")
    );
}

/// What a bore of radius 1 about (0, 3) takes out of a shaft of radius 3
/// standing to 9.2 under a ball of radius 5 centred at 13.2: over the rings
/// about the shaft's axis, the share of each the bore covers times how much of
/// the part stands over it, summed by Simpson's rule on either side of the rim.
fn bored_out_of_the_rim() -> f64 {
    const STEPS: u32 = 2000;
    let step = FRAC_PI_2 / f64::from(STEPS);
    let taken = |from: f64, stands: &dyn Fn(f64) -> f64| -> f64 {
        let summed: f64 = (0..=STEPS)
            .map(|rank| {
                let turned = from + f64::from(rank) * step;
                let ring = 3.0 - turned.cos();
                let covered = 2.0 * ((ring * ring + 8.0) / (6.0 * ring)).min(1.0).acos();
                let share = match rank {
                    0 | STEPS => 1.0,
                    odd if odd % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                share * covered * ring * stands(ring) * turned.sin()
            })
            .sum();
        summed * step / 3.0
    };
    let over = |ring: f64| (25.0 - ring * ring).sqrt();
    taken(0.0, &|ring| 13.2 + over(ring)) + taken(FRAC_PI_2, &|ring| 2.0 * over(ring))
}

/// A shaft whose corner on its rim, where the circle of the rim and the one up
/// its `head` meet, stands `off` both of them.
fn a_shaft_with_a_corner(head: Head, off: f64) -> String {
    let in_place = "CARTESIAN_POINT('',(0.0,3.0,9.2))";
    let text = declaring(&a_shaft_in_parts(head, &[0.0, 0.0]), "1.E-05");
    assert_eq!(
        text.matches(in_place).count(),
        1,
        "the shaft's corner is no longer one point of its file"
    );
    let moved = format!("CARTESIAN_POINT('',(0.0,{:?},9.2))", 3.0 + off);
    text.replace(in_place, &moved)
}

#[test]
fn a_corner_off_both_the_circles_it_stands_on_leaves_the_volume_and_takes_a_bore() {
    let round = (2.2 * 2.2 + 0.8 * 0.8) * 0.8 - 0.8f64.powi(3) / 3.0 + 1.1 * PI * 0.8 * 0.8;
    let rounded = PI * (9.0 * 9.2 + round);
    let domed = PI * (9.0 * 9.2 + 162.0);
    for off in [0.0, 1e-9, 1e-6, 1e-3] {
        let what = format!("a rounded shaft with a corner {off} mm off its rim and its round");
        let read = alone(&what, &a_shaft_with_a_corner(Head::Rounded, off));
        is_sound(&what, &read, 4, rounded);

        let what = format!("a domed shaft with a corner {off} mm off its rim and its dome");
        let read = alone(&what, &a_shaft_with_a_corner(Head::Ball, off));
        is_sound(&what, &read, 3, domed);

        let cut = bored(&what, &read, DVec2::new(0.0, 3.0), 1.0);
        is_sound(&what, &cut, 4, domed - bored_out_of_the_rim());
    }
}
