//! A STEP file another CAD program wrote opens as an exact body: the analytic
//! surfaces and curves other programs write another way than Larissa 3D does
//! are read onto the kernel's own, and a real export of FreeCAD and of a
//! commercial CAD program opens exact.
//!
//! The FreeCAD files, `tests/fixtures/a_*_exported_by_freecad.step`, are
//! FreeCAD 26.3's own STEP export of each part, run headless through
//! `Import.export`, which is OpenCascade's STEP processor writing AP214. The
//! script `tests/fixtures/export_the_freecad_fixtures.py` builds each part and
//! makes the files again; it holds every dimension the closed forms below are
//! written from.
//!
//! The two NIST files, `tests/fixtures/nist_ftc_11_asme1_rb.stp` and
//! `tests/fixtures/nist_ctc_03_asme1_rc.stp`, are test parts of the NIST MBE
//! PMI Validation and Conformance Testing Project, from its AP203
//! geometry-only set, kept as NIST publishes them, courtesy of the National
//! Institute of Standards and Technology. A commercial CAD program exported
//! each; NIST removed which one. NIST states that they can be used without any
//! restrictions, and asks to be credited for them, which this paragraph is.
//!
//! The two fixtures whose curves are rational B-splines,
//! `tests/fixtures/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step`
//! and
//! `tests/fixtures/a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step`,
//! are made by `tests/fixtures/write_the_rational_b_spline_fixtures.py` out of
//! two fixtures beside them, each curve written as OpenCascade writes a
//! rational one: a complex instance of its seven records in alphabetical
//! order. The rims are the circle itself, of degree two in four quarter arcs,
//! weighed 1 and √2/2 by turns. Each meet is FreeCAD's own B-spline run at
//! another pace: its poles kept, its knots moved, and its poles weighed from
//! about a sixth to ten. Read without their weights, the rims would stray a
//! quarter of a millimetre off the circle and the meets five hundredths of a
//! millimetre off the meet, far past what either file's uncertainty allows.
//!
//! The two fixtures whose B-spline edges run between a face and itself or
//! between two faces on one surface,
//! `tests/fixtures/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step`
//! and `tests/fixtures/a_shaft_split_in_halves_along_b_spline_edges.step`, are
//! made by `tests/fixtures/write_the_seam_fixtures.py` in the way OpenCascade
//! writes for FreeCAD. The first is FreeCAD's chamfered shaft, the seam of its
//! wall written as a B-spline of degree one, as OpenCascade writes a line it
//! converts, and the seam of its chamfer as one of degree three. The second is
//! written whole: a shaft whose wall is two half faces, each on a cylindrical
//! surface of its own, parted by two rulings written as B-splines.
//!
//! The four fixtures whose surfaces are swept,
//! `tests/fixtures/a_*_written_with_surfaces_of_revolution.step` and
//! `tests/fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step`,
//! are made by `tests/fixtures/write_the_swept_surface_fixtures.py` out of
//! FreeCAD's exports of the same parts, every other instance left as FreeCAD
//! wrote it. Each cylinder, cone, sphere and torus of a turned part is written
//! as the line or the circle it turns about its axis, and each plane and the
//! hole's wall of the box as the line or the circle it raises. The axis or the
//! vector, and the curve, run each of the four ways they can, in turns, and
//! where the two together turn the surface's normal over, the face's sense is
//! turned over with it, so that every face faces where FreeCAD's did.
//!
//! The fixtures whose edges are trimmed curves and polylines, whose faces are
//! offset surfaces, and those written again in inches,
//! `tests/fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step`,
//! `tests/fixtures/a_*_whose_faces_are_offsets_of_analytic_surfaces*.step`,
//! `tests/fixtures/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step`
//! and `tests/fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches.step`,
//! are made by `tests/fixtures/write_the_trimmed_offset_and_inch_fixtures.py`
//! out of FreeCAD's exports and the swept fixtures. Each straight edge of the
//! box is in turn a trimmed line, trimmed by points, by parameters, by both,
//! or against a line running the other way, or a polyline of its two ends;
//! one rim of the hole is its circle trimmed from 0 to 2π, the other a circle
//! turning the other way trimmed from 2π back to 0. Each plane is offset by 5
//! or -5 from a parallel plane facing either way, the face turned over where
//! the plane it comes from faces the other way; the box's hole is offset from
//! a cylinder of radius 9 by -3, the dome's wall from one of radius 10 by 5,
//! its half ball from a ball of radius 20 by -5.
//!
//! Closes #1198.
//! - A file using each form above, written the way OpenCascade writes it,
//!   reads exactly — no test: it is answered form by form, in the seven
//!   bullets below. "Reads exactly" is what #1185's tests mean by it: the
//!   body is exact, encloses the expected volume within the kernel's
//!   tolerance times its area, and answers to as many faces as the file has.
//!   FreeCAD 26.3 writes only the fifth form for the parts below, so the
//!   fixtures of the six others are written by hand in the style of an
//!   OpenCascade AP214 export, as #1185's were, and came out of no real CAD
//!   program
//! - the first form, rational B-splines, which OpenCascade writes as complex
//!   instances: a circle written as a rational B-spline reads back on the
//!   kernel's circle, and a meet curve is rebuilt from its two faces as
//!   Larissa's own B-splines are —
//!   `a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines_reads_exact`,
//!   `a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines_reads_exact`
//! - the second form, a B-spline edge between a face and itself, or shared
//!   by more than two faces, the seam of a periodic face being one case. As
//!   the comment on the issue reads it: a periodic face's seam written as a
//!   B-spline, an edge one face uses twice, reads, on a cylinder and on a
//!   cone — `a_chamfered_shaft_whose_seams_are_written_as_b_splines_reads_exact`;
//!   so does a B-spline edge between two faces on one same surface, as where
//!   OpenCascade splits a periodic face in halves, whether the two faces name
//!   one surface or two equal ones —
//!   `a_shaft_whose_wall_is_split_in_halves_along_b_spline_edges_reads_exact`;
//!   and an edge used by more than two faces, which no manifold solid has,
//!   is still declined by name —
//!   `a_b_spline_edge_used_by_more_than_two_faces_is_declined_by_name`. Found
//!   on the way: a seam round a torus, along a parallel and along a meridian,
//!   and a meridian seam of a sphere, written as rational B-spline circles,
//!   read too —
//!   `a_ring_whose_seams_are_written_as_rational_b_spline_circles_reads_exact`,
//!   `a_turned_dome_whose_meridian_seam_is_written_as_a_rational_b_spline_reads_exact`
//! - the third form, `SURFACE_OF_REVOLUTION` of a line or a circle, which is
//!   a cone, a cylinder, a sphere or a torus: a line along the axis turned
//!   into a cylinder, a slanted one into a cone, a circle about a point of the
//!   axis into a sphere and one about a point off it into a torus, each face
//!   facing the way it should whichever way the axis and the curve run —
//!   `a_turned_part_written_with_surfaces_of_revolution_reads_exact`; and
//!   `SURFACE_OF_LINEAR_EXTRUSION` of a line or a circle, which is a plane or
//!   a cylinder —
//!   `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_reads_exact`.
//!   Found on the way: a circle raised at a slant sweeps an elliptic wall,
//!   and reads as one —
//!   `a_circle_raised_at_a_slant_reads_as_the_elliptic_wall_it_sweeps`; a
//!   skew line turned about an axis sweeps a hyperboloid, and is declined by
//!   its face and the keyword of its surface —
//!   `a_skew_line_turned_about_an_axis_is_declined_by_name`; and the swept
//!   curves' points and radii are read in the file's unit, the box written
//!   in inches reading at its true size —
//!   `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches_reads_at_its_true_size`
//! - the fourth form, `TRIMMED_CURVE`, `POLYLINE` and `OFFSET_SURFACE` of an
//!   analytic surface, where the result is analytic: a trimmed line or circle,
//!   whichever way it is trimmed and whichever way it runs against the curve
//!   it trims, and a polyline of two points, as an edge —
//!   `a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines_reads_exact`;
//!   a plane, a cylinder and a sphere offset into another of their kind, the
//!   distance along the normal of the surface it is offset from and in the
//!   file's unit —
//!   `a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_reads_exact`,
//!   `a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces_reads_exact`.
//!   CTC-03, which NIST writes with trimmed curves, read before this form:
//!   they draw a wireframe beside its solid, which the reader never walks.
//!   Found on the way: each trim stands on its edge's vertex, and one a
//!   millimetre off, a point or a parameter, is declined by its edge —
//!   `a_trim_standing_a_millimetre_off_its_vertex_is_declined_by_its_edge`;
//!   a polyline bent at a third point is several lines and no one curve, and
//!   is declined by name — `a_polyline_bent_at_a_third_point_is_declined_by_name`;
//!   a cone and a torus offset into their own kind read too —
//!   `a_cone_and_a_torus_offset_into_their_own_kind_read_exact`; and an offset
//!   to a tube of no width is declined by name —
//!   `an_offset_to_no_radius_is_declined_by_name`
//! - the fifth form, `BREP_WITH_VOIDS`, a solid with an inner shell, which
//!   FreeCAD writes through OpenCascade as an `ORIENTED_CLOSED_SHELL` turned
//!   inside out: a ball's void, which has no edge —
//!   `a_box_with_a_spherical_void_freecad_exported_opens_exact`; and a
//!   cube's, whose loops turn inside out with its faces, the void standing
//!   where the file puts it and facing into itself —
//!   `a_box_with_a_cubic_void_freecad_exported_opens_exact`; while a void
//!   written as a plain `CLOSED_SHELL`, where the standard asks for an
//!   oriented one, is declined by that keyword —
//!   `a_void_written_as_a_plain_closed_shell_is_declined_by_its_keyword`
//! - the sixth form, ends laid back on their curve: a vertex shared by
//!   several edges and standing within the file's declared uncertainty of a
//!   conic is laid back onto it, rather than kept where the file put it; the
//!   body read, written back out by `step::of`, has the vertex on the circle
//!   to the last digits —
//!   `a_vertex_within_the_declared_uncertainty_of_a_circle_is_laid_back_onto_it`;
//!   and, as the decision comment reads it, a vertex within the uncertainty
//!   of a curve no conic holds is left where the file puts it —
//!   `a_vertex_within_the_declared_uncertainty_of_a_meet_is_left_where_the_file_puts_it`
//! - the seventh form, angles everywhere: the plane-angle unit applies to
//!   every angle the reader reads. It reads two: a cone's semi-angle, in the
//!   unit since #1185, and since the fourth form the parameter a
//!   `TRIMMED_CURVE` trims a circle or an ellipse at, which ISO 10303-42
//!   writes as an angle. A surface of revolution, an extrusion and an offset
//!   carry none, and no other number the reader takes is an angle. The rims
//!   of the trimmed box written in degrees, under a degree written the way
//!   OpenCascade writes one, read to the same body as in radians —
//!   `a_circle_trimmed_at_parameters_written_in_degrees_reads_to_the_same_body_as_in_radians`;
//!   and the same trims under a unit of radians are declined by their edge,
//!   which is what shows the unit is read —
//!   `a_circle_trimmed_in_degrees_under_a_unit_of_radians_is_declined_by_its_edge`
//! - A STEP actually exported by FreeCAD, and one by another CAD program,
//!   opens exactly. "Opens exactly" is the decision comment's reading: the
//!   whole file reads with no decline, to an exact body answering to the
//!   file's faces. A FreeCAD part encloses, within the kernel's tolerance
//!   times its area, the volume of a closed form or of the same part built
//!   by the kernel, never FreeCAD's own figure, which OpenCascade
//!   approximates; and it spans the box it was drawn in —
//!   `a_box_with_a_hole_freecad_exported_opens_exact`,
//!   `a_turned_shaft_with_a_cone_freecad_exported_opens_exact`,
//!   `a_turned_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact`,
//!   `a_turned_dome_freecad_exported_opens_exact`,
//!   `a_box_with_rounded_upright_edges_freecad_exported_opens_exact`,
//!   `a_box_with_every_edge_rounded_freecad_exported_opens_exact`,
//!   `a_chamfered_shaft_freecad_exported_opens_exact`,
//!   `a_ball_freecad_exported_opens_exact`,
//!   `a_ring_freecad_exported_opens_exact`,
//!   `a_cone_to_a_point_freecad_exported_opens_exact`,
//!   `a_shaft_cut_at_a_slant_freecad_exported_opens_exact`,
//!   `a_shaft_drilled_from_the_side_freecad_exported_opens_exact`,
//!   `a_shaft_drilled_beside_its_axis_freecad_exported_opens_exact`,
//!   `a_ball_drilled_beside_its_centre_freecad_exported_opens_exact`,
//!   `a_plate_with_a_countersunk_hole_freecad_exported_opens_exact`,
//!   `a_box_with_a_spherical_void_freecad_exported_opens_exact`,
//!   `a_box_with_a_cubic_void_freecad_exported_opens_exact`.
//!   A NIST part gives no volume, and spans the box its own vertices span
//!   within the uncertainty the file declares —
//!   `the_part_nist_published_as_ctc_03_opens_exact`; but every vertex of
//!   FTC-11 stands on one half-plane, so the box of that washer is read off
//!   its circles and its tori instead, and its section, closed in form, holds
//!   it to its volume besides —
//!   `the_washer_nist_published_as_ftc_11_opens_exact`
//! - from the issue's "What must not break", everything
//!   `a_part_read_from_step.rs` reads today still reads, at the same
//!   tolerance — no test: that file's own tests are the net, and this issue
//!   changes none of them
//! - from the issue's "What must not break", a surface no analytic kind holds
//!   is still declined by name, never approximated: a surface of revolution
//!   of a B-spline curve, and an offset of a B-spline surface, are declined by
//!   the face that lies on them —
//!   `a_surface_of_revolution_of_a_b_spline_curve_is_declined_by_name`,
//!   `an_offset_of_a_b_spline_surface_is_declined_by_name`; and so is a face
//!   on a rational B-spline surface, the commonest free-form face, which
//!   OpenCascade writes as a complex instance, by the face and the keyword
//!   that says which kind of surface it is —
//!   `a_face_on_a_rational_b_spline_surface_is_declined_by_its_number_its_name_and_its_surface`

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::step::Unread;
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, step};

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn exact(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    Body::default()
        .tool_raised(&exact(outline), frame, frame.normal() * height)
        .expect("the exact kernel raises it")
}

