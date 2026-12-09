//! A STEP file read into a body of the kernel: a part Larissa 3D wrote comes
//! back as the solid it was, a box another CAD program wrote with a hole
//! through it comes back exact, and a face on a surface the kernel does not
//! hold is declined by what names it in the file, never approximated.
//!
//! Closes #1185 — the kernel's half of each criterion. Opening a file from the
//! start screen, the message a declined file is told with and the notice on an
//! imported body are the interface's, and are transcribed beside their tests
//! in `larissa_app`.
//! - A STEP exported by Larissa 3D opens, with the same volume and face count
//!   — the file `step::of` writes, read back by `step::read`, is an exact body
//!   enclosing the written one's matter within the kernel's tolerance,
//!   answering to as many faces, and standing where it stood:
//!   `a_block_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_bored_cylinder_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_chamfered_shaft_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   and a part drawn in units other than millimetres comes back in its own —
//!   `a_part_drawn_in_units_of_two_and_a_half_millimetres_reads_back_in_its_own_units`;
//!   so does a part on every other surface and curve Larissa writes, the
//!   B-spline of a meet curve no conic holds aside: a sphere, its poles a
//!   loop of one vertex each —
//!   `a_ball_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   a torus — `a_ring_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   the outer and the inner part of a degenerate torus, ending at its apexes —
//!   `a_spindle_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_rugby_ball_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   an elliptic wall raised along its axis —
//!   `an_elliptic_post_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   an ellipse, a parabola and a hyperbola as edges —
//!   `a_shaft_cut_at_a_slant_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_cone_cut_along_a_ruling_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_cone_cut_steeper_than_its_rulings_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   and a cone's tip — `a_cone_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   and a part whose round walls meet along a curve no conic holds, which
//!   Larissa writes as a B-spline, reads back on the kernel's own meet of the
//!   two walls, to the kernel's tolerance rather than the B-spline's: a shaft
//!   drilled from the side across its axis and beside it —
//!   `a_shaft_drilled_from_the_side_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`,
//!   `a_shaft_drilled_beside_its_axis_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   a ball drilled beside its centre —
//!   `a_ball_drilled_beside_its_centre_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces`;
//!   while a B-spline edge standing off the faces it bounds is declined by its
//!   number rather than read as their meet —
//!   `a_b_spline_edge_standing_off_its_faces_is_declined_by_its_number_rather_than_read_as_their_meet`
//! - A STEP of a box with a cylindrical hole from another CAD opens exactly —
//!   an exact body of the box's volume less the hole's within the kernel's
//!   tolerance, of seven faces, the hole's wall one face round its seam,
//!   spanning the box, and bored through where the file bores it —
//!   `a_box_with_a_hole_written_the_way_open_cascade_writes_it_reads_back_exact`;
//!   the file, `tests/fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it.step`,
//!   is written by hand in the style of an OpenCascade/FreeCAD AP214 export,
//!   and did not come out of a real CAD program
//! - from the issue's "What it does", the file's units are read: the same box
//!   written in inches, OpenCascade's conversion-based unit, or in metres,
//!   reads at its true size rather than as millimetres —
//!   `a_box_with_a_hole_written_in_inches_or_in_metres_reads_at_its_true_size`;
//!   and a length unit the reader cannot make sense of is declined by its
//!   number, never taken for millimetres —
//!   `a_length_unit_the_reader_cannot_make_sense_of_is_declined_by_its_number`;
//!   so are its angles: a countersunk hole whose cone is written in degrees
//!   reads to the same body as the one written in radians —
//!   `a_countersunk_hole_written_in_degrees_reads_to_the_same_body_as_in_radians`;
//!   and a plane angle unit the reader cannot make sense of is declined by its
//!   number, never taken for radians —
//!   `a_plane_angle_unit_the_reader_cannot_make_sense_of_is_declined_by_its_number`
//! - set aside for a follow-up issue, several bodies in one file: a file
//!   holding two solids is declined by a case of its own rather than read as
//!   its first — `a_file_holding_two_solids_is_declined_rather_than_read_as_its_first`
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   the decline names the first such face the file lists, by its number in
//!   the file, its name and its surface's keyword, rather than the surface's
//!   own number —
//!   `a_face_on_a_b_spline_surface_is_declined_by_its_number_its_name_and_its_surface`;
//!   the message is the interface's
//! - An imported body cannot be edited and the interface says so — no test:
//!   the kernel has no editing to refuse; the criterion is the interface's
//! - found in review: two pipes meeting in a mitre, whose walls meet along an
//!   ellipse no plane face holds, read back exact —
//!   `mitred_pipes_meeting_along_an_ellipse_between_two_cylinders_read_back_exact`
//! - found in review: a conic edge whose end stands off the cut of its two
//!   faces is declined by its number, as a B-spline edge is, rather than taken
//!   for a curve the reader does not hold —
//!   `a_conic_edge_whose_end_stands_far_off_its_cut_is_declined_by_its_number`;
//!   and how far off is allowed comes from the uncertainty the file declares,
//!   not from the kernel's own tolerance —
//!   `a_conic_edge_whose_end_stands_a_few_declared_uncertainties_off_its_cut_reads`
//! - found in review: an edge written against its curve, and used the other
//!   way round, reads to the same body —
//!   `a_box_whose_every_edge_runs_against_its_curve_reads_to_the_same_body`;
//!   the two fixtures are the OpenCascade-style boxes above, written again by
//!   the same hand with every edge reversed and every use of it flipped
//! - found in review: a file holding no solid is declined as holding none —
//!   `a_file_holding_no_solid_is_declined_as_holding_none`
//! - found in review: the middle of each edge the listing samples to tell one
//!   surface from another alike — no test: the samples only decide between two
//!   surfaces the reader takes for alike, and of those only planes and cones
//!   lean on them. A plane is told apart from a parallel one by any single
//!   point, so the middle never decides. A cone is compared without its apex,
//!   but a middle moved along its own edge stays on its curve, and a face
//!   whose every other sample lies on a second cone of the same slope needs
//!   two cones tangent along a ruling, which no part was found to write

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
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

