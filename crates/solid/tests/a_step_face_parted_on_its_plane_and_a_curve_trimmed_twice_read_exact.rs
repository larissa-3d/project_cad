//! A flat face a STEP file parts in two along a curve drawn on it, an edge or
//! a sweep along a trimmed curve of a trimmed curve, a straight edge written
//! as a polyline of several points in line and a corner off both the conics it
//! stands on open as the solid the file describes; and each form no body of
//! ours can hold, or that says no one solid, is declined by name.
//!
//! Every part is written by hand, in the way OpenCascade writes these forms,
//! by `step_reader/parted_tops.rs`, `step_reader/trimmed_curves.rs` and
//! `step_reader/unread_sweeps.rs`, its volume worked out from its shape.
//! "Reads exact" is what is meant by it since #1185: the body is exact,
//! encloses that volume, holds the faces the solid has and is drawn closed and
//! uncrossed.
//!
//! Closes #1210.
//! - Each form above, written the way OpenCascade writes it: it reads exact,
//!   or the issue records why it stays declined — no test: it is answered form
//!   by form, in the bullets below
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
//!   one vertex in the middle of a face opens as that solid or is declined by
//!   name, never as another —
//!   `a_flat_face_parted_by_a_b_spline_closed_on_one_vertex_is_never_read_wrong`
//! - what keeps that form from reading a solid the file does not describe: a
//!   curve leaving the plane is declined by its edge —
//!   `a_b_spline_leaving_the_plane_of_its_two_faces_is_declined_by_its_edge`;
//!   and two faces on one plane facing opposite ways, which bound no solid
//!   along one edge, are declined by name —
//!   `two_faces_on_one_plane_facing_opposite_ways_across_a_b_spline_are_declined`
//! - a `TRIMMED_CURVE` of a `TRIMMED_CURVE`: read as an edge's curve, `s` along
//!   each standing `t1 + s` along the one it trims, `t1 - s` where it runs
//!   against it, along a line and round a circle, trimmed by points, by
//!   parameters and by both —
//!   `an_edge_along_a_trimmed_curve_of_a_trimmed_curve_reads_exact`; three deep
//!   — `an_edge_along_a_curve_trimmed_three_times_reads_exact`; in degrees —
//!   `a_trim_of_a_trimmed_circle_is_read_in_the_unit_of_angle_of_the_file`; as
//!   the curve a surface of linear extrusion sweeps —
//!   `a_wall_raised_from_a_trimmed_curve_of_a_trimmed_curve_reads_exact`; and
//!   as the one a surface of revolution does —
//!   `a_pin_turned_from_trimmed_curves_of_trimmed_curves_reads_exact`
//! - what keeps that form right: trims that land off the edge's corner are
//!   declined by the edge —
//!   `a_trim_of_a_trimmed_curve_landing_off_its_corner_is_declined_by_its_edge`.
//!   One that names itself round in a loop is declined too, held in
//!   `a_broken_step_file_is_declined_rather_than_crashing.rs`, where a reader
//!   running round the loop takes no other test down with it
//! - a longer polyline: one whose points stand in line, in order, is a
//!   straight edge — `a_polyline_of_points_in_line_reads_as_a_straight_edge`;
//!   one that is bent, which is several edges' curves and no one curve, or
//!   that turns back on itself, stays declined —
//!   `a_polyline_bent_or_turning_back_on_itself_is_declined_by_name`
//! - a vertex shared by two different conics: it opens at the volume the solid
//!   has with the vertex in place, as far off as the file's uncertainty lets it
//!   stand, and is cut there; the vertex is left where the file puts it, which
//!   #1198 holds —
//!   `a_corner_off_both_the_circles_it_stands_on_leaves_the_volume_and_takes_a_bore`
//! - an `OFFSET_SURFACE` of an elliptic wall stays declined: the surface at one
//!   distance from an ellipse raised is no ellipse raised, and the kernel holds
//!   no such surface — `an_offset_of_an_elliptic_wall_is_declined_by_its_face`
//! - surfaces of revolution, a whole line square to its axis and a stretch of
//!   one whose middle falls on the axis stay declined: turned, either covers
//!   its plane twice, once facing each way, and ISO 10303-42 asks for a surface
//!   of revolution that does not cross itself —
//!   `a_ground_turned_from_a_line_reaching_both_sides_of_its_axis_is_declined_by_its_face`
//! - surfaces of revolution, a cone whose face's corners all stand at its apex
//!   stays declined: nothing in the face says which of the two nappes it lies
//!   on — `a_cone_bounded_by_nothing_but_its_apex_is_declined_by_its_face`
//! - a whole circle crossing its axis stays read by the rule this project chose,
//!   on the lobe the face faces out of — no test: nothing changes, and #1198
//!   holds the rule in
//!   `a_part_other_cad_programs_wrote_reads_from_step.rs`, on
//!   `a_spindle_turned_from_its_tube_whole_or_trimmed_to_its_lobe_reads_exact`
//! - The two decisions: they are confirmed, or changed with a test, once a real
//!   file is found that needs them — no test: they are confirmed, none of
//!   NIST's 33 parts and of a hundred more real ones asking for either, and
//!   #1198 holds both in `a_part_other_cad_programs_wrote_reads_from_step.rs`:
//!   trims that disagree, on
//!   `a_half_circle_whose_trims_points_and_parameters_disagree_is_declined_as_malformed`,
//!   and a face written facing into its solid, on
//!   `a_face_written_facing_into_its_solid_is_declined_rather_than_read`