fn on_a_part(tool: Body) -> Body {
    Body::default()
        .union(&tool)
        .expect("the part takes the tool")
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// A ball of radius 15: a half disc turned about the sketch's Y axis, the
/// half circle sampled as the drawing it was read from.
fn ball() -> Body {
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| DVec2::from_angle(-FRAC_PI_2 + PI * f64::from(step) / 32.0) * 15.0)
        .collect();
    let sampled: &'static [DVec2] = Box::leak(sampled.into_boxed_slice());
    let profile = Profile {
        exact: Some((
            Contour {
                corners: vec![DVec2::new(0.0, -15.0), DVec2::new(0.0, 15.0)],
                runs: vec![
                    Run::Round {
                        center: DVec2::ZERO,
                        turn: PI,
                    },
                    Run::Straight,
                ],
            },
            Vec::new(),
        )),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let about_y = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    on_a_part(
        Body::default()
            .tool_turned(&profile, GROUND, &Turn::of(about_y, TAU, 1e-4, &profile))
            .expect("the exact kernel turns it"),
    )
}

/// The shaft FreeCAD drills: radius 10 standing from 0 to 40, drilled through
/// along X by a hole of radius 4 about the line `y = across, z = 20`, from
/// `x = -20` to `x = 20`.
fn drilled_shaft(across: f64) -> Body {
    let side = Frame {
        origin: DVec3::new(-20.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    on_a_part(raised(disc(DVec2::ZERO, 10.0), GROUND, 40.0))
        .difference(&raised(disc(DVec2::new(across, 20.0), 4.0), side, 40.0))
        .expect("the exact kernel drills it")
}

/// The ball FreeCAD drills: radius 15 about the origin, drilled through along
/// Z by a hole of radius 5 about the line `x = 4, y = 0`, from `z = -20` to
/// `z = 20`.
fn drilled_ball() -> Body {
    let below = Frame {
        origin: DVec3::new(0.0, 0.0, -20.0),
        ..GROUND
    };
    ball()
        .difference(&raised(disc(DVec2::new(4.0, 0.0), 5.0), below, 40.0))
        .expect("the exact kernel drills it")
}

/// The faces a body answers to, which is what a click can light: each number
/// a step gave that a face of it still carries, and each piece a cut parted
/// from a face, numbered past every step's.
fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

/// The area of the body's surface as its triangles draw it.
fn area(body: &Body) -> f64 {
    body.triangles()
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum()
}

/// What a part is to open as: the faces it answers to, the matter it
/// encloses, the area its tolerance on that matter is weighed by, and the
/// lowest and the highest corner of its box.
struct Expected {
    faces: usize,
    volume: f64,
    area: f64,
    low: DVec3,
    high: DVec3,
}

impl Expected {
    /// The part the kernel builds of the same operations: its volume, its
    /// area and its box, and the faces the file gives it.
    fn built(body: &Body, faces: usize) -> Expected {
        let (low, high) = body.bounds().expect("the part built holds matter");
        Expected {
            faces,
            volume: body.volume(),
            area: area(body),
            low,
            high,
        }
    }
}

/// The body a file another CAD program wrote opens as, read in millimetres:
/// exact, answering to the faces expected, enclosing the volume expected
/// within the kernel's tolerance times the area — all a surface moved by the
/// tolerance can change — and spanning the box expected within the
/// tolerance.
fn opens_exact(text: &str, part: &str, expected: Expected) -> Body {
    let read =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("{part} does not open: {unread:?}"));

    assert!(read.is_exact(), "{part} opens on the flats, not exact");
    assert_eq!(
        faces(&read),
        expected.faces,
        "{part} answers to {} faces, the file holds {}",
        faces(&read),
        expected.faces
    );
    let reach = expected.low.abs().max(expected.high.abs()).max_element();
    let tolerance = Scale::HAIR * Scale::of(reach).eps();
    let allowed = tolerance * expected.area;
    assert!(
        (read.volume() - expected.volume).abs() <= allowed,
        "{part} encloses {} mm³, the part drawn {} mm³ — {} apart, {allowed} allowed",
        read.volume(),
        expected.volume,
        (read.volume() - expected.volume).abs()
    );
    let (low, high) = read.bounds().expect("the body read holds matter");
    assert!(
        (low - expected.low).abs().max_element() <= tolerance
            && (high - expected.high).abs().max_element() <= tolerance,
        "{part} spans {low} to {high}, the part drawn {} to {}",
        expected.low,
        expected.high
    );
    read
}

/// A block 40 by 30 by 20, bored through its height by a hole of radius 6
/// about `(20, 15)`.
fn the_block_bored_by_freecad() -> Expected {
    let section = 40.0 * 30.0 - PI * 6.0 * 6.0;
    Expected {
        faces: 7,
        volume: section * 20.0,
        area: 2.0 * section + 2.0 * (40.0 + 30.0) * 20.0 + TAU * 6.0 * 20.0,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 30.0, 20.0),
    }
}

#[test]
fn a_box_with_a_hole_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step"),
        "the box with a hole FreeCAD exported",
        the_block_bored_by_freecad(),
    );
}