/// 30 by 20 by 10.
fn block() -> Body {
    on_a_part(raised(
        Contour::rectangle(DVec2::ZERO, DVec2::new(30.0, 20.0)),
        GROUND,
        10.0,
    ))
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// A cylinder of radius 20 standing from 0 to 10, bored through on its axis
/// with a radius of 5.
fn bored_cylinder() -> Body {
    let below = Frame {
        origin: DVec3::NEG_Z,
        ..GROUND
    };
    on_a_part(raised(disc(DVec2::ZERO, 20.0), GROUND, 10.0))
        .difference(&raised(disc(DVec2::ZERO, 5.0), below, 12.0))
        .expect("the exact kernel bores it")
}

/// A profile turned whole about the sketch's Y axis, `sampled` the drawing the
/// profile was read from.
fn turned_from(corners: Vec<DVec2>, runs: Vec<Run>, sampled: Vec<DVec2>) -> Body {
    let sampled: &'static [DVec2] = Box::leak(sampled.into_boxed_slice());
    let profile = Profile {
        exact: Some((Contour { corners, runs }, Vec::new())),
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

/// A profile of straight runs turned whole about the sketch's Y axis, its
/// corners the drawing it was read from.
fn turned(corners: Vec<DVec2>) -> Body {
    let runs = vec![Run::Straight; corners.len()];
    turned_from(corners.clone(), runs, corners)
}

fn arc(center: DVec2, radius: f64, from: f64, turn: f64) -> Vec<DVec2> {
    (0..=32)
        .map(|step| center + DVec2::from_angle(from + turn * f64::from(step) / 32.0) * radius)
        .collect()
}

/// A ball of radius 5: a half disc turned about its diameter.
fn ball() -> Body {
    turned_from(
        vec![DVec2::new(0.0, -5.0), DVec2::new(0.0, 5.0)],
        vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
        arc(DVec2::ZERO, 5.0, -FRAC_PI_2, PI),
    )
}

/// A ring from radius 2 to 6 and 4 high, its outer wall bulging by a half
/// circle of radius 2: a band of a torus between two planes and a cylinder.
fn ring() -> Body {
    let center = DVec2::new(6.0, 2.0);
    let mut sampled = vec![DVec2::new(2.0, 0.0)];
    sampled.extend(arc(center, 2.0, -FRAC_PI_2, PI));
    sampled.push(DVec2::new(2.0, 4.0));
    turned_from(
        vec![
            DVec2::new(2.0, 0.0),
            DVec2::new(6.0, 0.0),
            DVec2::new(6.0, 4.0),
            DVec2::new(2.0, 4.0),
        ],
        vec![
            Run::Straight,
            Run::Round { center, turn: PI },
            Run::Straight,
            Run::Straight,
        ],
        sampled,
    )
}

/// An arc of radius 3 about (2, 0), from the axis back to the axis the long
/// way round, turned: a spindle, the outer part of a degenerate torus of
/// major radius 2, its two apexes on the axis.
fn spindle() -> Body {
    let center = DVec2::new(2.0, 0.0);
    let reach = 5f64.sqrt();
    let from = DVec2::new(-2.0, -reach).to_angle();
    let turn = (DVec2::new(-2.0, reach).to_angle() - from).rem_euclid(TAU);
    turned_from(
        vec![DVec2::new(0.0, -reach), DVec2::new(0.0, reach)],
        vec![Run::Round { center, turn }, Run::Straight],
        arc(center, 3.0, from, turn),
    )
}

/// An arc of radius 3 about (-2, 0), from the axis back to the axis the
/// short way, turned: a rugby ball, the inner part of the same degenerate
/// torus.
fn rugby_ball() -> Body {
    let center = DVec2::new(-2.0, 0.0);
    let reach = 5f64.sqrt();
    let from = DVec2::new(2.0, -reach).to_angle();
    let turn = DVec2::new(2.0, reach).to_angle() - from;
    turned_from(
        vec![DVec2::new(0.0, -reach), DVec2::new(0.0, reach)],
        vec![Run::Round { center, turn }, Run::Straight],
        arc(center, 3.0, from, turn),
    )
}

/// An ellipse of semi-axes 15 and 8 raised 10.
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

/// The cylinder of radius 20 from 0 to 10, everything above the plane
/// `z = 5 + 0.2 x` taken away: its top an ellipse, its rim a conic.
fn shaft_cut_at_a_slant() -> Body {
    let slant = Frame {
        origin: DVec3::new(0.0, 0.0, 5.0),
        u: DVec3::new(1.0, 0.0, 0.2).normalize(),
        v: DVec3::Y,
    };
    on_a_part(raised(disc(DVec2::ZERO, 20.0), GROUND, 10.0))
        .difference(&raised(
            Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0)),
            slant,
            30.0,
        ))
        .expect("the exact kernel cuts it")
}

/// A cone of radius 10 on the ground and height 20 along Y, its apex up.
fn cone() -> Body {
    turned(vec![
        DVec2::new(0.0, 0.0),
        DVec2::new(10.0, 0.0),
        DVec2::new(0.0, 20.0),
    ])
}

/// Everything of the cone on the far side of a plane through `origin`, its
/// first direction `along` and its second Z, taken away.
fn cone_cut(origin: DVec3, along: DVec3) -> Body {
    let plane = Frame {
        origin,
        u: along,
        v: DVec3::Z,
    };
    cone()
        .difference(&raised(
            Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0)),
            plane,
            30.0,
        ))
        .expect("the exact kernel cuts the cone")
}

/// The cone cut by the plane `2x + y = 10`, parallel to a ruling: the cut
/// runs along a parabola.
fn cone_cut_along_a_ruling() -> Body {
    cone_cut(
        DVec3::new(5.0, 0.0, 0.0),
        DVec3::new(-1.0, 2.0, 0.0).normalize(),
    )
}

/// The cone cut by the plane `x = 4`, steeper than its rulings: the cut runs
/// along a hyperbola.
fn cone_cut_steeper_than_its_rulings() -> Body {
    cone_cut(DVec3::new(4.0, 0.0, 0.0), DVec3::Y)
}

