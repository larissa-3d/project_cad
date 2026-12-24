//! A STEP file broken in a way that would send the reader round a loop or
//! ask it for more knots than a machine holds, declined as malformed — never
//! a stack overflow or an abort that takes the application down with it.
//!
//! In a file of its own: a reader that follows a loop overflows its stack,
//! and that takes the whole test binary down with it, not the one test.
//!
//! Closes #1185 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_step.rs`; these are the bullets the
//! review added on files no exporter means to write.
//! - found in review: a surface curve naming itself, or two naming each
//!   other, is declined as malformed rather than followed round until the
//!   stack overflows — `a_surface_curve_naming_itself_is_declined_as_malformed`,
//!   `two_surface_curves_naming_each_other_are_declined_as_malformed`
//! - found in review: a B-spline written with a multiplicity or a degree no
//!   file could mean is declined as malformed rather than aborting —
//!   `a_b_spline_of_an_absurd_multiplicity_or_degree_is_declined_as_malformed`
//! - found by the mutants campaign: a B-spline whose multiplicities, each
//!   one allowed, add up to one knot short of its points and its order is
//!   declined as malformed — every knot counted, not only the lists' lengths
//!   matched — `a_b_spline_whose_knots_fall_one_short_of_its_points_is_declined_as_malformed`
//! - found by the second mutants campaign: lists nested as deep as the
//!   reader's bound read, one level deeper is declined as malformed, and lists
//!   side by side, however many, never count as depth —
//!   `lists_nested_to_the_bound_read_one_deeper_are_declined_and_side_by_side_never_count_as_depth`
//! - found in review: whatever the kernel would panic on while building a
//!   file's body is caught and declined, as the booleans are — no test: no
//!   file found reaches a panic of the kernel honestly; the reader is wrapped
//!   in the kernel's `caught` on the strength of the booleans' own net
//!
//! Closes #1198 — the whole transcription is in
//! `crates/solid/tests/a_part_other_cad_programs_wrote_reads_from_step.rs`;
//! these are the bullets the first form brought, on files no exporter means
//! to write.
//! - found on the way: a rational B-spline weighing a pole by nought, by less
//!   than nought or by a number past any the machine holds is declined as
//!   malformed, by the curve's number, rather than divided by —
//!   `a_rational_b_spline_weighing_a_pole_by_nought_less_or_past_any_number_is_declined_as_malformed`
//! - found on the way: a rational B-spline one weight short of its poles is
//!   declined as malformed, by the curve's number —
//!   `a_rational_b_spline_one_weight_short_of_its_poles_is_declined_as_malformed`
//! - found on the way, by the fourth form: a trimmed curve trimming itself is
//!   declined by its keyword rather than followed round until the stack
//!   overflows — `a_trimmed_curve_trimming_itself_is_declined_rather_than_followed_round`;
//!   and so is an offset surface offset from itself, by its face —
//!   `an_offset_surface_offset_from_itself_is_declined_rather_than_followed_round`
//!
//! Closes #1210 — the whole transcription is in
//! `crates/solid/tests/a_step_face_parted_on_its_plane_and_a_curve_trimmed_twice_read_exact.rs`
//! and, on the surfaces a curve sweeps, in
//! `crates/solid/tests/a_step_surface_swept_from_a_trimmed_curve_reads_exact_or_is_declined_by_its_face.rs`;
//! these are the bullets on files no exporter means to write, a trimmed curve
//! of a trimmed curve being read since.
//! - trimmed curves trimming each other round in a loop, two of them or three,
//!   are declined by the number and the keyword of one of them, as an edge's
//!   curve —
//!   `trimmed_curves_trimming_each_other_in_a_loop_are_declined_rather_than_followed_round`;
//!   and so is a surface sweeping one, or sweeping one that trims itself, by
//!   its face —
//!   `a_surface_sweeping_a_loop_of_trimmed_curves_is_declined_rather_than_followed_round`.
//!   Found in review: a parameter alone declines such a surface before any loop
//!   is followed, so its trims are written as points too

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Loop};

/// The box with a hole another CAD program writes, as
/// `a_part_read_from_step.rs` reads it: every edge's curve a `SURFACE_CURVE`,
/// the hole's seam a `SEAM_CURVE`.
const BOX_WITH_A_HOLE_BY_OPEN_CASCADE: &str =
    include_str!("fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it.step");

/// The number of the instance a line of a file opens on, written `#n=` or,
/// as OpenCascade writes it, `#n = `.
fn instance_of(line: &str) -> usize {
    let (number, _) = line.split_once('=').expect("an instance line");
    number
        .trim()
        .trim_start_matches('#')
        .parse()
        .expect("an instance number")
}