/// Turned about Z: radius 20 from 0 to 10, a cone narrowing to radius 12 from
/// 10 to 18, radius 12 up to 40.
fn the_turned_shaft_with_a_cone() -> Expected {
    let cone = PI * 8.0 / 3.0 * (20.0 * 20.0 + 20.0 * 12.0 + 12.0 * 12.0);
    let slant = (8.0f64 * 8.0 + 8.0 * 8.0).sqrt();
    Expected {
        faces: 5,
        volume: PI * 20.0 * 20.0 * 10.0 + cone + PI * 12.0 * 12.0 * 22.0,
        area: PI * 20.0 * 20.0
            + TAU * 20.0 * 10.0
            + PI * (20.0 + 12.0) * slant
            + TAU * 12.0 * 22.0
            + PI * 12.0 * 12.0,
        low: DVec3::new(-20.0, -20.0, 0.0),
        high: DVec3::new(20.0, 20.0, 40.0),
    }
}

#[test]
fn a_turned_shaft_with_a_cone_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step"),
        "the turned shaft with a cone FreeCAD exported",
        the_turned_shaft_with_a_cone(),
    );
}

/// Turned about Z: radius 20 from 0 to 10, a quarter round of radius 6 about
/// the circle of radius 14 at 10 up to radius 14 at 16, radius 14 up to 40.
/// The round's matter and its face are a quarter disc and a quarter circle
/// turned, by Pappus.
fn the_turned_shaft_with_a_rounded_shoulder() -> Expected {
    let quarter_disc = PI * 6.0 * 6.0 / 4.0;
    let quarter_circle = PI * 6.0 / 2.0;
    Expected {
        faces: 5,
        volume: PI * 20.0 * 20.0 * 10.0
            + PI * 14.0 * 14.0 * 30.0
            + TAU * (14.0 + 4.0 * 6.0 / (3.0 * PI)) * quarter_disc,
        area: PI * 20.0 * 20.0
            + TAU * 20.0 * 10.0
            + TAU * (14.0 + 2.0 * 6.0 / PI) * quarter_circle
            + TAU * 14.0 * 24.0
            + PI * 14.0 * 14.0,
        low: DVec3::new(-20.0, -20.0, 0.0),
        high: DVec3::new(20.0, 20.0, 40.0),
    }
}

#[test]
fn a_turned_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step"),
        "the turned shaft with a rounded shoulder FreeCAD exported",
        the_turned_shaft_with_a_rounded_shoulder(),
    );
}

/// Turned about Z: radius 15 from 0 to 20, under a half ball of radius 15.
fn the_turned_dome() -> Expected {
    Expected {
        faces: 3,
        volume: PI * 15.0 * 15.0 * 20.0 + 2.0 / 3.0 * PI * 15.0 * 15.0 * 15.0,
        area: PI * 15.0 * 15.0 + TAU * 15.0 * 20.0 + TAU * 15.0 * 15.0,
        low: DVec3::new(-15.0, -15.0, 0.0),
        high: DVec3::new(15.0, 15.0, 35.0),
    }
}

#[test]
fn a_turned_dome_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_dome_exported_by_freecad.step"),
        "the turned dome FreeCAD exported",
        the_turned_dome(),
    );
}

/// A block 40 by 30 by 20, its four upright edges rounded by 4.
fn the_box_with_rounded_upright_edges() -> Expected {
    let section = 40.0 * 30.0 - (4.0 - PI) * 4.0 * 4.0;
    let round = 2.0 * (40.0 + 30.0) - 8.0 * 4.0 + TAU * 4.0;
    Expected {
        faces: 10,
        volume: section * 20.0,
        area: 2.0 * section + round * 20.0,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 30.0, 20.0),
    }
}

const BOX_WITH_ROUNDED_UPRIGHT_EDGES: &str =
    include_str!("fixtures/a_box_with_rounded_upright_edges_exported_by_freecad.step");

#[test]
fn a_box_with_rounded_upright_edges_freecad_exported_opens_exact() {
    opens_exact(
        BOX_WITH_ROUNDED_UPRIGHT_EDGES,
        "the box with rounded upright edges FreeCAD exported",
        the_box_with_rounded_upright_edges(),
    );
}

/// A block 40 by 30 by 20, every edge rounded by 4: the block 32 by 22 by 12
/// inside it grown by a ball of radius 4, its faces, a quarter cylinder along
/// each edge and an eighth of a ball at each corner.
#[test]
fn a_box_with_every_edge_rounded_freecad_exported_opens_exact() {
    let (a, b, c, r) = (32.0, 22.0, 12.0, 4.0);
    let sides = 2.0 * (a * b + b * c + c * a);
    opens_exact(
        include_str!("fixtures/a_box_with_every_edge_rounded_exported_by_freecad.step"),
        "the box with every edge rounded FreeCAD exported",
        Expected {
            faces: 26,
            volume: a * b * c + sides * r + PI * (a + b + c) * r * r + 4.0 / 3.0 * PI * r * r * r,
            area: sides + TAU * (a + b + c) * r + 4.0 * PI * r * r,
            low: DVec3::ZERO,
            high: DVec3::new(40.0, 30.0, 20.0),
        },
    );
}

/// A shaft of radius 10 standing from 0 to 30, its top edge chamfered by 2:
/// a ring of a right triangle of legs 2 taken away, by Pappus.
fn the_chamfered_shaft() -> Expected {
    let ring = TAU * (10.0 - 2.0 / 3.0) * (2.0 * 2.0 / 2.0);
    let slant = (2.0f64 * 2.0 + 2.0 * 2.0).sqrt();
    Expected {
        faces: 4,
        volume: PI * 10.0 * 10.0 * 30.0 - ring,
        area: PI * 10.0 * 10.0 + TAU * 10.0 * 28.0 + PI * (10.0 + 8.0) * slant + PI * 8.0 * 8.0,
        low: DVec3::new(-10.0, -10.0, 0.0),
        high: DVec3::new(10.0, 10.0, 30.0),
    }
}

#[test]
fn a_chamfered_shaft_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_chamfered_shaft_exported_by_freecad.step"),
        "the chamfered shaft FreeCAD exported",
        the_chamfered_shaft(),
    );
}

/// A ball of radius 15 about the origin.
#[test]
fn a_ball_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_ball_exported_by_freecad.step"),
        "the ball FreeCAD exported",
        Expected {
            faces: 1,
            volume: 4.0 / 3.0 * PI * 15.0 * 15.0 * 15.0,
            area: 4.0 * PI * 15.0 * 15.0,
            low: DVec3::splat(-15.0),
            high: DVec3::splat(15.0),
        },
    );
}

/// A torus about Z through the origin, of major radius 20 and minor radius 5.
fn the_ring() -> Expected {
    Expected {
        faces: 1,
        volume: TAU * 20.0 * PI * 5.0 * 5.0,
        area: TAU * 20.0 * TAU * 5.0,
        low: DVec3::new(-25.0, -25.0, -5.0),
        high: DVec3::new(25.0, 25.0, 5.0),
    }
}

const RING: &str = include_str!("fixtures/a_ring_exported_by_freecad.step");