/// A shaft of radius 10 standing from 0 to 30, drilled through along X by a
/// hole of radius 4 about the line `y = across, z = 15`: the two walls meet
/// along two closed curves no conic holds.
fn shaft_drilled_from_the_side(across: f64) -> Body {
    let side = Frame {
        origin: DVec3::new(-15.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    on_a_part(raised(disc(DVec2::ZERO, 10.0), GROUND, 30.0))
        .difference(&raised(disc(DVec2::new(across, 15.0), 4.0), side, 30.0))
        .expect("the exact kernel drills it")
}

/// The ball of radius 5 drilled through along Z by a hole of radius 2 about
/// the line `x = 1.5, y = 0`: the sphere and the hole's wall meet along two
/// closed curves no conic holds.
fn ball_drilled_beside_its_centre() -> Body {
    let below = Frame {
        origin: DVec3::new(0.0, 0.0, -6.0),
        ..GROUND
    };
    on_a_part(ball())
        .difference(&raised(disc(DVec2::new(1.5, 0.0), 2.0), below, 12.0))
        .expect("the exact kernel drills it")
}

/// A shaft of radius 10 and length 30 along Y, its far end chamfered by 2:
/// a cone between its cylinder and its end.
fn chamfered_shaft() -> Body {
    turned(vec![
        DVec2::new(0.0, 0.0),
        DVec2::new(10.0, 0.0),
        DVec2::new(10.0, 28.0),
        DVec2::new(8.0, 30.0),
        DVec2::new(0.0, 30.0),
    ])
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

/// The kernel's widest tolerance at the body's reach, in the body's units:
/// the furthest the kernel lets a surface move.
fn kernel_tolerance(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    Scale::HAIR * Scale::of(reach).eps()
}

/// The area of the body's surface as its triangles draw it.
fn area(body: &Body) -> f64 {
    body.triangles()
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum()
}

/// The body Larissa writes at `millimetres_per_unit`, read back into a part
/// of the same units: exact, enclosing the written body's matter within the
/// tolerance times the area — all a surface moved by the tolerance can change
/// — answering to as many faces, and its box where the written one's stood.
fn reads_back_as_written(body: &Body, millimetres_per_unit: f64) -> Body {
    let text = step::of(body, millimetres_per_unit).expect("an exact body is written");

    let read = step::read(&text, millimetres_per_unit)
        .unwrap_or_else(|unread| panic!("a file Larissa wrote is not read: {unread:?}"));

    assert!(read.is_exact(), "the body read is on the flats, not exact");
    let tolerance = kernel_tolerance(body);
    let allowed = tolerance * area(body) * (1.0 + 1e-12);
    assert!(
        (read.volume() - body.volume()).abs() <= allowed,
        "the body read encloses {}, the body written {} — {} apart, {allowed} allowed",
        read.volume(),
        body.volume(),
        (read.volume() - body.volume()).abs()
    );
    assert_eq!(
        faces(&read),
        faces(body),
        "the body read answers to {} faces, the body written to {}",
        faces(&read),
        faces(body)
    );
    let (low, high) = read.bounds().expect("the body read holds matter");
    let (written_low, written_high) = body.bounds().expect("the body written holds matter");
    assert!(
        (low - written_low).abs().max_element() <= tolerance
            && (high - written_high).abs().max_element() <= tolerance,
        "the body read spans {low} to {high}, the body written {written_low} to {written_high}"
    );
    read
}

#[test]
fn a_block_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    let read = reads_back_as_written(&block(), 1.0);

    assert_eq!(faces(&read), 6, "a block has six faces");
}

#[test]
fn a_bored_cylinder_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written(&bored_cylinder(), 1.0);
}

#[test]
fn a_chamfered_shaft_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written(&chamfered_shaft(), 1.0);
}

#[test]
fn a_part_drawn_in_units_of_two_and_a_half_millimetres_reads_back_in_its_own_units() {
    reads_back_as_written(&bored_cylinder(), 2.5);
}

/// [`reads_back_as_written`] in millimetres, for a body whose file holds an
/// instance of each of `entities`: what the test is there to read.
fn reads_back_as_written_with(body: &Body, entities: &[&str]) {
    let text = step::of(body, 1.0).expect("an exact body is written");
    for entity in entities {
        assert!(
            text.contains(&format!("={entity}(")),
            "the file is written with no {entity}"
        );
    }
    reads_back_as_written(body, 1.0);
}

#[test]
fn a_ball_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&ball(), &["SPHERICAL_SURFACE", "VERTEX_LOOP"]);
}

#[test]
fn a_ring_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&ring(), &["TOROIDAL_SURFACE"]);
}

#[test]
fn a_spindle_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&spindle(), &["DEGENERATE_TOROIDAL_SURFACE", "VERTEX_LOOP"]);
}

#[test]
fn a_rugby_ball_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(
        &rugby_ball(),
        &["DEGENERATE_TOROIDAL_SURFACE", "VERTEX_LOOP"],
    );
}

#[test]
fn an_elliptic_post_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(
        &elliptic_post(),
        &["SURFACE_OF_LINEAR_EXTRUSION", "ELLIPSE"],
    );
}

#[test]
fn a_shaft_cut_at_a_slant_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&shaft_cut_at_a_slant(), &["ELLIPSE"]);
}

#[test]
fn a_cone_cut_along_a_ruling_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&cone_cut_along_a_ruling(), &["PARABOLA"]);
}

#[test]
fn a_cone_cut_steeper_than_its_rulings_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces()
 {
    reads_back_as_written_with(&cone_cut_steeper_than_its_rulings(), &["HYPERBOLA"]);
}

#[test]
fn a_cone_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(&cone(), &["CONICAL_SURFACE"]);
}

#[test]
fn a_shaft_drilled_from_the_side_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(
        &shaft_drilled_from_the_side(0.0),
        &["CYLINDRICAL_SURFACE", "B_SPLINE_CURVE_WITH_KNOTS"],
    );
}

#[test]
fn a_shaft_drilled_beside_its_axis_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(
        &shaft_drilled_from_the_side(3.0),
        &["CYLINDRICAL_SURFACE", "B_SPLINE_CURVE_WITH_KNOTS"],
    );
}

#[test]
fn a_ball_drilled_beside_its_centre_larissa_wrote_reads_back_exact_with_its_volume_and_its_faces() {
    reads_back_as_written_with(
        &ball_drilled_beside_its_centre(),
        &["SPHERICAL_SURFACE", "B_SPLINE_CURVE_WITH_KNOTS"],
    );
}