/// The line of the box's file holding the first instance of `keyword`.
fn first(lines: &[String], keyword: &str) -> usize {
    (lines.iter())
        .position(|line| line.contains(&format!("= {keyword}('',#")))
        .unwrap_or_else(|| panic!("the box's file holds no {keyword}"))
}

/// The line, the curve it carries rewritten to `#curve`.
fn carrying(line: &str, curve: usize) -> String {
    let (head, rest) = line.split_once("('',#").expect("a curve carried");
    let (_, tail) = rest.split_once(',').expect("then its curves on the faces");
    format!("{head}('',#{curve},{tail}")
}

#[test]
fn a_surface_curve_naming_itself_is_declined_as_malformed() {
    let mut lines: Vec<String> = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .lines()
        .map(str::to_owned)
        .collect();
    let at = first(&lines, "SURFACE_CURVE");
    lines[at] = carrying(&lines[at], instance_of(&lines[at]));

    let read = step::read(&lines.join("\n"), 1.0);

    assert!(
        matches!(read, Err(Unread::Malformed { .. })),
        "a surface curve carrying itself is not declined as malformed: {:?}",
        read.err()
    );
}

#[test]
fn two_surface_curves_naming_each_other_are_declined_as_malformed() {
    let mut lines: Vec<String> = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .lines()
        .map(str::to_owned)
        .collect();
    let (one, other) = (first(&lines, "SURFACE_CURVE"), first(&lines, "SEAM_CURVE"));
    let (one_number, other_number) = (instance_of(&lines[one]), instance_of(&lines[other]));
    lines[one] = carrying(&lines[one], other_number);
    lines[other] = carrying(&lines[other], one_number);

    let read = step::read(&lines.join("\n"), 1.0);

    assert!(
        matches!(read, Err(Unread::Malformed { .. })),
        "two surface curves carrying each other are not declined as malformed: {:?}",
        read.err()
    );
}

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, frame.normal() * height)
        .expect("the exact kernel raises it")
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// The file Larissa writes for a shaft of radius 10 drilled through from
/// the side by a hole of radius 4: its walls meet along B-splines.
fn the_drilled_shaft_s_step() -> String {
    let side = Frame {
        origin: DVec3::new(-15.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let shaft = Body::default()
        .union(&raised(disc(DVec2::ZERO, 10.0), GROUND, 30.0))
        .expect("the part takes the shaft")
        .difference(&raised(disc(DVec2::new(0.0, 15.0), 4.0), side, 30.0))
        .expect("the exact kernel drills it");
    step::of(&shaft, 1.0).expect("the drilled shaft is written")
}

/// `text`, its first B-spline curve's line handed to `rewrite`.
fn with_its_first_spline(text: &str, rewrite: impl Fn(&str) -> String) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let at = (lines.iter())
        .position(|line| line.contains("=B_SPLINE_CURVE_WITH_KNOTS("))
        .expect("the drilled shaft's file holds a B-spline");
    let rewritten = rewrite(&lines[at]);
    assert_ne!(rewritten, lines[at], "the B-spline is not rewritten");
    lines[at] = rewritten;
    lines.join("\n") + "\n"
}

/// A B-spline's line, the second of its multiplicities written `absurd`.
fn second_multiplicity(line: &str, absurd: &str) -> String {
    let lists_end = line
        .rfind("),(")
        .expect("its multiplicities, then its knots");
    let opened = line[..lists_end]
        .rfind('(')
        .expect("its multiplicities open")
        + 1;
    let mut multiplicities: Vec<&str> = line[opened..lists_end].split(',').collect();
    multiplicities[1] = absurd;
    format!(
        "{}{}{}",
        &line[..opened],
        multiplicities.join(","),
        &line[lists_end..]
    )
}

#[test]
fn a_b_spline_of_an_absurd_multiplicity_or_degree_is_declined_as_malformed() {
    let text = the_drilled_shaft_s_step();
    let beyond_any_count = "18446744073709551616";
    let written = [
        (
            "a multiplicity of 2⁶⁴",
            with_its_first_spline(&text, |line| second_multiplicity(line, beyond_any_count)),
        ),
        (
            "a degree of 2⁶⁴",
            with_its_first_spline(&text, |line| {
                line.replacen("('',3,", &format!("('',{beyond_any_count},"), 1)
            }),
        ),
    ];

    for (absurd, text) in written {
        let read = step::read(&text, 1.0);

        assert!(
            matches!(read, Err(Unread::Malformed { .. })),
            "a B-spline of {absurd} is not declined as malformed: {:?}",
            read.err()
        );
    }
}

/// A B-spline's line, its last multiplicity written `fewer`.
fn last_multiplicity(line: &str, fewer: &str) -> String {
    let lists_end = line
        .rfind("),(")
        .expect("its multiplicities, then its knots");
    let last = line[..lists_end]
        .rfind(',')
        .expect("more than one multiplicity")
        + 1;
    format!("{}{fewer}{}", &line[..last], &line[lists_end..])
}

#[test]
fn a_b_spline_whose_knots_fall_one_short_of_its_points_is_declined_as_malformed() {
    let text = the_drilled_shaft_s_step();
    let spline = (text.lines())
        .find(|line| line.contains("=B_SPLINE_CURVE_WITH_KNOTS("))
        .map(instance_of)
        .expect("the drilled shaft's file holds a B-spline");
    let short = with_its_first_spline(&text, |line| {
        assert!(
            line[..line.rfind("),(").expect("its lists")].ends_with(",4"),
            "the B-spline does not end on a knot of multiplicity four: {line}"
        );
        last_multiplicity(line, "3")
    });

    let read = step::read(&short, 1.0);

    assert!(
        matches!(read, Err(Unread::Malformed { entity: Some(entity) }) if entity == spline),
        "a B-spline one knot short is not declined as malformed at #{spline}: {:?}",
        read.err()
    );
}

/// The OpenCascade box, `instance` added at the end of its data.
fn the_box_holding(instance: &str) -> String {
    let last = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .rfind("ENDSEC;")
        .expect("the data section closes");
    format!(
        "{}{instance}\n{}",
        &BOX_WITH_A_HOLE_BY_OPEN_CASCADE[..last],
        &BOX_WITH_A_HOLE_BY_OPEN_CASCADE[last..]
    )
}

/// An instance of no kind the reader takes, its record's values nested
/// `depth` lists deep, the record's own list the first.
fn nested(depth: usize) -> String {
    format!(
        "#5000 = NESTED({}{});",
        "(".repeat(depth - 1),
        ")".repeat(depth - 1)
    )
}

#[test]
fn lists_nested_to_the_bound_read_one_deeper_are_declined_and_side_by_side_never_count_as_depth() {
    let side_by_side = format!("#5001 = SIDE_BY_SIDE({});", vec!["()"; 200].join(","));

    let to_the_bound = step::read(&the_box_holding(&nested(64)), 1.0);
    let one_deeper = step::read(&the_box_holding(&nested(65)), 1.0);
    let many_lists = step::read(&the_box_holding(&side_by_side), 1.0);

    assert!(
        to_the_bound.is_ok(),
        "a record nested sixty-four lists deep is not read: {:?}",
        to_the_bound.err()
    );
    assert_eq!(
        one_deeper.err(),
        Some(Unread::Malformed { entity: None }),
        "a record nested sixty-five lists deep is not declined as malformed"
    );
    assert!(
        many_lists.is_ok(),
        "a record of two hundred lists side by side is not read: {:?}",
        many_lists.err()
    );
}

/// The box with a hole of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, both rims of its
/// hole written as the rational B-spline of the circle, the first of them
/// `#345`: degree two, nine poles weighed 1 and √2/2 by turns.
const BOX_WITH_A_HOLE_ITS_RIMS_AS_RATIONAL_B_SPLINES: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step");

/// The box whose rims are rational B-splines, the first rim's weights,
/// `#345`'s, rewritten from `written` to `rewritten`.
fn the_first_rim_weighed(written: &str, rewritten: &str) -> String {
    let rims = BOX_WITH_A_HOLE_ITS_RIMS_AS_RATIONAL_B_SPLINES;
    let first = rims
        .find("#345 = ( BOUNDED_CURVE()")
        .expect("the first rim is #345");
    let at = first
        + rims[first..]
            .find(written)
            .unwrap_or_else(|| panic!("the first rim's weights hold no {written}"));
    format!("{}{rewritten}{}", &rims[..at], &rims[at + written.len()..])
}

#[test]
fn a_rational_b_spline_weighing_a_pole_by_nought_less_or_past_any_number_is_declined_as_malformed()
{
    let first_weights = "RATIONAL_B_SPLINE_CURVE((1.,0.7071067811865,";

    for weight in ["0.", "-0.7071067811865", "1.E999"] {
        let text = the_first_rim_weighed(
            first_weights,
            &format!("RATIONAL_B_SPLINE_CURVE((1.,{weight},"),
        );

        let read = step::read(&text, 1.0);

        assert_eq!(
            read.err(),
            Some(Unread::Malformed { entity: Some(345) }),
            "a rational B-spline weighing a pole by {weight} is not declined as malformed at #345"
        );
    }
}

#[test]
fn a_rational_b_spline_one_weight_short_of_its_poles_is_declined_as_malformed() {
    let text = the_first_rim_weighed(
        "0.7071067811865,1.)) REPRESENTATION_ITEM",
        "0.7071067811865)) REPRESENTATION_ITEM",
    );

    let read = step::read(&text, 1.0);

    assert_eq!(
        read.err(),
        Some(Unread::Malformed { entity: Some(345) }),
        "a rational B-spline of eight weights to nine poles is not declined as malformed at #345"
    );
}

#[test]
fn a_trimmed_curve_trimming_itself_is_declined_rather_than_followed_round() {
    let trimmed = include_str!(
        "fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step"
    );
    let (trims_a_line, trims_itself) =
        ("#26 = TRIMMED_CURVE('',#27,", "#26 = TRIMMED_CURVE('',#26,");
    assert!(
        trimmed.contains(trims_a_line),
        "the trimmed box's first edge no longer trims the line #27 by #26"
    );

    let read = step::read(&trimmed.replace(trims_a_line, trims_itself), 1.0);

    assert_eq!(
        read.err(),
        Some(Unread::Unheld {
            entity: 26,
            keyword: "TRIMMED_CURVE".to_owned(),
        }),
        "a trimmed curve trimming itself is not declined by its keyword at #26"
    );
}

/// The trimmed curves `numbers`, each trimming the next and the last the first,
/// their trims written `trims`.
fn trimming_each_other(numbers: &[usize], trims: &str) -> String {
    let next = numbers.iter().cycle().skip(1);
    (numbers.iter().zip(next))
        .map(|(one, other)| format!("#{one} = TRIMMED_CURVE('',#{other},{trims});\n"))
        .collect()
}

#[test]
fn trimmed_curves_trimming_each_other_in_a_loop_are_declined_rather_than_followed_round() {
    let trimmed = include_str!(
        "fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step"
    );
    let trims = "(#30),(#31),.T.,.CARTESIAN.";
    let first = format!("#26 = TRIMMED_CURVE('',#27,{trims});\n");
    assert!(
        trimmed.contains(&first),
        "the trimmed box's first edge no longer trims the line #27 by #26"
    );
    for numbers in [&[26, 9001][..], &[26, 9001, 9002]] {
        let text = trimmed.replace(&first, &trimming_each_other(numbers, trims));

        let read = step::read(&text, 1.0);

        assert!(
            matches!(
                read.as_ref().err(),
                Some(Unread::Unheld { entity, keyword })
                    if keyword == "TRIMMED_CURVE" && numbers.contains(entity)
            ),
            "trimmed curves {numbers:?} trimming each other are not declined by one of them: {:?}",
            read.err()
        );
    }
}

#[test]
fn a_surface_sweeping_a_loop_of_trimmed_curves_is_declined_rather_than_followed_round() {
    let swept =
        include_str!("fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step");
    let line = "#53 = LINE('',#54,#55);\n";
    assert!(
        swept.contains(line)
            && swept.contains("#52 = SURFACE_OF_LINEAR_EXTRUSION('',#53,#57);")
            && swept.contains("#17 = ADVANCED_FACE('',(#18),#52,.F.);"),
        "the swept box no longer lays its face #17 on the line #53 swept by #52"
    );
    let by_points = "(#54),(#25),.T.,.CARTESIAN.";
    let in_a_row = format!(
        "#53 = TRIMMED_CURVE('',#9001,{by_points});\n#9001 = TRIMMED_CURVE('',#9002,{by_points});\n\
         #9002 = LINE('',#54,#55);\n"
    );
    let read = step::read(&swept.replace(line, &in_a_row), 1.0);
    assert!(
        read.is_ok(),
        "the box swept from its line trimmed twice by the same points: {:?}",
        read.err()
    );

    let by_parameters = "(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(20.)),.T.,.PARAMETER.";
    for trims in [by_points, by_parameters] {
        for numbers in [&[53][..], &[53, 9001], &[53, 9001, 9002]] {
            let text = swept.replace(line, &trimming_each_other(numbers, trims));

            let read = step::read(&text, 1.0);

            assert_eq!(
                read.err(),
                Some(Unread::UnheldSurface {
                    face: 17,
                    name: String::new(),
                    keyword: "SURFACE_OF_LINEAR_EXTRUSION".to_owned(),
                }),
                "a surface sweeping trimmed curves {numbers:?} trimming each other by {trims}"
            );
        }
    }
}

#[test]
fn an_offset_surface_offset_from_itself_is_declined_rather_than_followed_round() {
    let ring = include_str!("fixtures/a_ring_exported_by_freecad.step");
    let (torus, offset_from_itself) = (
        "#38 = TOROIDAL_SURFACE('',#39,20.,5.);",
        "#38 = OFFSET_SURFACE('',#38,2.,.F.);",
    );
    assert!(
        ring.contains(torus) && ring.contains("#17 = ADVANCED_FACE('',(#18),#38,.T.);"),
        "FreeCAD's ring no longer lays its face #17 on the torus #38"
    );

    let read = step::read(&ring.replace(torus, offset_from_itself), 1.0);

    assert_eq!(
        read.err(),
        Some(Unread::UnheldSurface {
            face: 17,
            name: String::new(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "an offset surface offset from itself is not declined at its face #17"
    );
}