#[test]
fn a_ring_freecad_exported_opens_exact() {
    opens_exact(RING, "the ring FreeCAD exported", the_ring());
}

/// A cone about Z of radius 10 on the ground, its apex at 25.
#[test]
fn a_cone_to_a_point_freecad_exported_opens_exact() {
    let slant = (10.0f64 * 10.0 + 25.0 * 25.0).sqrt();
    opens_exact(
        include_str!("fixtures/a_cone_to_a_point_exported_by_freecad.step"),
        "the cone to a point FreeCAD exported",
        Expected {
            faces: 2,
            volume: PI * 10.0 * 10.0 * 25.0 / 3.0,
            area: PI * 10.0 * 10.0 + PI * 10.0 * slant,
            low: DVec3::new(-10.0, -10.0, 0.0),
            high: DVec3::new(10.0, 10.0, 25.0),
        },
    );
}

/// A shaft of radius 10 standing from 0, everything above the plane
/// `z = 25 + y tan 30°` taken away: as much matter as the shaft 25 high, and
/// a top an ellipse of half-axes 10 and 10 / cos 30°.
#[test]
fn a_shaft_cut_at_a_slant_freecad_exported_opens_exact() {
    let lean = 30f64.to_radians();
    opens_exact(
        include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step"),
        "the shaft cut at a slant FreeCAD exported",
        Expected {
            faces: 3,
            volume: PI * 10.0 * 10.0 * 25.0,
            area: PI * 10.0 * 10.0 + PI * 10.0 * 10.0 / lean.cos() + TAU * 10.0 * 25.0,
            low: DVec3::new(-10.0, -10.0, 0.0),
            high: DVec3::new(10.0, 10.0, 25.0 + 10.0 * lean.tan()),
        },
    );
}

#[test]
fn a_shaft_drilled_from_the_side_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_shaft_drilled_from_the_side_exported_by_freecad.step"),
        "the shaft drilled from the side FreeCAD exported",
        Expected::built(&drilled_shaft(0.0), 4),
    );
}

#[test]
fn a_shaft_drilled_beside_its_axis_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_shaft_drilled_beside_its_axis_exported_by_freecad.step"),
        "the shaft drilled beside its axis FreeCAD exported",
        Expected::built(&drilled_shaft(3.0), 4),
    );
}

#[test]
fn a_ball_drilled_beside_its_centre_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_ball_drilled_beside_its_centre_exported_by_freecad.step"),
        "the ball drilled beside its centre FreeCAD exported",
        Expected::built(&drilled_ball(), 2),
    );
}

/// A plate 40 by 40 by 10, bored through at `(20, 20)` by a hole of radius 4,
/// countersunk from radius 4 at 5 up to radius 9 at its top.
#[test]
fn a_plate_with_a_countersunk_hole_freecad_exported_opens_exact() {
    let countersink = PI * 5.0 / 3.0 * (4.0 * 4.0 + 4.0 * 9.0 + 9.0 * 9.0);
    let slant = (5.0f64 * 5.0 + 5.0 * 5.0).sqrt();
    opens_exact(
        include_str!("fixtures/a_plate_with_a_countersunk_hole_exported_by_freecad.step"),
        "the plate with a countersunk hole FreeCAD exported",
        Expected {
            faces: 8,
            volume: 40.0 * 40.0 * 10.0 - PI * 4.0 * 4.0 * 5.0 - countersink,
            area: (40.0 * 40.0 - PI * 9.0 * 9.0)
                + (40.0 * 40.0 - PI * 4.0 * 4.0)
                + 4.0 * 40.0 * 10.0
                + TAU * 4.0 * 5.0
                + PI * (4.0 + 9.0) * slant,
            low: DVec3::ZERO,
            high: DVec3::new(40.0, 40.0, 10.0),
        },
    );
}

/// A cube of side 40, hollowed by a ball of radius 10 about its centre, which
/// FreeCAD writes as a `BREP_WITH_VOIDS`: the cube's shell, and the ball's as
/// an `ORIENTED_CLOSED_SHELL` turned inside out.
#[test]
fn a_box_with_a_spherical_void_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step"),
        "the box with a spherical void FreeCAD exported",
        Expected {
            faces: 7,
            volume: 40.0 * 40.0 * 40.0 - 4.0 / 3.0 * PI * 10.0 * 10.0 * 10.0,
            area: 6.0 * 40.0 * 40.0 + 4.0 * PI * 10.0 * 10.0,
            low: DVec3::ZERO,
            high: DVec3::splat(40.0),
        },
    );
}

const BOX_WITH_A_CUBIC_VOID: &str =
    include_str!("fixtures/a_box_with_a_cubic_void_exported_by_freecad.step");

/// A cube of side 40, hollowed by a cube of side 10 from `(10, 12, 14)` to
/// `(20, 22, 24)`, which FreeCAD writes as a `BREP_WITH_VOIDS`: the void's
/// faces and their loops written as the small cube's own, and its
/// `ORIENTED_CLOSED_SHELL` turning them all inside out. A ray from within the
/// void meets its ceiling first, facing down into it.
#[test]
fn a_box_with_a_cubic_void_freecad_exported_opens_exact() {
    let read = opens_exact(
        BOX_WITH_A_CUBIC_VOID,
        "the box with a cubic void FreeCAD exported",
        Expected {
            faces: 12,
            volume: 40.0 * 40.0 * 40.0 - 10.0 * 10.0 * 10.0,
            area: 6.0 * 40.0 * 40.0 + 6.0 * 10.0 * 10.0,
            low: DVec3::ZERO,
            high: DVec3::splat(40.0),
        },
    );

    let hit = read
        .ray_hit(DVec3::new(15.0, 17.0, 19.0), DVec3::Z)
        .expect("a ray from within the void meets the box");
    assert!(
        (hit.distance - 5.0).abs() <= 1e-9 && hit.normal.dot(DVec3::NEG_Z) > 1.0 - 1e-9,
        "a ray up from the void's middle meets a face {} away facing {}, not its ceiling 5 \
         away facing down",
        hit.distance,
        hit.normal
    );
}

/// The box with a cubic void, its `BREP_WITH_VOIDS` naming the void's
/// `CLOSED_SHELL` itself rather than the `ORIENTED_CLOSED_SHELL` holding it.
#[test]
fn a_void_written_as_a_plain_closed_shell_is_declined_by_its_keyword() {
    let (oriented, plain) = (
        "#15 = BREP_WITH_VOIDS('',#16,(#165));",
        "#166 = CLOSED_SHELL(",
    );
    assert!(
        BOX_WITH_A_CUBIC_VOID.contains(oriented) && BOX_WITH_A_CUBIC_VOID.contains(plain),
        "the box with a cubic void no longer names its void #165, held in #166"
    );
    let text = BOX_WITH_A_CUBIC_VOID.replace(oriented, "#15 = BREP_WITH_VOIDS('',#16,(#166));");

    let unread = step::read(&text, 1.0).expect_err("a void of a plain closed shell is read");

    assert!(
        matches!(
            &unread,
            Unread::Unheld { entity: 166, keyword } if keyword == "CLOSED_SHELL"
        ),
        "a void of a plain closed shell is declined as {unread:?}, not as the closed shell #166"
    );
}

/// The box with a hole of the rational fixtures: 52.4 by 31.7 by 12.3, bored
/// through its height by a hole of radius 4.35 about `(17.9, 13.3)`.
fn the_box_with_a_hole() -> Expected {
    let (width, depth, height, radius) = (52.4, 31.7, 12.3, 4.35);
    let section = width * depth - PI * radius * radius;
    Expected {
        faces: 7,
        volume: section * height,
        area: 2.0 * section + 2.0 * (width + depth) * height + TAU * radius * height,
        low: DVec3::ZERO,
        high: DVec3::new(width, depth, height),
    }
}

#[test]
fn a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step"
        ),
        "the box with a hole whose rims are written as rational B-splines",
        the_box_with_a_hole(),
    );
}

#[test]
fn a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step"
        ),
        "the shaft drilled from the side whose meets are written as rational B-splines",
        Expected::built(&drilled_shaft(0.0), 4),
    );
}

/// The section of FTC-11 by a half-plane through its axis, Z: a band from
/// radius 16 to 31.5 and from -1.5 to 0, and on top of it two beads, arcs of
/// radius 1.5 about the points at radius 17.5 and 30 on the ground, with the
/// flat at 0.425 between them. Turned, by Pappus, into the volume and the
/// area of the washer.
fn the_washer_s_volume_and_area() -> (f64, f64) {
    let (tube, flat) = (1.5f64, 0.425f64);
    let meets = (flat / tube).asin();
    let (inner, outer) = (17.5, 30.0);
    let (from, to) = (inner + tube * meets.cos(), outer - tube * meets.cos());
    let under = |centre: f64, from: f64, to: f64| {
        let swept =
            |t: f64| centre * (t / 2.0 - (2.0 * t).sin() / 4.0) + tube * t.sin().powi(3) / 3.0;
        TAU * tube * tube * (swept(to) - swept(from))
    };
    let along = |centre: f64, from: f64, to: f64| {
        let swept = |t: f64| centre * t + tube * t.sin();
        TAU * tube * (swept(to) - swept(from))
    };
    let band = PI * (31.5 * 31.5 - 16.0 * 16.0);
    let between = PI * (to * to - from * from);
    let volume =
        band * 1.5 + under(inner, meets, PI) + between * flat + under(outer, 0.0, PI - meets);
    let area = TAU * 16.0 * 1.5
        + TAU * 31.5 * 1.5
        + band
        + between
        + along(inner, meets, PI)
        + along(outer, 0.0, PI - meets);
    (volume, area)
}