/// The number of the instance a line of a file written by `step::of` holds.
fn instance_of(line: &str) -> usize {
    let (number, _) = line.split_once('=').expect("an instance line");
    number
        .trim_start_matches('#')
        .parse()
        .expect("an instance number")
}

/// The file `step::of` writes for `body`, every control point of its first
/// B-spline edge but the two at its ends moved by `by`: an edge that leaves
/// its vertex, stands off both the faces it bounds, and comes back to it.
/// Handed back with the number of that edge.
fn with_its_first_spline_edge_moved(body: &Body, by: DVec3) -> (String, usize) {
    let text = step::of(body, 1.0).expect("an exact body is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let spline = (lines.iter())
        .find(|line| line.contains("=B_SPLINE_CURVE_WITH_KNOTS("))
        .expect("the file holds a B-spline edge")
        .clone();
    let (_, listed) = spline
        .split_once(",(")
        .expect("the spline lists its points");
    let points: Vec<usize> = listed[..listed.find(')').expect("the list closes")]
        .split(',')
        .map(|point| point.trim_start_matches('#').parse().expect("a reference"))
        .collect();
    for &point in &points[1..points.len() - 1] {
        let index = (lines.iter())
            .position(|line| line.starts_with(&format!("#{point}=CARTESIAN_POINT(")))
            .expect("each control point is a point of the file");
        let (_, coordinates) = lines[index]
            .split_once("('',(")
            .expect("a point's coordinates");
        let [x, y, z] = [0, 1, 2].map(|rank| {
            (coordinates.trim_end_matches("));").split(',').nth(rank))
                .and_then(|coordinate| coordinate.parse::<f64>().ok())
                .expect("three coordinates")
        });
        let moved = DVec3::new(x, y, z) + by;
        lines[index] = format!(
            "#{point}=CARTESIAN_POINT('',({:.12},{:.12},{:.12}));",
            moved.x, moved.y, moved.z
        );
    }
    let curve = instance_of(&spline);
    let edge = (lines.iter())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{curve},")))
        .map(|line| instance_of(line))
        .expect("an edge runs along the spline");
    (lines.join("\n") + "\n", edge)
}

#[test]
fn a_b_spline_edge_standing_off_its_faces_is_declined_by_its_number_rather_than_read_as_their_meet()
{
    let (text, edge) =
        with_its_first_spline_edge_moved(&shaft_drilled_from_the_side(0.0), DVec3::Y);

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::EdgeOffItsFaces { edge }),
        "a B-spline edge moved a millimetre off its faces is not declined by its number, #{edge}"
    );
}

/// A STEP file written by hand, entity by entity, each numbered in the order
/// it is added, its lengths in millimetres.
#[derive(Default)]
struct Draft {
    lines: Vec<String>,
}

impl Draft {
    fn add(&mut self, entity: String) -> usize {
        self.lines.push(entity);
        self.lines.len()
    }

    fn point(&mut self, at: DVec3) -> usize {
        self.add(format!(
            "CARTESIAN_POINT('',({:?},{:?},{:?}))",
            at.x, at.y, at.z
        ))
    }

    fn direction(&mut self, along: DVec3) -> usize {
        self.add(format!(
            "DIRECTION('',({:?},{:?},{:?}))",
            along.x, along.y, along.z
        ))
    }

    fn plane(&mut self, origin: DVec3, normal: DVec3, x: DVec3) -> usize {
        let (origin, normal, x) = (
            self.point(origin),
            self.direction(normal),
            self.direction(x),
        );
        let placement = self.add(format!("AXIS2_PLACEMENT_3D('',#{origin},#{normal},#{x})"));
        self.add(format!("PLANE('',#{placement})"))
    }

    /// A biquadratic patch over the rectangle from `low` to `high`, level with
    /// them along its rim and its middle raised by `rise` along Z: a surface
    /// no plane, cylinder, cone, sphere or torus holds.
    fn bulge(&mut self, low: DVec3, high: DVec3, rise: f64) -> usize {
        let mut rows = Vec::new();
        for i in 0..3 {
            let mut row = Vec::new();
            for j in 0..3 {
                let across = DVec3::new(f64::from(i) / 2.0, f64::from(j) / 2.0, 0.0);
                let lift = if i == 1 && j == 1 { rise } else { 0.0 };
                row.push(format!(
                    "#{}",
                    self.point(low + (high - low) * across + DVec3::Z * lift)
                ));
            }
            rows.push(format!("({})", row.join(",")));
        }
        self.add(format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',2,2,({}),.UNSPECIFIED.,.F.,.F.,.F.,(3,3),(3,3),\
             (0.,1.),(0.,1.),.UNSPECIFIED.)",
            rows.join(",")
        ))
    }

    fn vertex(&mut self, at: DVec3) -> (usize, DVec3) {
        let point = self.point(at);
        (self.add(format!("VERTEX_POINT('',#{point})")), at)
    }

    fn line(&mut self, (start, from): (usize, DVec3), (end, to): (usize, DVec3)) -> usize {
        let origin = self.point(from);
        let along = self.direction((to - from).normalize());
        let vector = self.add(format!("VECTOR('',#{along},{:?})", (to - from).length()));
        let line = self.add(format!("LINE('',#{origin},#{vector})"));
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{line},.T.)"))
    }

    /// A face named `name`, bounded by one loop of edges each run along its
    /// curve or against it.
    fn face(
        &mut self,
        name: &str,
        surface: usize,
        same_sense: bool,
        lap: &[(usize, bool)],
    ) -> usize {
        let mut oriented = Vec::new();
        for &(edge, along) in lap {
            let used = self.add(format!("ORIENTED_EDGE('',*,*,#{edge},{})", flag(along)));
            oriented.push(format!("#{used}"));
        }
        let edges = self.add(format!("EDGE_LOOP('',({}))", oriented.join(",")));
        let bound = self.add(format!("FACE_OUTER_BOUND('',#{edges},.T.)"));
        self.add(format!(
            "ADVANCED_FACE('{name}',(#{bound}),#{surface},{})",
            flag(same_sense)
        ))
    }

    /// The file of one manifold solid for each list of faces, every one of
    /// them an item of one representation.
    fn file(mut self, solids: &[&[usize]]) -> String {
        let length = self.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".into());
        let angle = self.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
        let solid_angle =
            self.add("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())".into());
        let uncertainty = self.add(format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#{length},\
             'distance_accuracy_value','')"
        ));
        let context = self.add(format!(
            "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty}))\
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle},#{solid_angle}))\
             REPRESENTATION_CONTEXT('',''))"
        ));
        let mut items = Vec::new();
        for faces in solids {
            let faces: Vec<String> = faces.iter().map(|face| format!("#{face}")).collect();
            let shell = self.add(format!("CLOSED_SHELL('',({}))", faces.join(",")));
            let solid = self.add(format!("MANIFOLD_SOLID_BREP('',#{shell})"));
            items.push(format!("#{solid}"));
        }
        self.add(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',({}),#{context})",
            items.join(",")
        ));
        let data: String = self
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| format!("#{}={line};\n", index + 1))
            .collect();
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a hand-written solid'),'2;1');\n\
             FILE_NAME('bulging.step','2026-12-09T00:00:00',(''),(''),'','','');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n\
             {data}ENDSEC;\nEND-ISO-10303-21;\n"
        )
    }
}