mod step_reader;

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Loop};
use step_reader::hand_written::{Angle, Head, a_shaft_in_parts};
use step_reader::parted_tops::{Imprint, Planes, Spline, a_cube_with_its_top_parted};
use step_reader::trimmed_curves::{
    By, Edges, Tip, Trimmed, Walls, a_pin_turned_from_trimmed_curves, a_plate,
};
use step_reader::unread_sweeps::{Cone, a_cone_turned_from_its_side, an_elliptic_post};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The cube whose top is parted: 10 each way, six faces once its top is one.
const CUBE: f64 = 1000.0;
const FACES_OF_THE_CUBE: usize = 6;

/// The plate 10 thick over 30 by 20 and half a disc of radius 10, its two
/// quarter rounds on one cylinder one face.
const PLATE: f64 = (600.0 + 50.0 * PI) * 10.0;
const FACES_OF_THE_PLATE: usize = 6;

const PLANES: [Planes; 3] = [Planes::One, Planes::OneForEach, Planes::TheOthersFacingDown];

const WAYS: [bool; 2] = [true, false];
const TRIMS: [By; 3] = [By::Points, By::Parameters, By::Both];

fn alone(what: &str, text: &str) -> Body {
    let read = step::read(text, 1.0);
    let mut bodies = read.unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// The faces a body has, which are those it is written out with: one the file
/// parted in two still answers to the number of each of its parts.
fn faces(what: &str, body: &Body) -> usize {
    let written = step::of(body, 1.0)
        .unwrap_or_else(|unwritten| panic!("{what}: not written out, {unwritten:?}"));
    instances(&written, "ADVANCED_FACE").len()
}

fn is_sound(what: &str, body: &Body, expected_faces: usize, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    assert_eq!(faces(what, body), expected_faces, "{what}: its faces");
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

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

/// The number of the instance a line of a file opens on.
fn instance_of(line: &str) -> usize {
    let (number, _) = line.split_once('=').expect("an instance line");
    let number = number.trim_start_matches('#').parse();
    number.expect("an instance number")
}

/// The numbers of the instances of `keyword`, in the file's order.
fn instances(text: &str, keyword: &str) -> Vec<usize> {
    let opening = format!("={keyword}(");
    (text.lines())
        .filter(|line| line.contains(&opening))
        .map(instance_of)
        .collect()
}

/// The number of the instance of `keyword` naming `#named` where `before`
/// comes before it.
fn naming(text: &str, keyword: &str, before: &str, named: usize) -> usize {
    let (opening, naming) = (format!("={keyword}("), format!("{before}#{named},"));
    (text.lines())
        .find(|line| line.contains(&opening) && line.contains(&naming))
        .map(instance_of)
        .unwrap_or_else(|| panic!("no {keyword} names #{named}"))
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
    let bite = on_the_top(3, &[(10.0, 7.0), (4.0, 7.0), (4.0, 3.0), (10.0, 3.0)], &[]);
    for planes in PLANES {
        let what = format!("a cube with a bite parted off its top, {planes:?}");
        let imprint = Imprint::Bite(bite.clone());

        let read = alone(&what, &a_cube_with_its_top_parted(&imprint, planes));

        is_sound(&what, &read, FACES_OF_THE_CUBE, CUBE);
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

#[test]
fn a_flat_face_parted_by_a_b_spline_closed_on_one_vertex_is_never_read_wrong() {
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
        let what = format!("a cube with an island parted off its top, {planes:?}");
        let imprint = Imprint::Island(vec![round.clone()]);

        match step::read(&a_cube_with_its_top_parted(&imprint, planes), 1.0) {
            Ok(read) => {
                assert_eq!(read.len(), 1, "{what}: one solid read as several");
                is_sound(&what, &read[0], FACES_OF_THE_CUBE, CUBE);
            }
            Err(unread) => assert!(is_named(&unread), "{what}: declined as {unread:?}"),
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
fn two_faces_on_one_plane_facing_opposite_ways_across_a_b_spline_are_declined() {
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

            assert!(
                unread.as_ref().is_some_and(is_named),
                "{what}, {planes:?}: answered by {unread:?}, not by a name"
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

/// Every two ways of trimming a curve twice, the inner first.
fn trimmed_twice() -> Vec<[Trimmed; 2]> {
    let once = || {
        WAYS.into_iter()
            .flat_map(|with| TRIMS.map(|by| Trimmed { with, by }))
    };
    once()
        .flat_map(|inner| once().map(move |outer| [inner, outer]))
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
        let edges = Edges::Trimmed {
            chain: &chain,
            past: 0.0,
        };
        for (which, edges, walls) in [
            ("edges are", edges, Walls::Analytic),
            (
                "walls are raised from curves",
                Edges::Whole,
                Walls::Raised(&chain),
            ),
        ] {
            let what = format!("a plate in degrees whose {which} trimmed twice, {chain:?}");

            let read = alone(&what, &a_plate(edges, walls, Angle::Degree));

            is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
        }
    }
}

#[test]
fn a_wall_raised_from_a_trimmed_curve_of_a_trimmed_curve_reads_exact() {
    for chain in trimmed_twice() {
        let what = format!("a plate raised from curves trimmed twice, {chain:?}");
        let walls = Walls::Raised(&chain);

        let read = alone(&what, &a_plate(Edges::Whole, walls, Angle::Radian));

        is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
    }
}

#[test]
fn a_pin_turned_from_trimmed_curves_of_trimmed_curves_reads_exact() {
    let shaft = 250.0 * PI;
    let half_a_ball = 250.0 * PI / 3.0;
    let cone = 125.0 * PI / 3.0;
    for (tip, volume) in [
        (Tip::Round, shaft + half_a_ball),
        (Tip::Pointed, shaft + cone),
    ] {
        for chain in trimmed_twice() {
            let what = format!("a pin, its tip {tip:?}, turned from curves trimmed {chain:?}");

            let read = alone(&what, &a_pin_turned_from_trimmed_curves(tip, &chain));

            is_sound(&what, &read, 3, volume);
        }
    }
}

#[test]
fn a_trim_of_a_trimmed_curve_landing_off_its_corner_is_declined_by_its_edge() {
    for chain in trimmed_twice() {
        for past in [0.1, -0.1] {
            let edges = Edges::Trimmed {
                chain: &chain,
                past,
            };
            let text = a_plate(edges, Walls::Analytic, Angle::Radian);

            let unread = step::read(&text, 1.0).err();

            assert!(
                matches!(
                    unread,
                    Some(Unread::TrimOffItsVertex { edge })
                        if instances(&text, "EDGE_CURVE").contains(&edge)
                ),
                "a plate whose trims {chain:?} land {past} past its corners is answered by {unread:?}"
            );
        }
    }
}

#[test]
fn a_polyline_of_points_in_line_reads_as_a_straight_edge() {
    let through: [(&str, &[f64]); 4] = [
        ("one point between", &[0.0, 0.5, 1.0]),
        ("two points between", &[0.0, 0.2, 0.9, 1.0]),
        (
            "six points between",
            &[0.0, 0.1, 0.2, 0.3, 0.5, 0.8, 0.9, 1.0],
        ),
        ("two points between, from its end", &[1.0, 0.9, 0.2, 0.0]),
    ];
    for (points, shares) in through {
        for aside in [0.0, 1e-9] {
            let what = format!("a plate of polylines, {points}, {aside} mm aside");
            let edges = Edges::Polylines { shares, aside };

            let read = alone(&what, &a_plate(edges, Walls::Analytic, Angle::Radian));

            is_sound(&what, &read, FACES_OF_THE_PLATE, PLATE);
        }
    }
}

#[test]
fn a_polyline_bent_or_turning_back_on_itself_is_declined_by_name() {
    let through: [(&str, &[f64], f64); 6] = [
        ("bent by a millimetre", &[0.0, 0.5, 1.0], 1.0),
        ("bent by a hundredth", &[0.0, 0.5, 1.0], 0.01),
        ("bent one way then the other", &[0.0, 0.3, 0.7, 1.0], 1.0),
        ("turning back between its ends", &[0.0, 0.7, 0.3, 1.0], 0.0),
        ("running past its end and back", &[0.0, 1.25, 1.0], 0.0),
        ("starting off backwards", &[0.0, -0.25, 1.0], 0.0),
    ];
    for (points, shares, aside) in through {
        let edges = Edges::Polylines { shares, aside };
        let text = a_plate(edges, Walls::Analytic, Angle::Radian);

        let unread = step::read(&text, 1.0).err();

        assert!(
            matches!(
                &unread,
                Some(Unread::Unheld { entity, keyword })
                    if keyword == "POLYLINE" && instances(&text, "POLYLINE").contains(entity)
            ),
            "a plate whose edges are polylines {points} is answered by {unread:?}"
        );
    }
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
    let text = a_shaft_in_parts(head, &[0.0, 0.0])
        .replace("LENGTH_MEASURE(1.E-07)", "LENGTH_MEASURE(1.E-05)");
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

/// The face of `text` on its one surface of `keyword`, declined for it.
fn declined_for(text: &str, surface: usize, keyword: &str) -> Unread {
    Unread::UnheldSurface {
        face: naming(text, "ADVANCED_FACE", "),", surface),
        name: String::new(),
        keyword: keyword.to_owned(),
    }
}

#[test]
fn an_offset_of_an_elliptic_wall_is_declined_by_its_face() {
    let plain = alone("an elliptic post", &an_elliptic_post(None));
    is_sound("an elliptic post", &plain, 3, 150.0 * PI);
    for off in [1.0, -1.0] {
        let text = an_elliptic_post(Some(off));
        let wall = instances(&text, "OFFSET_SURFACE")[0];

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, wall, "OFFSET_SURFACE")),
            "an elliptic post whose wall is offset by {off}"
        );
    }
}

#[test]
fn a_ground_turned_from_a_line_reaching_both_sides_of_its_axis_is_declined_by_its_face() {
    let plain = alone("a cone", &a_cone_turned_from_its_side(Cone::Plain));
    is_sound("a cone", &plain, 2, 12.0 * PI);
    for ground in [
        Cone::GroundOfAWholeLine,
        Cone::GroundOfAStretchAcrossTheAxis,
    ] {
        let text = a_cone_turned_from_its_side(ground);
        let turned = instances(&text, "SURFACE_OF_REVOLUTION");
        assert_eq!(
            turned.len(),
            2,
            "{ground:?}: its side and its ground turned"
        );

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, turned[1], "SURFACE_OF_REVOLUTION")),
            "{ground:?}"
        );
    }
}

#[test]
fn a_cone_bounded_by_nothing_but_its_apex_is_declined_by_its_face() {
    let text = a_cone_turned_from_its_side(Cone::SideOfItsApexAlone);
    let side = instances(&text, "SURFACE_OF_REVOLUTION")[0];

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(declined_for(&text, side, "SURFACE_OF_REVOLUTION")),
        "a cone whose face's one corner is its apex"
    );
}