#[test]
fn the_washer_nist_published_as_ftc_11_opens_exact() {
    let (volume, area) = the_washer_s_volume_and_area();
    opens_exact(
        include_str!("fixtures/nist_ftc_11_asme1_rb.stp"),
        "FTC-11, as NIST publishes it",
        Expected {
            faces: 6,
            volume,
            area,
            low: DVec3::new(-31.5, -31.5, -1.5),
            high: DVec3::new(31.5, 31.5, 1.5),
        },
    );
}

#[test]
fn the_part_nist_published_as_ctc_03_opens_exact() {
    const INCH: f64 = 25.4;
    let read = step::read(include_str!("fixtures/nist_ctc_03_asme1_rc.stp"), 1.0)
        .unwrap_or_else(|unread| panic!("CTC-03, as NIST publishes it, does not open: {unread:?}"));

    assert!(read.is_exact(), "CTC-03 opens on the flats, not exact");
    assert_eq!(
        faces(&read),
        139,
        "CTC-03 answers to {} faces, the file holds 139",
        faces(&read)
    );
    let vertices_low = DVec3::new(-9.82523965131532, -1.0244429976241e-16, 0.0) * INCH;
    let vertices_high = DVec3::new(2.10245064736294, 19.112, 6.40473030437686) * INCH;
    let uncertainty = 7.8740157480315e-7 * INCH;
    let (low, high) = read.bounds().expect("CTC-03 holds matter");
    assert!(
        (low - vertices_low).abs().max_element() <= uncertainty
            && (high - vertices_high).abs().max_element() <= uncertainty,
        "CTC-03 spans {low} to {high}, its vertices {vertices_low} to {vertices_high}"
    );
}

#[test]
fn a_chamfered_shaft_whose_seams_are_written_as_b_splines_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step"),
        "the chamfered shaft whose seams are written as B-splines",
        the_chamfered_shaft(),
    );
}

const SHAFT_SPLIT_IN_HALVES: &str =
    include_str!("fixtures/a_shaft_split_in_halves_along_b_spline_edges.step");

/// The line of the shaft split in halves that sets its second half on a
/// cylindrical surface of its own, `#67`, and the same line setting it on
/// the first half's, `#55`.
const SECOND_HALF_ON_ITS_OWN_SURFACE: &str = "#74 = ADVANCED_FACE('',(#73),#67,.T.);";
const SECOND_HALF_ON_THE_FIRST_S_SURFACE: &str = "#74 = ADVANCED_FACE('',(#73),#55,.T.);";

/// A shaft of radius 10 standing from 0 to 30 about Z.
fn the_shaft_split_in_halves() -> Expected {
    Expected {
        faces: 4,
        volume: PI * 10.0 * 10.0 * 30.0,
        area: 2.0 * PI * 10.0 * 10.0 + TAU * 10.0 * 30.0,
        low: DVec3::new(-10.0, -10.0, 0.0),
        high: DVec3::new(10.0, 10.0, 30.0),
    }
}

#[test]
fn a_shaft_whose_wall_is_split_in_halves_along_b_spline_edges_reads_exact() {
    assert!(
        SHAFT_SPLIT_IN_HALVES.contains(SECOND_HALF_ON_ITS_OWN_SURFACE),
        "the shaft split in halves no longer sets its second half on #67"
    );
    let on_one_surface = SHAFT_SPLIT_IN_HALVES.replace(
        SECOND_HALF_ON_ITS_OWN_SURFACE,
        SECOND_HALF_ON_THE_FIRST_S_SURFACE,
    );

    opens_exact(
        SHAFT_SPLIT_IN_HALVES,
        "the shaft split in halves on two equal surfaces",
        the_shaft_split_in_halves(),
    );
    opens_exact(
        &on_one_surface,
        "the shaft split in halves on one surface",
        the_shaft_split_in_halves(),
    );
}

/// `text`, `instances` added at the end of its data section.
fn with_instances_added(text: &str, instances: &[String]) -> String {
    let end = text.rfind("ENDSEC;").expect("the data section closes");
    format!("{}{}\n{}", &text[..end], instances.join("\n"), &text[end..])
}

/// The shaft split in halves, a third face listed in its shell on the first
/// half's surface and its very loop: each edge of that loop, its two
/// B-spline rulings among them, used by three faces.
#[test]
fn a_b_spline_edge_used_by_more_than_two_faces_is_declined_by_name() {
    let shell = "#95 = CLOSED_SHELL('',(#62,#74,#84,#94));";
    assert!(
        SHAFT_SPLIT_IN_HALVES.contains(shell)
            && SHAFT_SPLIT_IN_HALVES.contains("#62 = ADVANCED_FACE('',(#61),#55,.T.);"),
        "the shaft split in halves no longer lists its faces in #95, the first #62"
    );
    let text = with_instances_added(
        &SHAFT_SPLIT_IN_HALVES.replace(shell, "#95 = CLOSED_SHELL('',(#62,#74,#84,#94,#200));"),
        &["#200 = ADVANCED_FACE('',(#61),#55,.T.);".to_owned()],
    );
    let splines: Vec<usize> = (text.lines())
        .filter(|line| line.contains("= B_SPLINE_CURVE_WITH_KNOTS("))
        .map(|line| {
            line.trim_start_matches('#')
                .split_once(" =")
                .and_then(|(number, _)| number.parse().ok())
                .expect("an instance number")
        })
        .collect();

    let unread = step::read(&text, 1.0).expect_err("an edge of three faces is read");

    assert!(
        matches!(
            &unread,
            Unread::Unheld { entity, keyword }
                if keyword == "B_SPLINE_CURVE_WITH_KNOTS" && splines.contains(entity)
        ),
        "an edge of three faces is declined as {unread:?}, not by one of its B-splines {splines:?}"
    );
}

/// The box with a cubic void, its top — face `#88`, on the plane `#107` —
/// named 'Dome' and set on a rational B-spline surface written the way
/// OpenCascade writes one: a complex instance of seven records in
/// alphabetical order, of degree two each way over the top's square, its
/// edges the square's own and its middle raised 10 and weighed 2.
#[test]
fn a_face_on_a_rational_b_spline_surface_is_declined_by_its_number_its_name_and_its_surface() {
    let (face, plane) = (
        "#88 = ADVANCED_FACE('',(#89),#107,.T.);",
        "#107 = PLANE('',#108);",
    );
    assert!(
        BOX_WITH_A_CUBIC_VOID.contains(face) && BOX_WITH_A_CUBIC_VOID.contains(plane),
        "the box with a cubic void no longer sets its top, #88, on the plane #107"
    );
    let poles: Vec<String> = [0.0, 20.0, 40.0]
        .iter()
        .flat_map(|&x| [0.0, 20.0, 40.0].map(|y| (x, y)))
        .enumerate()
        .map(|(rank, (x, y))| {
            let z = if x == 20.0 && y == 20.0 { 50.0 } else { 40.0 };
            format!(
                "#{} = CARTESIAN_POINT('',({x:?},{y:?},{z:?}));",
                1001 + rank
            )
        })
        .collect();
    let dome = "#107 = ( BOUNDED_SURFACE() B_SPLINE_SURFACE(2,2,((#1001,#1002,#1003),\n  \
        (#1004,#1005,#1006),(#1007,#1008,#1009)),.UNSPECIFIED.,.F.,.F.,.F.)\n  \
        B_SPLINE_SURFACE_WITH_KNOTS((3,3),(3,3),(0.,1.),(0.,1.),.UNSPECIFIED.)\n  \
        GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(((1.,1.,1.),\n  \
        (1.,2.,1.),(1.,1.,1.))) REPRESENTATION_ITEM('') SURFACE() );";
    let text = with_instances_added(
        &BOX_WITH_A_CUBIC_VOID
            .replace(face, "#88 = ADVANCED_FACE('Dome',(#89),#107,.T.);")
            .replace(plane, dome),
        &poles,
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 88,
            name: "Dome".to_owned(),
            keyword: "B_SPLINE_SURFACE".to_owned(),
        }),
        "the box is not declined at its top, #88 'Dome', on a rational B-spline surface"
    );
}