fn flag(value: bool) -> &'static str {
    if value { ".T." } else { ".F." }
}

/// The box from the origin to (30, 20, 10), its top and its bottom each
/// bulging out on a B-spline surface, every face named. The shell lists
/// 'Front', 'Top', 'Right', 'Back', 'Bottom' and 'Left' in that order, each
/// face numbered after the one before it; the bottom's surface is numbered
/// before the top's. Handed back with the number of the face 'Top'.
fn box_bulging_on_two_b_spline_faces() -> (String, usize) {
    let mut draft = Draft::default();
    let (low, high) = (DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0));
    let belly = draft.bulge(low, DVec3::new(30.0, 20.0, 0.0), -5.0);
    let dome = draft.bulge(DVec3::new(0.0, 0.0, 10.0), high, 5.0);
    let front = draft.plane(low, DVec3::NEG_Y, DVec3::X);
    let right = draft.plane(high, DVec3::X, DVec3::Y);
    let back = draft.plane(high, DVec3::Y, DVec3::NEG_X);
    let left = draft.plane(low, DVec3::NEG_X, DVec3::NEG_Y);

    let a = draft.vertex(DVec3::new(0.0, 0.0, 0.0));
    let b = draft.vertex(DVec3::new(30.0, 0.0, 0.0));
    let c = draft.vertex(DVec3::new(30.0, 20.0, 0.0));
    let d = draft.vertex(DVec3::new(0.0, 20.0, 0.0));
    let e = draft.vertex(DVec3::new(0.0, 0.0, 10.0));
    let f = draft.vertex(DVec3::new(30.0, 0.0, 10.0));
    let g = draft.vertex(DVec3::new(30.0, 20.0, 10.0));
    let h = draft.vertex(DVec3::new(0.0, 20.0, 10.0));
    let [ab, bc, cd, da] = [(a, b), (b, c), (c, d), (d, a)].map(|(s, t)| draft.line(s, t));
    let [ef, fg, gh, he] = [(e, f), (f, g), (g, h), (h, e)].map(|(s, t)| draft.line(s, t));
    let [ae, bf, cg, dh] = [(a, e), (b, f), (c, g), (d, h)].map(|(s, t)| draft.line(s, t));

    let faces = [
        draft.face(
            "Front",
            front,
            true,
            &[(ab, true), (bf, true), (ef, false), (ae, false)],
        ),
        draft.face(
            "Top",
            dome,
            true,
            &[(ef, true), (fg, true), (gh, true), (he, true)],
        ),
        draft.face(
            "Right",
            right,
            true,
            &[(bc, true), (cg, true), (fg, false), (bf, false)],
        ),
        draft.face(
            "Back",
            back,
            true,
            &[(cd, true), (dh, true), (gh, false), (cg, false)],
        ),
        draft.face(
            "Bottom",
            belly,
            false,
            &[(da, false), (cd, false), (bc, false), (ab, false)],
        ),
        draft.face(
            "Left",
            left,
            true,
            &[(da, true), (ae, true), (he, false), (dh, false)],
        ),
    ];
    let top = faces[1];
    (draft.file(&[&faces]), top)
}

#[test]
fn a_face_on_a_b_spline_surface_is_declined_by_its_number_its_name_and_its_surface() {
    let (text, top) = box_bulging_on_two_b_spline_faces();

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldSurface {
            face: top,
            name: "Top".to_owned(),
            keyword: "B_SPLINE_SURFACE_WITH_KNOTS".to_owned(),
        }),
        "the file is declined at its first face on a B-spline, 'Top', numbered #{top}"
    );
}

/// A box of 52.4 by 31.7 by 12.3 mm bored through along Z by a hole of radius
/// 4.35 about (17.9, 13.3), laid out the way OpenCascade's STEP processor —
/// FreeCAD's exporter — lays one out: its header, the product the shape
/// belongs to, its units as complex instances, its colour, every edge's curve
/// a `SURFACE_CURVE` carrying its curves on both faces, and the hole's wall one
/// cylindrical face whose loop runs round a circle, up the seam, round the
/// other circle and back down the seam. Written by hand for this test, entity
/// by entity; no real CAD program exported it.
const BOX_WITH_A_HOLE_BY_OPEN_CASCADE: &str =
    include_str!("fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it.step");