/// A circle's arc written the way OpenCascade writes it as a rational
/// B-spline: of degree two, in `quarters` quarter turns about `centre` from
/// `centre + radius * first` towards `second`, the poles on the circle
/// weighed 1 and those at the corners between them √2/2. Handed back as the
/// curve's instance `#number`, and its poles' instances numbered from
/// `#poles` on.
fn rational_arc(
    (number, poles): (usize, usize),
    centre: DVec3,
    (first, second): (DVec3, DVec3),
    radius: f64,
    quarters: usize,
) -> (String, Vec<String>) {
    let ways = [first, second, -first, -second];
    let points: Vec<DVec3> = (0..=2 * quarters)
        .map(|rank| {
            let (quarter, corner) = (rank / 2, rank % 2 == 1);
            let way = if corner {
                ways[quarter % 4] + ways[(quarter + 1) % 4]
            } else {
                ways[quarter % 4]
            };
            centre + way * radius
        })
        .collect();
    let numbered: Vec<String> = (0..points.len())
        .map(|rank| format!("#{}", poles + rank))
        .collect();
    let weights: Vec<&str> = (0..points.len())
        .map(|rank| {
            if rank % 2 == 1 {
                "0.707106781187"
            } else {
                "1."
            }
        })
        .collect();
    let multiplicities: Vec<&str> = (0..=quarters)
        .map(|rank| {
            if rank == 0 || rank == quarters {
                "3"
            } else {
                "2"
            }
        })
        .collect();
    let knots: Vec<String> = (0..=quarters)
        .map(|rank| format!("{:?}", FRAC_PI_2 * rank as f64))
        .collect();
    let closed = if quarters == 4 { ".T." } else { ".F." };
    let curve = format!(
        "#{number} = ( BOUNDED_CURVE() B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,{closed},.F.) \
         B_SPLINE_CURVE_WITH_KNOTS(({}),({}),.UNSPECIFIED.) CURVE() \
         GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) \
         REPRESENTATION_ITEM('') );",
        numbered.join(","),
        multiplicities.join(","),
        knots.join(","),
        weights.join(",")
    );
    let points = (points.iter().zip(&numbered))
        .map(|(point, number)| {
            format!(
                "{number} = CARTESIAN_POINT('',({:?},{:?},{:?}));",
                point.x, point.y, point.z
            )
        })
        .collect();
    (curve, points)
}

/// FreeCAD's ring, both its seams — the parallel `#24`, round the axis, and
/// the meridian `#31`, round the tube — written as rational B-spline
/// circles: each an edge of the torus's one face with itself.
#[test]
fn a_ring_whose_seams_are_written_as_rational_b_spline_circles_reads_exact() {
    let (parallel, meridian) = ("#24 = CIRCLE('',#25,25.);", "#31 = CIRCLE('',#32,5.);");
    assert!(
        RING.contains(parallel) && RING.contains(meridian),
        "FreeCAD's ring no longer writes its seams as the circles #24 and #31"
    );
    let (round_the_axis, round_the_axis_poles) =
        rational_arc((24, 1001), DVec3::ZERO, (DVec3::X, DVec3::Y), 25.0, 4);
    let (round_the_tube, round_the_tube_poles) = rational_arc(
        (31, 1011),
        DVec3::new(20.0, 0.0, 0.0),
        (DVec3::X, DVec3::Z),
        5.0,
        4,
    );
    let text = with_instances_added(
        &RING
            .replace(parallel, &round_the_axis)
            .replace(meridian, &round_the_tube),
        &[round_the_axis_poles, round_the_tube_poles].concat(),
    );

    opens_exact(
        &text,
        "the ring whose seams are written as rational B-spline circles",
        the_ring(),
    );
}

/// FreeCAD's turned dome, the seam of its half ball — the quarter of a
/// meridian `#67` from the rim to the pole — written as a rational B-spline
/// arc.
#[test]
fn a_turned_dome_whose_meridian_seam_is_written_as_a_rational_b_spline_reads_exact() {
    let dome = include_str!("fixtures/a_turned_dome_exported_by_freecad.step");
    let meridian = "#67 = CIRCLE('',#68,15.);";
    assert!(
        dome.contains(meridian),
        "FreeCAD's turned dome no longer writes its half ball's seam as the circle #67"
    );
    let (arc, poles) = rational_arc(
        (67, 1001),
        DVec3::new(0.0, 0.0, 20.0),
        (DVec3::X, DVec3::Z),
        15.0,
        1,
    );
    let text = with_instances_added(&dome.replace(meridian, &arc), &poles);

    opens_exact(
        &text,
        "the turned dome whose meridian seam is written as a rational B-spline",
        the_turned_dome(),
    );
}

#[test]
fn a_turned_part_written_with_surfaces_of_revolution_reads_exact() {
    let parts = [
        (
            include_str!(
                "fixtures/a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step"
            ),
            "the turned shaft with a rounded shoulder, its cylinders and its torus turned lines and a circle",
            the_turned_shaft_with_a_rounded_shoulder(),
        ),
        (
            include_str!(
                "fixtures/a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution.step"
            ),
            "the turned shaft with a cone, its cylinders and its cone turned lines",
            the_turned_shaft_with_a_cone(),
        ),
        (
            include_str!("fixtures/a_turned_dome_written_with_surfaces_of_revolution.step"),
            "the turned dome, its cylinder a turned line and its half ball a turned circle",
            the_turned_dome(),
        ),
    ];

    for (text, part, expected) in parts {
        opens_exact(text, part, expected);
    }
}

#[test]
fn a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step"),
        "the box with a hole, its planes raised lines and its hole a raised circle",
        the_block_bored_by_freecad(),
    );
}

const SHOULDER_OF_REVOLUTION: &str = include_str!(
    "fixtures/a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step"
);

/// The turned shaft with a rounded shoulder written with surfaces of
/// revolution, the circle its shoulder `#83` turns, `#84`, rewritten as a
/// cubic B-spline from the same end to the same end: a curve no conic holds,
/// turned into a surface no analytic kind holds.
#[test]
fn a_surface_of_revolution_of_a_b_spline_curve_is_declined_by_name() {
    let (shoulder, circle) = (
        "#83 = SURFACE_OF_REVOLUTION('',#84,#89);",
        "#84 = CIRCLE('',#85,6.);",
    );
    let face = (SHOULDER_OF_REVOLUTION.lines())
        .find(|line| line.contains("ADVANCED_FACE(") && line.contains(",#83,"))
        .and_then(|line| line.trim_start_matches('#').split_once(" ="))
        .and_then(|(number, _)| number.parse::<usize>().ok());
    assert!(
        SHOULDER_OF_REVOLUTION.contains(shoulder) && SHOULDER_OF_REVOLUTION.contains(circle),
        "the shoulder no longer turns the circle #84 into the surface #83"
    );
    let face = face.expect("a face of the shaft lies on the shoulder #83");
    let spline = "#84 = B_SPLINE_CURVE_WITH_KNOTS('',3,(#1001,#1002,#1003,#1004),\
                  .UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);";
    let poles = [(20.0, 10.0), (20.0, 13.0), (17.0, 16.0), (14.0, 16.0)]
        .iter()
        .enumerate()
        .map(|(rank, (x, z))| format!("#{} = CARTESIAN_POINT('',({x:?},0.,{z:?}));", 1001 + rank))
        .collect::<Vec<_>>();
    let text = with_instances_added(&SHOULDER_OF_REVOLUTION.replace(circle, spline), &poles);

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face,
            name: String::new(),
            keyword: "SURFACE_OF_REVOLUTION".to_owned(),
        }),
        "the shaft is not declined at its shoulder, #{face}, turned from a B-spline"
    );
}