#[test]
fn a_box_with_a_hole_written_the_way_open_cascade_writes_it_reads_back_exact() {
    let (width, depth, height) = (52.4, 31.7, 12.3);
    let (center, radius) = (DVec2::new(17.9, 13.3), 4.35);

    let read = step::read(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box OpenCascade wrote is not read: {unread:?}"));

    assert!(read.is_exact(), "the box read is on the flats, not exact");
    let section = width * depth - PI * radius * radius;
    let volume = section * height;
    let area = 2.0 * section + 2.0 * (width + depth) * height + TAU * radius * height;
    let tolerance = Scale::HAIR * Scale::of(width).eps();
    assert!(
        (read.volume() - volume).abs() <= tolerance * area,
        "the box read encloses {} mm³, the box less its hole {volume} mm³ — {} apart, {} allowed",
        read.volume(),
        (read.volume() - volume).abs(),
        tolerance * area
    );
    assert_eq!(
        faces(&read),
        7,
        "the box read answers to {} faces, not its six sides and the hole's wall",
        faces(&read)
    );
    let (low, high) = read.bounds().expect("the box read holds matter");
    assert!(
        low.abs().max_element() <= tolerance
            && (high - DVec3::new(width, depth, height))
                .abs()
                .max_element()
                <= tolerance,
        "the box read spans {low} to {high}, the file's from the origin to ({width}, {depth}, {height})"
    );
    let down_the_hole = read.ray_hit(center.extend(2.0 * height), DVec3::NEG_Z);
    assert!(
        down_the_hole.is_none(),
        "a ray down the hole's axis meets the box read, at {down_the_hole:?}"
    );
}

/// The box of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, written by the same hand in
/// inches, through the conversion-based unit OpenCascade writes for them.
const BOX_WITH_A_HOLE_IN_INCHES: &str = include_str!(
    "fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_inches.step"
);

/// The box of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, written by the same hand in
/// metres.
const BOX_WITH_A_HOLE_IN_METRES: &str = include_str!(
    "fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_metres.step"
);

#[test]
fn a_box_with_a_hole_written_in_inches_or_in_metres_reads_at_its_true_size() {
    let in_millimetres = step::read(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box in millimetres is not read: {unread:?}"));
    let tolerance = kernel_tolerance(&in_millimetres);
    let allowed = tolerance * area(&in_millimetres);
    let (low, high) = in_millimetres.bounds().expect("the box holds matter");

    for (unit, text) in [
        ("inches", BOX_WITH_A_HOLE_IN_INCHES),
        ("metres", BOX_WITH_A_HOLE_IN_METRES),
    ] {
        let read = step::read(text, 1.0)
            .unwrap_or_else(|unread| panic!("the box in {unit} is not read: {unread:?}"));

        assert!(
            read.is_exact(),
            "the box in {unit} is on the flats, not exact"
        );
        assert!(
            (read.volume() - in_millimetres.volume()).abs() <= allowed,
            "the box in {unit} encloses {} mm³, the box in millimetres {} mm³ — {allowed} allowed",
            read.volume(),
            in_millimetres.volume()
        );
        assert_eq!(
            faces(&read),
            faces(&in_millimetres),
            "the box in {unit} answers to {} faces, the box in millimetres to {}",
            faces(&read),
            faces(&in_millimetres)
        );
        let (read_low, read_high) = read.bounds().expect("the box read holds matter");
        assert!(
            (read_low - low).abs().max_element() <= tolerance
                && (read_high - high).abs().max_element() <= tolerance,
            "the box in {unit} spans {read_low} to {read_high} mm, the box in millimetres \
             {low} to {high}"
        );
    }
}

/// The box of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, its numbers those of the file
/// in millimetres, written by the same hand with a length unit of thousandths
/// of a gram: a unit no length can be read in.
const BOX_WITH_A_HOLE_IN_GRAMS: &str =
    include_str!("fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_grams.step");

#[test]
fn a_length_unit_the_reader_cannot_make_sense_of_is_declined_by_its_number() {
    let unit = "#431 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.GRAM.) );";
    assert!(
        BOX_WITH_A_HOLE_IN_GRAMS.lines().any(|line| line == unit),
        "the file's length unit is no longer {unit}"
    );

    let declined = step::read(BOX_WITH_A_HOLE_IN_GRAMS, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldUnit { entity: 431 }),
        "a box whose lengths are in grams is not declined by its unit, #431"
    );
}

/// The box of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, its hole countersunk at the
/// top for an imperial flat head: a cone of 41° about the hole's axis, from
/// the hole's radius at 10.15 mm up to the top face. Written by the same
/// hand, its angles in radians as OpenCascade writes them.
const BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS: &str = include_str!(
    "fixtures/a_box_with_a_countersunk_hole_written_the_way_open_cascade_writes_it.step"
);

/// The countersunk box, written by the same hand with its plane angles in
/// degrees, through a conversion-based unit told in radians.
const BOX_WITH_A_COUNTERSUNK_HOLE_IN_DEGREES: &str =
    include_str!("fixtures/a_box_with_a_countersunk_hole_written_in_degrees.step");

/// The countersunk box in radians, its plane angle unit written as a
/// steradian: a unit no plane angle can be read in.
const BOX_WITH_A_COUNTERSUNK_HOLE_IN_STERADIANS: &str = include_str!(
    "fixtures/a_box_with_a_countersunk_hole_written_with_its_plane_angles_in_steradians.step"
);

#[test]
fn a_countersunk_hole_written_in_degrees_reads_to_the_same_body_as_in_radians() {
    let (width, depth, height, radius, floor) = (52.4, 31.7, 12.3, 4.35, 10.15);
    let sink = height - floor;
    let brim = radius + sink * 41f64.to_radians().tan();
    let volume = width * depth * height
        - PI * radius * radius * floor
        - PI * sink * (radius * radius + radius * brim + brim * brim) / 3.0;
    let in_radians = step::read(BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS, 1.0)
        .unwrap_or_else(|unread| panic!("the box in radians is not read: {unread:?}"));
    let tolerance = kernel_tolerance(&in_radians);
    let allowed = tolerance * area(&in_radians);
    assert!(
        (in_radians.volume() - volume).abs() <= allowed,
        "the box in radians encloses {} mm³, the box less its countersunk hole {volume} mm³",
        in_radians.volume()
    );

    let read = step::read(BOX_WITH_A_COUNTERSUNK_HOLE_IN_DEGREES, 1.0)
        .unwrap_or_else(|unread| panic!("the box in degrees is not read: {unread:?}"));

    assert!(
        read.is_exact(),
        "the box in degrees is on the flats, not exact"
    );
    assert!(
        (read.volume() - in_radians.volume()).abs() <= allowed,
        "the box in degrees encloses {} mm³, the box in radians {} mm³ — {allowed} allowed",
        read.volume(),
        in_radians.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&in_radians),
        "the box in degrees answers to {} faces, the box in radians to {}",
        faces(&read),
        faces(&in_radians)
    );
    let (low, high) = read.bounds().expect("the box in degrees holds matter");
    let (radians_low, radians_high) = in_radians
        .bounds()
        .expect("the box in radians holds matter");
    assert!(
        (low - radians_low).abs().max_element() <= tolerance
            && (high - radians_high).abs().max_element() <= tolerance,
        "the box in degrees spans {low} to {high}, the box in radians {radians_low} to \
         {radians_high}"
    );
}

#[test]
fn a_plane_angle_unit_the_reader_cannot_make_sense_of_is_declined_by_its_number() {
    let unit = "#487 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.STERADIAN.) );";
    assert!(
        BOX_WITH_A_COUNTERSUNK_HOLE_IN_STERADIANS
            .lines()
            .any(|line| line == unit),
        "the file's plane angle unit is no longer {unit}"
    );

    let declined = step::read(BOX_WITH_A_COUNTERSUNK_HOLE_IN_STERADIANS, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldUnit { entity: 487 }),
        "a countersunk box whose plane angles are in steradians is not declined by its unit, #487"
    );
}

/// A box from `low` to `high` on six planes, written into `draft`: the faces
/// of one solid.
fn plain_box(draft: &mut Draft, low: DVec3, high: DVec3) -> Vec<usize> {
    let front = draft.plane(low, DVec3::NEG_Y, DVec3::X);
    let right = draft.plane(high, DVec3::X, DVec3::Y);
    let back = draft.plane(high, DVec3::Y, DVec3::NEG_X);
    let left = draft.plane(low, DVec3::NEG_X, DVec3::NEG_Y);
    let bottom = draft.plane(low, DVec3::NEG_Z, DVec3::X);
    let top = draft.plane(high, DVec3::Z, DVec3::X);
    let [a, b, c, d, e, f, g, h] = [
        DVec3::new(low.x, low.y, low.z),
        DVec3::new(high.x, low.y, low.z),
        DVec3::new(high.x, high.y, low.z),
        DVec3::new(low.x, high.y, low.z),
        DVec3::new(low.x, low.y, high.z),
        DVec3::new(high.x, low.y, high.z),
        DVec3::new(high.x, high.y, high.z),
        DVec3::new(low.x, high.y, high.z),
    ]
    .map(|corner| draft.vertex(corner));
    let [ab, bc, cd, da] = [(a, b), (b, c), (c, d), (d, a)].map(|(s, t)| draft.line(s, t));
    let [ef, fg, gh, he] = [(e, f), (f, g), (g, h), (h, e)].map(|(s, t)| draft.line(s, t));
    let [ae, bf, cg, dh] = [(a, e), (b, f), (c, g), (d, h)].map(|(s, t)| draft.line(s, t));
    vec![
        draft.face(
            "Front",
            front,
            true,
            &[(ab, true), (bf, true), (ef, false), (ae, false)],
        ),
        draft.face(
            "Right",
            right,
            true,
            &[(bc, true), (cg, true), (fg, false), (bf, false)],
        ),
        draft.face(
            "Back",
            back,
            true,
            &[(cd, true), (dh, true), (gh, false), (cg, false)],
        ),
        draft.face(
            "Left",
            left,
            true,
            &[(da, true), (ae, true), (he, false), (dh, false)],
        ),
        draft.face(
            "Bottom",
            bottom,
            true,
            &[(da, false), (cd, false), (bc, false), (ab, false)],
        ),
        draft.face(
            "Top",
            top,
            true,
            &[(ef, true), (fg, true), (gh, true), (he, true)],
        ),
    ]
}

#[test]
fn a_file_holding_two_solids_is_declined_rather_than_read_as_its_first() {
    let mut draft = Draft::default();
    let first = plain_box(&mut draft, DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0));
    let second = plain_box(
        &mut draft,
        DVec3::new(40.0, 0.0, 0.0),
        DVec3::new(50.0, 10.0, 10.0),
    );
    let text = draft.file(&[&first, &second]);

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::SeveralSolids { count: 2 }),
        "a file of two boxes is not declined as holding two solids"
    );
}

/// Two pipes of radius 5 meeting in a mitre: one along X from x = -30, one
/// along Y up to y = 30, each cut on the plane x + y = 0 that bisects their
/// elbow, where their walls meet along an ellipse and no face of a plane
/// stands.
fn mitred_pipes() -> Body {
    let diagonal = (DVec3::X - DVec3::Y).normalize();
    let along_x = Frame {
        origin: DVec3::new(-30.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let along_y = Frame {
        origin: DVec3::new(0.0, -10.0, 0.0),
        u: DVec3::Z,
        v: DVec3::X,
    };
    let beyond = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: diagonal,
    };
    let before = Frame {
        origin: DVec3::ZERO,
        u: diagonal,
        v: DVec3::Z,
    };
    let everything = || Contour::rectangle(DVec2::splat(-60.0), DVec2::splat(60.0));
    let first = on_a_part(raised(disc(DVec2::ZERO, 5.0), along_x, 40.0))
        .difference(&raised(everything(), beyond, 60.0))
        .expect("the exact kernel cuts the first pipe");
    let second = on_a_part(raised(disc(DVec2::ZERO, 5.0), along_y, 40.0))
        .difference(&raised(everything(), before, 60.0))
        .expect("the exact kernel cuts the second pipe");
    first
        .union(&second)
        .expect("the exact kernel joins the two pipes")
}

#[test]
fn mitred_pipes_meeting_along_an_ellipse_between_two_cylinders_read_back_exact() {
    reads_back_as_written_with(&mitred_pipes(), &["ELLIPSE", "CYLINDRICAL_SURFACE"]);
}

/// The file `step::of` writes for the shaft cut at a slant, declaring
/// `uncertainty` when given one, the vertex its ellipse edge runs from and
/// back to moved `by` along Z: off the slanted plane, still on the wall.
/// Handed back with the number of that edge.
fn the_slanted_shaft_with_its_ellipse_s_end_moved(
    by: f64,
    uncertainty: Option<&str>,
) -> (String, usize) {
    let text = step::of(&shaft_cut_at_a_slant(), 1.0).expect("the shaft is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let ellipse = instance_of(
        (lines.iter())
            .find(|line| line.contains("=ELLIPSE("))
            .expect("the shaft's rim is written as an ellipse"),
    );
    let edge_line = (lines.iter())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{ellipse},")))
        .expect("an edge runs along the ellipse")
        .clone();
    let edge = instance_of(&edge_line);
    let (_, after) = edge_line
        .split_once("('',#")
        .expect("the edge's first vertex");
    let vertex: usize = after[..after.find(',').expect("then its second")]
        .parse()
        .expect("a vertex number");
    let point: usize = (lines.iter())
        .find(|line| line.starts_with(&format!("#{vertex}=VERTEX_POINT(")))
        .and_then(|line| line.split_once(",#"))
        .and_then(|(_, rest)| rest.trim_end_matches(");").parse().ok())
        .expect("the vertex's point");
    let at = (lines.iter())
        .position(|line| line.starts_with(&format!("#{point}=CARTESIAN_POINT(")))
        .expect("the point is in the file");
    let (head, coordinates) = lines[at].split_once("('',(").expect("its coordinates");
    let mut each: Vec<String> = (coordinates.trim_end_matches("));").split(','))
        .map(str::to_owned)
        .collect();
    let z: f64 = each[2].parse().expect("a height");
    each[2] = format!("{:?}", z + by);
    lines[at] = format!("{head}('',({}));", each.join(","));
    if let Some(declared) = uncertainty {
        let line = (lines.iter_mut())
            .find(|line| line.contains("=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE("))
            .expect("the file declares its uncertainty");
        let (head, rest) = line.split_once("LENGTH_MEASURE(").expect("as a length");
        let (_, tail) = rest.split_once(')').expect("closed");
        *line = format!("{head}LENGTH_MEASURE({declared}){tail}");
    }
    (lines.join("\n") + "\n", edge)
}

#[test]
fn a_conic_edge_whose_end_stands_far_off_its_cut_is_declined_by_its_number() {
    let (text, edge) = the_slanted_shaft_with_its_ellipse_s_end_moved(1.0, None);

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::EdgeOffItsFaces { edge }),
        "an ellipse edge whose end stands a millimetre off its plane is not declined by its \
         number, #{edge}"
    );
}