/// The numbers of the instances a line of a file names, in order, the
/// instance's own first.
fn instances_named(line: &str) -> Vec<usize> {
    line.split('#')
        .skip(1)
        .filter_map(|after| {
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

/// An ellipse of semi-axes 15 and 8 raised 10, as `a_part_read_from_step.rs`
/// has Larissa write it: its wall a `SURFACE_OF_LINEAR_EXTRUSION` of the
/// ellipse.
fn elliptic_post() -> Body {
    on_a_part(raised(
        Contour {
            corners: vec![DVec2::new(15.0, 0.0)],
            runs: vec![Run::Oval {
                center: DVec2::ZERO,
                first: DVec2::new(15.0, 0.0),
                second: 8.0,
                turn: TAU,
            }],
        },
        GROUND,
        10.0,
    ))
}

/// The elliptic post Larissa writes, the ellipse its wall raises along Z
/// rewritten as a circle of radius 15 tilted about X until it stands over
/// that ellipse: its plane leaning by the angle whose cosine is 8/15.
#[test]
fn a_circle_raised_at_a_slant_reads_as_the_elliptic_wall_it_sweeps() {
    let post = elliptic_post();
    let text = step::of(&post, 1.0).expect("the elliptic post is written");
    let line_of = |number: usize| {
        let opening = format!("#{number}=");
        (text.lines())
            .find(|line| line.starts_with(&opening))
            .unwrap_or_else(|| panic!("the elliptic post's file holds no #{number}"))
            .to_owned()
    };
    let wall = (text.lines())
        .find(|line| line.contains("=SURFACE_OF_LINEAR_EXTRUSION("))
        .expect("the elliptic post's wall is raised");
    let ellipse = line_of(instances_named(wall)[1]);
    assert!(
        ellipse.contains("=ELLIPSE(") && ellipse.ends_with(",15.0,8.0);"),
        "the elliptic post's wall raises no ellipse of 15 by 8: {ellipse}"
    );
    let placement = line_of(instances_named(&ellipse)[1]);
    let axis = line_of(instances_named(&placement)[2]);
    assert!(
        axis.ends_with("=DIRECTION('',(0.0,0.0,1.0));"),
        "the elliptic post's ellipse is not square to Z: {axis}"
    );
    let cosine = 8.0f64 / 15.0;
    let sine = (1.0 - cosine * cosine).sqrt();
    let tilted = format!(
        "#{}=DIRECTION('',(0.0,{:?},{cosine:?}));",
        instances_named(&axis)[0],
        -sine
    );
    let circle = format!(
        "#{}=CIRCLE('',#{},15.0);",
        instances_named(&ellipse)[0],
        instances_named(&ellipse)[1]
    );
    let text = text.replace(&axis, &tilted).replace(&ellipse, &circle);
    let (low, high) = post.bounds().expect("the post holds matter");

    opens_exact(
        &text,
        "the elliptic post whose wall raises a tilted circle",
        Expected {
            faces: 3,
            volume: PI * 15.0 * 8.0 * 10.0,
            area: area(&post),
            low,
            high,
        },
    );
}

/// The turned shaft with a rounded shoulder written with surfaces of
/// revolution, the line its first wall `#54` turns, `#55`, leant across the
/// axis without meeting it: what it sweeps is a hyperboloid, which no
/// analytic kind of the kernel holds.
#[test]
fn a_skew_line_turned_about_an_axis_is_declined_by_name() {
    let (wall, line, way) = (
        "#54 = SURFACE_OF_REVOLUTION('',#55,#59);",
        "#55 = LINE('',#56,#57);",
        "#58 = DIRECTION('',(0.,0.,1.));",
    );
    assert!(
        SHOULDER_OF_REVOLUTION.contains(wall)
            && SHOULDER_OF_REVOLUTION.contains(line)
            && SHOULDER_OF_REVOLUTION.contains("#57 = VECTOR('',#58,1.);")
            && SHOULDER_OF_REVOLUTION.contains(way)
            && SHOULDER_OF_REVOLUTION.contains("#34 = ADVANCED_FACE('',(#35),#54,.T.);"),
        "the shoulder's first wall, #34, no longer turns the line #55 along #58"
    );
    let text = SHOULDER_OF_REVOLUTION.replace(way, "#58 = DIRECTION('',(0.,0.6,0.8));");

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 34,
            name: String::new(),
            keyword: "SURFACE_OF_REVOLUTION".to_owned(),
        }),
        "the shaft is not declined at its first wall, #34, turned from a skew line"
    );
}

#[test]
fn a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches_reads_at_its_true_size() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches.step"
        ),
        "the box with a hole written with surfaces of linear extrusion in inches",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step"
        ),
        "the box with a hole whose edges are trimmed curves and polylines",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces.step"
        ),
        "the box with a hole whose faces are offsets of analytic surfaces",
        the_block_bored_by_freecad(),
    );
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_in_inches.step"
        ),
        "the box with a hole whose faces are offsets of analytic surfaces, in inches",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces.step"),
        "the turned dome whose faces are offsets of analytic surfaces",
        the_turned_dome(),
    );
}

/// The box with a hole whose faces are offsets, its top offset from a
/// B-spline surface bulging over it rather than from a plane: a surface no
/// analytic kind holds, offset into another.
#[test]
fn an_offset_of_a_b_spline_surface_is_declined_by_name() {
    let text = include_str!(
        "fixtures/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step"
    );
    let instance = |keyword: &str, naming: Option<usize>| {
        (text.lines())
            .find(|line| {
                line.contains(&format!(" = {keyword}("))
                    && naming.is_none_or(|named| instances_named(line)[1..].contains(&named))
            })
            .map(|line| instances_named(line)[0])
            .unwrap_or_else(|| panic!("the box holds no {keyword} naming {naming:?}"))
    };
    let spline = instance("B_SPLINE_SURFACE_WITH_KNOTS", None);
    let offset = instance("OFFSET_SURFACE", Some(spline));
    let top = instance("ADVANCED_FACE", Some(offset));

    let unread = step::read(text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: top,
            name: String::new(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "the box is not declined at its top, #{top}, offset from the B-spline surface #{spline}"
    );
}

const TRIMMED_BOX: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step");

/// `text`, each of `rewrites` made in it, each found there first.
fn rewritten(text: &str, rewrites: &[(&str, &str)]) -> String {
    rewrites.iter().fold(text.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "the file holds no {from}");
        text.replace(from, to)
    })
}

/// The box whose edges are trimmed curves, the end trim of its edge `#21`,
/// the point `#31`, moved a millimetre along the edge, and that of its edge
/// `#34`, the parameter 30 of the line it trims, moved to 31.
#[test]
fn a_trim_standing_a_millimetre_off_its_vertex_is_declined_by_its_edge() {
    let moved = [
        (
            21,
            rewritten(
                TRIMMED_BOX,
                &[(
                    "#31 = CARTESIAN_POINT('',(0.,0.,20.));",
                    "#31 = CARTESIAN_POINT('',(0.,0.,21.));",
                )],
            ),
        ),
        (
            34,
            rewritten(
                TRIMMED_BOX,
                &[(
                    "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(30.)),",
                    "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(31.)),",
                )],
            ),
        ),
    ];
    assert!(
        TRIMMED_BOX.contains("#21 = EDGE_CURVE('',#22,#24,#26,.T.);")
            && TRIMMED_BOX.contains("#26 = TRIMMED_CURVE('',#27,(#30),(#31),.T.,.CARTESIAN.);")
            && TRIMMED_BOX.contains("#34 = EDGE_CURVE('',#22,#35,#37,.T.);"),
        "the trimmed box no longer trims its edges #21 and #34 at #31 and at 30"
    );

    for (edge, text) in moved {
        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::EdgeOffItsFaces { edge }),
            "the box whose edge #{edge} is trimmed a millimetre off its vertex is not declined \
             by that edge"
        );
    }
}

/// The box whose edges are trimmed curves, its polyline `#74` bent at a third
/// point off the line between its two: several lines, which no one edge runs
/// along.
#[test]
fn a_polyline_bent_at_a_third_point_is_declined_by_name() {
    let text = with_instances_added(
        &rewritten(
            TRIMMED_BOX,
            &[(
                "#74 = POLYLINE('',(#75,#76));",
                "#74 = POLYLINE('',(#75,#1001,#76));",
            )],
        ),
        &["#1001 = CARTESIAN_POINT('',(20.,-5.,0.));".to_owned()],
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::Unheld {
            entity: 74,
            keyword: "POLYLINE".to_owned(),
        }),
        "the box whose edge is a bent polyline is not declined by the polyline #74"
    );
}

/// `text`, its surface `#surface` rewritten as an offset by `distance` from
/// `basis`, an instance of its own numbered 1001.
fn offset_from(text: &str, surface: &str, distance: &str, basis: &str) -> String {
    let number = surface.split(" =").next().expect("an instance");
    with_instances_added(
        &rewritten(
            text,
            &[(
                surface,
                &format!("{number} = OFFSET_SURFACE('',#1001,{distance},.F.);"),
            )],
        ),
        &[format!("#1001 = {basis}")],
    )
}

const SHAFT_WITH_A_CONE: &str =
    include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step");

/// FreeCAD's turned shaft with a cone, its cone `#79` an offset by 2 from the
/// cone of the same axis and slope whose radius at the same place is
/// 2 / cos 45° less; and FreeCAD's ring, its torus `#38` an offset by 2 from
/// the torus of minor radius 3.
#[test]
fn a_cone_and_a_torus_offset_into_their_own_kind_read_exact() {
    let lean = "0.785398163397";
    let narrower = 20.0 - 2.0 / lean.parse::<f64>().expect("the cone's slope").cos();
    let cone = offset_from(
        SHAFT_WITH_A_CONE,
        &format!("#79 = CONICAL_SURFACE('',#80,20.,{lean});"),
        "2.",
        &format!("CONICAL_SURFACE('',#80,{narrower:?},{lean});"),
    );
    let ring = offset_from(
        RING,
        "#38 = TOROIDAL_SURFACE('',#39,20.,5.);",
        "2.",
        "TOROIDAL_SURFACE('',#39,20.,3.);",
    );

    opens_exact(
        &cone,
        "the turned shaft whose cone is an offset of another",
        the_turned_shaft_with_a_cone(),
    );
    opens_exact(
        &ring,
        "the ring whose torus is an offset of another",
        the_ring(),
    );
}