#[test]
fn a_conic_edge_whose_end_stands_a_few_declared_uncertainties_off_its_cut_reads() {
    let shaft = shaft_cut_at_a_slant();
    let tolerance = kernel_tolerance(&shaft);
    let off = 5e-3;
    assert!(
        off > 1e3 * tolerance,
        "the end is not moved further than a thousand of the kernel's tolerances"
    );
    let (text, _) = the_slanted_shaft_with_its_ellipse_s_end_moved(off, Some("1.E-3"));

    let read = step::read(&text, 1.0).unwrap_or_else(|unread| {
        panic!(
            "an ellipse edge whose end stands five of the file's declared uncertainties off its \
             plane is not read: {unread:?}"
        )
    });

    assert!(read.is_exact(), "the shaft read is on the flats, not exact");
    let allowed = tolerance * area(&shaft) * (1.0 + 1e-12);
    assert!(
        (read.volume() - shaft.volume()).abs() <= allowed,
        "the shaft read encloses {}, the shaft written {} — {allowed} allowed",
        read.volume(),
        shaft.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&shaft),
        "the shaft read has other faces"
    );
}

/// The box with a hole of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, written by the
/// same hand with every edge from its end to its start against its curve,
/// and every use of it flipped: the same solid.
const BOX_WITH_A_HOLE_EVERY_EDGE_AGAINST_ITS_CURVE: &str =
    include_str!("fixtures/a_box_with_a_hole_written_with_every_edge_against_its_curve.step");

/// The countersunk box of `BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS`, written
/// the same way.
const BOX_WITH_A_COUNTERSUNK_HOLE_EVERY_EDGE_AGAINST_ITS_CURVE: &str = include_str!(
    "fixtures/a_box_with_a_countersunk_hole_written_with_every_edge_against_its_curve.step"
);

#[test]
fn a_box_whose_every_edge_runs_against_its_curve_reads_to_the_same_body() {
    for (shape, along, against) in [
        (
            "box with a hole",
            BOX_WITH_A_HOLE_BY_OPEN_CASCADE,
            BOX_WITH_A_HOLE_EVERY_EDGE_AGAINST_ITS_CURVE,
        ),
        (
            "countersunk box",
            BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS,
            BOX_WITH_A_COUNTERSUNK_HOLE_EVERY_EDGE_AGAINST_ITS_CURVE,
        ),
    ] {
        let as_written = step::read(along, 1.0)
            .unwrap_or_else(|unread| panic!("the {shape} is not read: {unread:?}"));
        let tolerance = kernel_tolerance(&as_written);

        let reversed = step::read(against, 1.0).unwrap_or_else(|unread| {
            panic!("the {shape} with every edge against its curve is not read: {unread:?}")
        });

        assert!(
            reversed.is_exact(),
            "the reversed {shape} is on the flats, not exact"
        );
        let allowed = tolerance * area(&as_written);
        assert!(
            (reversed.volume() - as_written.volume()).abs() <= allowed,
            "the {shape} with every edge against its curve encloses {}, written along them {} — \
             {allowed} allowed",
            reversed.volume(),
            as_written.volume()
        );
        assert_eq!(
            faces(&reversed),
            faces(&as_written),
            "the {shape} with every edge against its curve has other faces"
        );
        let (low, high) = reversed.bounds().expect("the reversed body holds matter");
        let (written_low, written_high) = as_written.bounds().expect("the body holds matter");
        assert!(
            (low - written_low).abs().max_element() <= tolerance
                && (high - written_high).abs().max_element() <= tolerance,
            "the reversed {shape} spans {low} to {high}, written along its edges {written_low} \
             to {written_high}"
        );
    }
}

#[test]
fn a_file_holding_no_solid_is_declined_as_holding_none() {
    let text = step::of(&block(), 1.0).expect("the block is written");
    let solid = (text.lines())
        .find(|line| line.contains("=MANIFOLD_SOLID_BREP("))
        .expect("the file holds the block's solid");
    let (number, rest) = solid.split_once('=').expect("an instance line");
    let shell = rest
        .trim_start_matches("MANIFOLD_SOLID_BREP('',")
        .trim_end_matches(");");
    let surfaces_alone = text.replace(
        solid,
        &format!("{number}=SHELL_BASED_SURFACE_MODEL('',({shell}));"),
    );

    let declined = step::read(&surfaces_alone, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::NoSolid),
        "a file of surfaces alone is not declined as holding no solid"
    );
}