/// FreeCAD's ring, its torus `#38` an offset by -5 from a torus of minor
/// radius 5: a tube of no width.
#[test]
fn an_offset_to_no_radius_is_declined_by_name() {
    let text = offset_from(
        RING,
        "#38 = TOROIDAL_SURFACE('',#39,20.,5.);",
        "-5.",
        "TOROIDAL_SURFACE('',#39,20.,5.);",
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 17,
            name: String::new(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "the ring offset to a tube of no width is not declined at its face #17"
    );
}

/// The plane angle unit of the box whose edges are trimmed curves, `#233`, a
/// radian, written instead as OpenCascade writes a degree.
const IN_DEGREES: (&str, &str) = (
    "#233 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );",
    "#233 = ( CONVERSION_BASED_UNIT('DEGREE',#1001) NAMED_UNIT(#1003) PLANE_ANGLE_UNIT() );",
);

/// The degree `IN_DEGREES` names, as OpenCascade writes it.
fn the_degree() -> Vec<String> {
    vec![
        "#1001 = PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925199433),#1002);"
            .to_owned(),
        "#1002 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );".to_owned(),
        "#1003 = DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.);".to_owned(),
    ]
}

/// A whole turn round the hole's rims, `#132` and `#188`, trimmed at 2π.
const A_TURN_IN_RADIANS: &str = "PARAMETER_VALUE(6.28318530718)";

/// The box whose edges are trimmed curves, its unit of plane angle the degree
/// and its rims trimmed at 360 rather than 2π: the whole turn they were.
#[test]
fn a_circle_trimmed_at_parameters_written_in_degrees_reads_to_the_same_body_as_in_radians() {
    assert_eq!(
        TRIMMED_BOX.matches(A_TURN_IN_RADIANS).count(),
        2,
        "the trimmed box no longer trims both its rims at 2π"
    );
    let in_degrees = with_instances_added(
        &rewritten(
            TRIMMED_BOX,
            &[IN_DEGREES, (A_TURN_IN_RADIANS, "PARAMETER_VALUE(360.)")],
        ),
        &the_degree(),
    );

    opens_exact(
        TRIMMED_BOX,
        "the box whose rims are trimmed in radians",
        the_block_bored_by_freecad(),
    );
    opens_exact(
        &in_degrees,
        "the box whose rims are trimmed in degrees",
        the_block_bored_by_freecad(),
    );
}

/// The box whose edges are trimmed curves, its rims trimmed at 360 while its
/// unit of plane angle stays the radian: 360 radians round, a point off the
/// rims' vertices.
#[test]
fn a_circle_trimmed_in_degrees_under_a_unit_of_radians_is_declined_by_its_edge() {
    let text = rewritten(TRIMMED_BOX, &[(A_TURN_IN_RADIANS, "PARAMETER_VALUE(360.)")]);
    let rims: Vec<usize> = ["#132", "#188"]
        .iter()
        .map(|trimmed| {
            (TRIMMED_BOX.lines())
                .find(|line| line.contains("EDGE_CURVE(") && line.contains(&format!(",{trimmed},")))
                .map(|line| instances_named(line)[0])
                .unwrap_or_else(|| panic!("no edge of the trimmed box runs along {trimmed}"))
        })
        .collect();

    let unread = step::read(&text, 1.0).err();

    assert!(
        matches!(unread, Some(Unread::EdgeOffItsFaces { edge }) if rims.contains(&edge)),
        "the box whose rims are trimmed at 360 radians is declined as {unread:?}, not by one of \
         its rims {rims:?}"
    );
}

/// The vertex of `text`, a file Larissa wrote, standing nearest `near`.
fn vertex_nearest(text: &str, near: DVec3) -> DVec3 {
    let points: std::collections::BTreeMap<usize, DVec3> = (text.lines())
        .filter(|line| line.contains("=CARTESIAN_POINT("))
        .map(|line| {
            let inside = line
                .split_once(",(")
                .map(|(_, inside)| inside.trim_end_matches(");").trim_end_matches(')'))
                .expect("a point's coordinates");
            let coordinates: Vec<f64> = inside
                .split(',')
                .map(|value| value.parse().expect("a coordinate"))
                .collect();
            (
                instances_named(line)[0],
                DVec3::new(coordinates[0], coordinates[1], coordinates[2]),
            )
        })
        .collect();
    (text.lines())
        .filter(|line| line.contains("=VERTEX_POINT("))
        .map(|line| points[&instances_named(line)[1]])
        .min_by(|one, other| one.distance(near).total_cmp(&other.distance(near)))
        .expect("the file holds a vertex")
}

/// FreeCAD's box with rounded upright edges, the vertex `#129` where the round
/// of its front left edge meets its floor — on the circle of radius 4 about
/// `(4, 4, 0)`, and on two lines — moved half the uncertainty the file
/// declares, 10⁻⁷ mm, away from that circle's centre: off the circle and both
/// lines, within what the file says two points are one under. Read, it is
/// laid back on the circle: written back out, it stands on it to the last
/// digits, where the file put it 5·10⁻⁸ off.
#[test]
fn a_vertex_within_the_declared_uncertainty_of_a_circle_is_laid_back_onto_it() {
    assert!(
        [
            "#128 = EDGE_CURVE('',#32,#129,#131,.T.);",
            "#129 = VERTEX_POINT('',#130);",
            "#131 = CIRCLE('',#132,4.);",
            "#133 = CARTESIAN_POINT('',(4.,4.,0.));",
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07)",
        ]
        .iter()
        .all(|line| BOX_WITH_ROUNDED_UPRIGHT_EDGES.contains(line)),
        "the rounded box no longer ends its round #128 at #129, on a circle of radius 4 about \
         (4, 4, 0), in a file declaring an uncertainty of 10⁻⁷"
    );
    let text = rewritten(
        BOX_WITH_ROUNDED_UPRIGHT_EDGES,
        &[(
            "#130 = CARTESIAN_POINT('',(4.,-8.881784197001E-16,0.));",
            "#130 = CARTESIAN_POINT('',(4.,-5.E-08,0.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the box with rounded upright edges, a vertex off its round",
        the_box_with_rounded_upright_edges(),
    );

    let written = step::of(&read, 1.0).expect("the box read is written");
    let vertex = vertex_nearest(&written, DVec3::new(4.0, 0.0, 0.0));

    let centre = DVec3::new(4.0, 4.0, 0.0);
    let off = (vertex - centre).truncate().length() - 4.0;
    let off = off.hypot(vertex.z);
    assert!(
        off <= 1e-12,
        "the vertex the file moved off its round stands at {vertex}, {off:e} off the circle"
    );
}

const SHAFT_DRILLED_FROM_THE_SIDE: &str =
    include_str!("fixtures/a_shaft_drilled_from_the_side_exported_by_freecad.step");

/// FreeCAD's shaft drilled from the side, the vertex `#40` where the meets of
/// the two walls cross the shaft's seam — on no conic — moved half the
/// declared uncertainty away from the shaft's axis. Read, it is left where
/// the file put it.
#[test]
fn a_vertex_within_the_declared_uncertainty_of_a_meet_is_left_where_the_file_puts_it() {
    let moved_to = DVec3::new(10.0 + 5e-8, -2.449293598295e-15, 16.0);
    assert!(
        [
            "#39 = EDGE_CURVE('',#40,#22,#42,.T.);",
            "#40 = VERTEX_POINT('',#41);",
            "#96 = EDGE_CURVE('',#97,#40,#99,.T.);",
            "#99 = LINE(",
            "#112 = EDGE_CURVE('',#22,#40,#113,.T.);",
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(2.E-07)",
        ]
        .iter()
        .all(|line| SHAFT_DRILLED_FROM_THE_SIDE.contains(line)),
        "the drilled shaft's vertex #40 no longer ends its two meets and its seam's line, in a \
         file declaring an uncertainty of 2·10⁻⁷"
    );
    let text = rewritten(
        SHAFT_DRILLED_FROM_THE_SIDE,
        &[(
            "#41 = CARTESIAN_POINT('',(10.,-2.449293598295E-15,16.));",
            "#41 = CARTESIAN_POINT('',(10.00000005,-2.449293598295E-15,16.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the shaft drilled from the side, a vertex off its meets",
        Expected::built(&drilled_shaft(0.0), 4),
    );

    let written = step::of(&read, 1.0).expect("the shaft read is written");
    let vertex = vertex_nearest(&written, DVec3::new(10.0, 0.0, 16.0));

    assert!(
        vertex.distance(moved_to) <= 1e-12,
        "the vertex the file moved off the meets stands at {vertex}, not where the file put it, \
         {moved_to}"
    );
}
