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
//! - set aside then, several bodies in one file, and answered by #1216: a file
//!   holding two solids reads as both rather than as its first —
//!   `a_file_holding_two_solids_reads_as_both_of_them`
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   lifted by #1457 (#1266): such a face is read, and the file that was
//!   declined here opens —
//!   `a_box_whose_top_and_bottom_lie_on_b_spline_surfaces_opens_exact`; a face
//!   on a surface still not read is declined by its number in the file, its
//!   name and its surface's keyword, rather than the surface's own number —
//!   `a_name_holding_a_semicolon_the_marks_of_a_comment_and_a_doubled_quote_is_read_whole`;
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
//!   two cones tangent along a ruling, which no part was found to write. The
//!   mutants of that middle, `%`, `*` and `(from * to) / 2`, are each a point
//!   of the edge's own curve too
//! - found by the mutants campaign: a flag written as neither true nor false
//!   is declined as malformed, not taken for false —
//!   `a_flag_written_as_neither_true_nor_false_is_declined_as_malformed`
//! - found by the mutants campaign: a cone written with a semi-angle past a
//!   right angle is declined as malformed —
//!   `a_cone_written_with_a_semi_angle_past_a_right_angle_is_declined_as_malformed`;
//!   so is one of a semi-angle of nought or of exactly a right angle, the
//!   bounds of the semi-angle being open —
//!   `a_cone_written_with_a_semi_angle_of_nought_or_of_exactly_a_right_angle_is_declined_as_malformed`
//! - found by the mutants campaign: in a file declaring no uncertainty, an
//!   edge's allowance falls back on the kernel's own tolerance, and a conic
//!   end a millimetre off is still declined —
//!   `a_conic_edge_far_off_its_cut_is_declined_in_a_file_declaring_no_uncertainty`
//! - found by the mutants campaign: a B-spline edge leaving its faces in its
//!   first span alone is declined, every span being sampled from the first —
//!   `a_b_spline_edge_leaving_its_faces_only_in_its_first_span_is_declined_by_its_number`
//! - found by the mutants campaign: a meet written as a coarse B-spline of
//!   eight cubic arcs, its knots uneven and its inner ones threefold, reads back
//!   on the kernel's meet — each sample taken inside its span and evaluated
//!   there, where a control polygon standing a fraction of a millimetre off
//!   the curve shows any sample taken wrong —
//!   `a_meet_written_as_eight_coarse_cubic_arcs_reads_back_on_the_kernel_s_meet`;
//!   and a parabola written as a cubic B-spline of four spans on uneven
//!   simple knots, its control polygon well off the curve, reads back exact —
//!   each round of de Boor weighing its points by its own knots —
//!   `a_parabola_written_as_a_coarse_b_spline_on_uneven_simple_knots_reads_back_exact`
//! - found by the mutants campaign: a parabola and a hyperbola cut on one side
//!   of their axis, both ends of the arc on that side, read back exact — the
//!   two ends' parameters keep their order —
//!   `a_parabola_and_a_hyperbola_kept_on_one_side_of_their_axis_read_back_exact`
//! - found on the way: a circle another CAD program writes as a B-spline
//!   between a plane and a cylinder reads back on the kernel's own circle, not
//!   declined as a curve the reader does not hold —
//!   `a_circle_a_foreign_cad_writes_as_a_b_spline_reads_back_on_the_kernel_s_circle`;
//!   and a straight edge written as a B-spline of degree one between two
//!   planes reads back on the kernel's own line —
//!   `a_straight_edge_a_foreign_cad_writes_as_a_b_spline_of_degree_one_reads_back_on_the_kernel_s_line`;
//!   a circle written as a rational B-spline is #1198's
//! - found by the second mutants campaign: a file in each prefix of the
//!   metre, and in the metre itself, reads at its true size —
//!   `a_block_written_in_every_prefix_of_the_metre_reads_at_its_true_size`
//! - found by the second mutants campaign: the uncertainty a file declares
//!   is read in the unit it is declared in and given back in the part's —
//!   `the_uncertainty_a_file_declares_is_read_in_its_own_unit_and_given_back_in_the_part_s`
//! - found by the second mutants campaign: the units are those of the
//!   context of the representation holding the solid, neither another
//!   representation's nor that of an instance shaped like one —
//!   `the_units_are_those_of_the_representation_holding_the_solid`
//! - found by the second mutants campaign: a conversion whose factor is
//!   written as a measure of another kind is declined by the unit —
//!   `a_length_converted_by_a_measure_of_angle_is_declined_by_its_unit`
//! - found by the second mutants campaign: a name holding a semicolon, the
//!   marks of a comment and a doubled quote is read whole, and comments
//!   between and within instances are passed over —
//!   `a_name_holding_a_semicolon_the_marks_of_a_comment_and_a_doubled_quote_is_read_whole`,
//!   `comments_between_and_within_instances_are_passed_over`
//! - found by the second mutants campaign: a plane on a placement of a kind
//!   the reader does not take is declined by that placement, not taken for a
//!   face on a surface the kernel does not hold —
//!   `a_plane_on_a_placement_the_reader_does_not_take_is_declined_by_the_placement`
//! - found by the second mutants campaign: a cylinder of no radius is
//!   declined as malformed —
//!   `a_cylinder_of_no_radius_is_declined_as_malformed`
//! - found by the second mutants campaign: an elliptic wall raised along a
//!   slant is declined as a surface the kernel does not hold —
//!   `an_elliptic_wall_raised_along_a_slant_is_declined_as_a_surface_the_kernel_does_not_hold`
//! - found by the second mutants campaign: an ellipse placed with a reference
//!   direction leaning on its axis reads as the projection of it —
//!   `an_ellipse_placed_with_a_reference_leaning_on_its_axis_reads_as_its_projection`
//! - found by the second mutants campaign: arcs of circles less than a turn,
//!   standing a quarter turn apart round a block's corners, read back exact —
//!   `a_block_rounded_at_its_four_upright_edges_reads_back_exact`
//! - found by the second mutants campaign, judged equivalent — no test: a
//!   cone's way, an elliptic wall's way and its raise square to the ellipse,
//!   a line's way and a circle's way tried with `>=` rather than `>`, differ
//!   only on a dot or a cross product exactly at its bound, which the checks
//!   before them exclude; a whole edge left to the next arm comes out as it
//!   does, its two ends' one parameter being no more than itself; a `/` not
//!   followed by `*` stands in no file outside a string; a value opening on
//!   neither a letter nor any mark a value opens on finds no name and is
//!   declined either way; and an unprefixed unit divides or multiplies by one
//! - found by the mutants campaign, judged equivalent — no test: an edge's
//!   gap tried against its allowance with `>=` rather than `>`, and its way
//!   tried with `>= 0.0`, differ only on an exact equality of two computed
//!   distances or a derivative square to a chord, which no file reaches. A
//!   conic's samples always run the way its own parameter does and the whole
//!   conic lies on the two surfaces it is the cut of, so where along it they
//!   are taken decides neither the curve nor the way: the parameter's centre
//!   added rather than taken away, an ellipse's parameter mutated, any
//!   monotone mutation of a parabola's or a hyperbola's, a full turn added to
//!   a conic not closed or already closed, and the stretch sampled shifted
//!   past its end leave the edge as it is. A bound on one multiplicity of a
//!   B-spline loosened, `*` or `+` for `+` and `-`, lets nothing through the
//!   count of every knot checked after it
//!
//! For #1196, a part standing on a STEP file, whose drawings, chamfers and
//! fillets name the faces of that file by number, and are found again by the
//! number the next reading gives them:
//! - a pin, green the day it was written: the faces of a solid are numbered in
//!   the order its closed shells list them, the outer shell first and then each
//!   void's —
//!   `the_faces_of_a_step_solid_are_numbered_in_the_order_of_its_shells`

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, step};

/// Reads a file of one solid.
fn read_solid(text: &str, millimetres_per_unit: f64) -> Result<Body, step::Unread> {
    step::read(text, millimetres_per_unit).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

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

    let read = read_solid(&text, millimetres_per_unit)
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
        .trim()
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

/// Each bulge holds a ninth of its box, its middle pole raised by 5, over the
/// 6000 mm³ between them, and tops out a quarter of that rise off the box.
#[test]
fn a_box_whose_top_and_bottom_lie_on_b_spline_surfaces_opens_exact() {
    let (text, _) = box_bulging_on_two_b_spline_faces();
    let volume = 6000.0 + 2.0 * 5.0 * 600.0 / 9.0;

    let read = read_solid(&text, 1.0)
        .unwrap_or_else(|unread| panic!("the bulging box is not read: {unread:?}"));

    assert!(read.is_exact(), "the bulging box is on the flats");
    assert_eq!(faces(&read), 6, "the faces of the bulging box");
    assert!(
        (read.volume() - volume).abs() <= 1e-9 * volume,
        "the bulging box encloses {} mm³, not {volume}",
        read.volume()
    );
    let (low, high) = read.bounds().expect("the bulging box holds matter");
    assert!(
        low.distance(DVec3::new(0.0, 0.0, -1.25)) <= 1e-6
            && high.distance(DVec3::new(30.0, 20.0, 11.25)) <= 1e-6,
        "the bulging box spans {low} to {high}"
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

    let read = read_solid(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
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
    let in_millimetres = read_solid(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box in millimetres is not read: {unread:?}"));
    let tolerance = kernel_tolerance(&in_millimetres);
    let allowed = tolerance * area(&in_millimetres);
    let (low, high) = in_millimetres.bounds().expect("the box holds matter");

    for (unit, text) in [
        ("inches", BOX_WITH_A_HOLE_IN_INCHES),
        ("metres", BOX_WITH_A_HOLE_IN_METRES),
    ] {
        let read = read_solid(text, 1.0)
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
    let in_radians = read_solid(BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS, 1.0)
        .unwrap_or_else(|unread| panic!("the box in radians is not read: {unread:?}"));
    let tolerance = kernel_tolerance(&in_radians);
    let allowed = tolerance * area(&in_radians);
    assert!(
        (in_radians.volume() - volume).abs() <= allowed,
        "the box in radians encloses {} mm³, the box less its countersunk hole {volume} mm³",
        in_radians.volume()
    );

    let read = read_solid(BOX_WITH_A_COUNTERSUNK_HOLE_IN_DEGREES, 1.0)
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
fn a_file_holding_two_solids_reads_as_both_of_them() {
    let mut draft = Draft::default();
    let spans = [
        (DVec3::ZERO, DVec3::new(30.0, 20.0, 10.0)),
        (DVec3::new(40.0, 0.0, 0.0), DVec3::new(50.0, 10.0, 10.0)),
    ];
    let [first, second] = spans.map(|(low, high)| plain_box(&mut draft, low, high));
    let text = draft.file(&[&first, &second]);

    let read = step::read(&text, 1.0)
        .unwrap_or_else(|unread| panic!("a file of two boxes is not read: {unread:?}"));

    assert_eq!(read.len(), 2, "a file of two boxes");
    for (body, (low, high)) in read.iter().zip(spans) {
        let volume = (high - low).element_product();
        let (read_low, read_high) = body.bounds().expect("the box read holds matter");
        assert!(
            body.is_exact()
                && faces(body) == 6
                && (body.volume() - volume).abs() <= kernel_tolerance(body) * area(body)
                && (read_low - low).abs().max_element() <= kernel_tolerance(body)
                && (read_high - high).abs().max_element() <= kernel_tolerance(body),
            "the box from {low} to {high} is read as {} mm³ from {read_low} to {read_high}",
            body.volume()
        );
    }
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

    let read = read_solid(&text, 1.0).unwrap_or_else(|unread| {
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
        let as_written = read_solid(along, 1.0)
            .unwrap_or_else(|unread| panic!("the {shape} is not read: {unread:?}"));
        let tolerance = kernel_tolerance(&as_written);

        let reversed = read_solid(against, 1.0).unwrap_or_else(|unread| {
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

/// A real as the standard writes one, its point never left out.
fn real(value: f64) -> String {
    let written = format!("{value:?}");
    match written.split_once('e') {
        Some((mantissa, exponent)) if mantissa.contains('.') => format!("{mantissa}E{exponent}"),
        Some((mantissa, exponent)) => format!("{mantissa}.E{exponent}"),
        None => written,
    }
}

/// The point the line `#number=CARTESIAN_POINT('',(x,y,z))` of a file
/// stands at.
fn point_of(lines: &[String], number: usize) -> DVec3 {
    let line = (lines.iter())
        .find(|line| line.starts_with(&format!("#{number}=CARTESIAN_POINT(")))
        .unwrap_or_else(|| panic!("#{number} is no point of the file"));
    let (_, coordinates) = line.split_once("('',(").expect("its coordinates");
    let [x, y, z] = [0, 1, 2].map(|rank| {
        (coordinates.trim_end_matches("));").split(',').nth(rank))
            .and_then(|coordinate| coordinate.parse::<f64>().ok())
            .expect("three coordinates")
    });
    DVec3::new(x, y, z)
}

/// `text`, declaring `declared` as the distance two of its points are one
/// under.
fn declaring_an_uncertainty_of(text: &str, declared: &str) -> String {
    let start = text
        .find("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(")
        .expect("the file declares its uncertainty")
        + "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(".len();
    let end = start + text[start..].find(')').expect("closed");
    format!("{}{declared}{}", &text[..start], &text[end..])
}

/// `text`, its representation's context assigning it no uncertainty.
fn declaring_no_uncertainty(text: &str) -> String {
    let start = text
        .find("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(")
        .expect("the context assigns an uncertainty");
    let end = start + text[start..].find("))").expect("closed") + 2;
    format!("{}{}", &text[..start], &text[end..])
}

#[test]
fn a_flag_written_as_neither_true_nor_false_is_declined_as_malformed() {
    let mut lines: Vec<String> = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .lines()
        .map(str::to_owned)
        .collect();
    let at = (lines.iter())
        .position(|line| line.contains("= ORIENTED_EDGE(") && line.ends_with(",.T.);"))
        .expect("the box uses an edge along its curve");
    let used = instance_of(&lines[at]);
    lines[at] = lines[at].replace(",.T.);", ",.U.);");

    let declined = step::read(&(lines.join("\n") + "\n"), 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::Malformed { entity: Some(used) }),
        "an edge used neither along its curve nor against it is not declined as malformed"
    );
}

/// The countersunk box in radians, its cone's semi-angle written `angle`;
/// handed back with the cone's number.
fn the_countersink_of_a_semi_angle_of(angle: &str) -> (String, usize) {
    let mut lines: Vec<String> = BOX_WITH_A_COUNTERSUNK_HOLE_IN_RADIANS
        .lines()
        .map(str::to_owned)
        .collect();
    let at = (lines.iter())
        .position(|line| line.contains("= CONICAL_SURFACE("))
        .expect("the countersink is a cone");
    let cone = instance_of(&lines[at]);
    let (head, _) = lines[at]
        .rsplit_once(',')
        .expect("its semi-angle comes last");
    lines[at] = format!("{head},{angle});");
    (lines.join("\n") + "\n", cone)
}

#[test]
fn a_cone_written_with_a_semi_angle_past_a_right_angle_is_declined_as_malformed() {
    let (text, cone) = the_countersink_of_a_semi_angle_of("2.");

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::Malformed { entity: Some(cone) }),
        "a cone of a semi-angle of two radians is not declined as malformed"
    );
}

#[test]
fn a_cone_written_with_a_semi_angle_of_nought_or_of_exactly_a_right_angle_is_declined_as_malformed()
{
    let right_angle = real(FRAC_PI_2);
    assert_eq!(
        right_angle.parse::<f64>().ok(),
        Some(FRAC_PI_2),
        "the right angle is not written as the very number it is read back as"
    );

    for angle in ["0.", right_angle.as_str()] {
        let (text, cone) = the_countersink_of_a_semi_angle_of(angle);

        let declined = step::read(&text, 1.0).err();

        assert_eq!(
            declined,
            Some(step::Unread::Malformed { entity: Some(cone) }),
            "a cone of a semi-angle of {angle} radians is not declined as malformed"
        );
    }
}

#[test]
fn a_conic_edge_far_off_its_cut_is_declined_in_a_file_declaring_no_uncertainty() {
    let as_written = step::of(&shaft_cut_at_a_slant(), 1.0).expect("the shaft is written");
    assert!(
        step::read(&declaring_no_uncertainty(&as_written), 1.0).is_ok(),
        "the shaft is not read once its file declares no uncertainty"
    );
    let (text, edge) = the_slanted_shaft_with_its_ellipse_s_end_moved(1.0, None);

    let declined = step::read(&declaring_no_uncertainty(&text), 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::EdgeOffItsFaces { edge }),
        "in a file declaring no uncertainty, an ellipse edge whose end stands a millimetre off \
         its plane is not declined by its number, #{edge}"
    );
}

/// The file `step::of` writes for `body`, the first pole of its first
/// B-spline edge moved `by`: the edge still leaves from its vertex, strays
/// off its faces through its first knot span alone, and runs on them after.
/// Handed back with the number of that edge.
fn with_the_first_pole_of_its_first_spline_moved(body: &Body, by: DVec3) -> (String, usize) {
    let text = step::of(body, 1.0).expect("an exact body is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let spline = (lines.iter())
        .find(|line| line.contains("=B_SPLINE_CURVE_WITH_KNOTS("))
        .expect("the file holds a B-spline edge")
        .clone();
    let (_, listed) = spline
        .split_once(",(")
        .expect("the spline lists its points");
    let first: usize = listed[..listed.find(',').expect("more than one")]
        .trim_start_matches('#')
        .parse()
        .expect("a reference");
    let moved = point_of(&lines, first) + by;
    let at = (lines.iter())
        .position(|line| line.starts_with(&format!("#{first}=CARTESIAN_POINT(")))
        .expect("the first pole is a point of the file");
    lines[at] = format!(
        "#{first}=CARTESIAN_POINT('',({},{},{}));",
        real(moved.x),
        real(moved.y),
        real(moved.z)
    );
    let curve = instance_of(&spline);
    let edge = (lines.iter())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{curve},")))
        .map(|line| instance_of(line))
        .expect("an edge runs along the spline");
    (lines.join("\n") + "\n", edge)
}

#[test]
fn a_b_spline_edge_leaving_its_faces_only_in_its_first_span_is_declined_by_its_number() {
    let (text, edge) =
        with_the_first_pole_of_its_first_spline_moved(&shaft_drilled_from_the_side(0.0), DVec3::Y);

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::EdgeOffItsFaces { edge }),
        "a B-spline edge whose first pole stands a millimetre off is not declined by its number, \
         #{edge}"
    );
}

/// The file `step::of` writes for the shaft drilled from the side, declaring
/// an uncertainty of 10⁻⁵ mm, its first B-spline edge — the meet of the hole's
/// wall and the shaft's, round the hole — written again as eight cubic arcs,
/// one to each eighth of a turn about the hole, each leaving and reaching its
/// ends along the meet with the handles that lay such an arc of a circle
/// closest, 4/3 tan(π/16) of the turn: within a thousandth of a millimetre
/// of the meet, its control polygon a tenth of a millimetre off. On knots 0,
/// 1, 3, 4, 7, 8, 10, 13 and 14, three times over inside and four at the
/// ends, and on the first twenty-five of its points.
fn the_drilled_shaft_with_its_first_meet_in_eight_arcs() -> String {
    let text = step::of(&shaft_drilled_from_the_side(0.0), 1.0).expect("the shaft is written");
    let text = declaring_an_uncertainty_of(&text, "1.E-5");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let at = (lines.iter())
        .position(|line| line.contains("=B_SPLINE_CURVE_WITH_KNOTS("))
        .expect("the file holds a B-spline edge");
    let spline = instance_of(&lines[at]);
    let (_, listed) = lines[at]
        .split_once(",(")
        .expect("the spline lists its points");
    let poles: Vec<usize> = listed[..listed.find(')').expect("the list closes")]
        .split(',')
        .map(|pole| pole.trim_start_matches('#').parse().expect("a reference"))
        .collect();
    let vertex: usize = (lines.iter())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{spline},")))
        .and_then(|line| line.split_once("('',#"))
        .and_then(|(_, rest)| rest.split(',').next()?.parse().ok())
        .expect("an edge runs along the spline from a vertex");
    let start: usize = (lines.iter())
        .find(|line| line.starts_with(&format!("#{vertex}=VERTEX_POINT(")))
        .and_then(|line| line.split_once(",#"))
        .and_then(|(_, rest)| rest.trim_end_matches(");").parse().ok())
        .expect("the vertex's point");
    let start = point_of(&lines, start);
    let side = start.x.signum();
    let angle = |point: DVec3| (point.z - 15.0).atan2(point.y);
    let from = angle(start);
    let way = ((angle(point_of(&lines, poles[1])) - from + PI).rem_euclid(TAU) - PI).signum();
    let on = |turn: f64| {
        let (sin, cos) = turn.sin_cos();
        DVec3::new(
            side * (100.0 - 16.0 * cos * cos).sqrt(),
            4.0 * cos,
            15.0 + 4.0 * sin,
        )
    };
    let tangent = |turn: f64| {
        let (sin, cos) = turn.sin_cos();
        DVec3::new(
            side * 16.0 * cos * sin / (100.0 - 16.0 * cos * cos).sqrt(),
            -4.0 * sin,
            4.0 * cos,
        )
    };
    let eighth = way * FRAC_PI_4;
    let handle = 4.0 / 3.0 * (eighth / 4.0).tan();
    let mut arcs = vec![start];
    for rank in 0..8 {
        let (leaving, reaching) = (
            from + eighth * f64::from(rank),
            from + eighth * f64::from(rank + 1),
        );
        arcs.push(on(leaving) + tangent(leaving) * handle);
        arcs.push(on(reaching) - tangent(reaching) * handle);
        arcs.push(if rank == 7 { start } else { on(reaching) });
    }
    for (pole, at) in poles.iter().zip(&arcs) {
        let line = (lines.iter_mut())
            .find(|line| line.starts_with(&format!("#{pole}=CARTESIAN_POINT(")))
            .expect("each pole is a point of the file");
        *line = format!(
            "#{pole}=CARTESIAN_POINT('',({},{},{}));",
            real(at.x),
            real(at.y),
            real(at.z)
        );
    }
    let kept: Vec<String> = poles[..arcs.len()]
        .iter()
        .map(|pole| format!("#{pole}"))
        .collect();
    lines[at] = format!(
        "#{spline}=B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,\
         (4,3,3,3,3,3,3,3,4),(0.,1.,3.,4.,7.,8.,10.,13.,14.),.UNSPECIFIED.);",
        kept.join(",")
    );
    lines.join("\n") + "\n"
}

#[test]
fn a_meet_written_as_eight_coarse_cubic_arcs_reads_back_on_the_kernel_s_meet() {
    let shaft = shaft_drilled_from_the_side(0.0);
    let text = the_drilled_shaft_with_its_first_meet_in_eight_arcs();

    let read = read_solid(&text, 1.0).unwrap_or_else(|unread| {
        panic!("a meet written as eight cubic arcs within the file's uncertainty is not read: {unread:?}")
    });

    assert!(read.is_exact(), "the shaft read is on the flats, not exact");
    let allowed = kernel_tolerance(&shaft) * area(&shaft) * (1.0 + 1e-12);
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

/// `body` with everything below the plane z = `height` taken away.
fn above(body: Body, height: f64) -> Body {
    let floor = Frame {
        origin: DVec3::new(0.0, 0.0, height),
        u: DVec3::Y,
        v: DVec3::X,
    };
    body.difference(&raised(
        Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0)),
        floor,
        30.0,
    ))
    .expect("the exact kernel cuts it level")
}

/// The parabola's arc runs from z = 2.1 to the base at z = √75 and the
/// hyperbola's from z = 2 to the base at z = √84: one side of each axis,
/// their ends at heights whose remainders by twice the parabola's focal
/// length, 2.24, and by the hyperbola's imaginary semi-axis, 4, come in the
/// other order than the heights do.
#[test]
fn a_parabola_and_a_hyperbola_kept_on_one_side_of_their_axis_read_back_exact() {
    reads_back_as_written_with(&above(cone_cut_along_a_ruling(), 2.1), &["PARABOLA"]);
    reads_back_as_written_with(
        &above(cone_cut_steeper_than_its_rulings(), 2.0),
        &["HYPERBOLA"],
    );
}

/// The B-spline of `degree` on `knots` through `poles`, the knot `at`
/// inserted once more: the same curve, on one more pole (Boehm).
fn with_a_knot_at(
    knots: &[f64],
    poles: &[DVec3],
    degree: usize,
    at: f64,
) -> (Vec<f64>, Vec<DVec3>) {
    let span = (degree..knots.len() - degree - 1)
        .rfind(|&span| knots[span] <= at)
        .expect("the knot falls inside the curve's knots");
    let mut inserted = poles[..=span - degree].to_vec();
    for rank in span - degree + 1..=span {
        let share = (at - knots[rank]) / (knots[rank + degree] - knots[rank]);
        inserted.push(poles[rank - 1] * (1.0 - share) + poles[rank] * share);
    }
    inserted.extend_from_slice(&poles[span..]);
    let mut more = knots[..=span].to_vec();
    more.push(at);
    more.extend_from_slice(&knots[span + 1..]);
    (more, inserted)
}

/// The file `step::of` writes for the cone cut along a ruling, its parabola
/// edge's curve written again as a cubic B-spline of the very same arc: the
/// arc's quadratic Bézier raised to a cubic, the knots 0.2, 0.45 and 0.7
/// inserted once each — four spans of uneven lengths on simple knots, every
/// pole a point of the file of its own.
fn the_parabola_written_as_a_coarse_b_spline() -> String {
    let text = step::of(&cone_cut_along_a_ruling(), 1.0).expect("the cut cone is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let at = (lines.iter())
        .position(|line| line.contains("=PARABOLA("))
        .expect("the cut is written as a parabola");
    let parabola = instance_of(&lines[at]);
    let (_, rest) = lines[at].split_once("('',#").expect("its placement");
    let (placement, focal) = rest
        .trim_end_matches(");")
        .split_once(',')
        .expect("then its focal length");
    let focal: f64 = focal.parse().expect("a focal length");
    let placement: usize = placement.parse().expect("a placement");
    let references: Vec<usize> = (lines.iter())
        .find(|line| line.starts_with(&format!("#{placement}=AXIS2_PLACEMENT_3D(")))
        .map(|line| {
            (line.split('#').skip(2))
                .map(|reference| {
                    reference
                        .trim_end_matches(");")
                        .trim_end_matches(',')
                        .parse()
                        .expect("a reference")
                })
                .collect()
        })
        .expect("the parabola's placement");
    let direction = |number: usize| {
        let line = (lines.iter())
            .find(|line| line.starts_with(&format!("#{number}=DIRECTION(")))
            .expect("a direction of the placement");
        let (_, coordinates) = line.split_once("('',(").expect("its coordinates");
        let each: Vec<f64> = (coordinates.trim_end_matches("));").split(','))
            .map(|coordinate| coordinate.parse().expect("a coordinate"))
            .collect();
        DVec3::new(each[0], each[1], each[2])
    };
    let center = point_of(&lines, references[0]);
    let (axis, first) = (direction(references[1]), direction(references[2]));
    let second = axis.cross(first);
    let ends: Vec<DVec3> = (lines.iter())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{parabola},")))
        .and_then(|line| line.split_once("('',"))
        .map(|(_, rest)| {
            (rest.split(',').take(2))
                .map(|vertex| {
                    let point: usize = (lines.iter())
                        .find(|line| line.starts_with(&format!("{vertex}=VERTEX_POINT(")))
                        .and_then(|line| line.split_once(",#"))
                        .and_then(|(_, rest)| rest.trim_end_matches(");").parse().ok())
                        .expect("the vertex's point");
                    point_of(&lines, point)
                })
                .collect()
        })
        .expect("an edge runs along the parabola");
    let on = |s: f64| center + first * (focal * s * s) + second * (2.0 * focal * s);
    let [from, to] = [ends[0], ends[1]].map(|end| (end - center).dot(second) / (2.0 * focal));
    let middle =
        on(from) + (first * (2.0 * focal * from) + second * (2.0 * focal)) * (to - from) / 2.0;
    let mut knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut poles = vec![
        on(from),
        (on(from) + middle * 2.0) / 3.0,
        (middle * 2.0 + on(to)) / 3.0,
        on(to),
    ];
    for at in [0.2, 0.45, 0.7] {
        (knots, poles) = with_a_knot_at(&knots, &poles, 3, at);
    }
    let last = (lines.iter())
        .rposition(|line| line.starts_with('#'))
        .expect("the file holds instances");
    let first = instance_of(&lines[last]) + 1;
    let mut written = Vec::new();
    for (rank, pole) in poles.iter().enumerate() {
        let number = first + rank;
        lines.insert(
            last + 1 + rank,
            format!(
                "#{number}=CARTESIAN_POINT('',({},{},{}));",
                real(pole.x),
                real(pole.y),
                real(pole.z)
            ),
        );
        written.push(format!("#{number}"));
    }
    lines[at] = format!(
        "#{parabola}=B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,(4,1,1,1,4),\
         (0.,0.2,0.45,0.7,1.),.UNSPECIFIED.);",
        written.join(",")
    );
    lines.join("\n") + "\n"
}

#[test]
fn a_parabola_written_as_a_coarse_b_spline_on_uneven_simple_knots_reads_back_exact() {
    let cut = cone_cut_along_a_ruling();
    let text = the_parabola_written_as_a_coarse_b_spline();
    assert!(
        !text.contains("=PARABOLA("),
        "the parabola is still written as one"
    );

    let read = read_solid(&text, 1.0).unwrap_or_else(|unread| {
        panic!("a parabola written as an exact B-spline is not read: {unread:?}")
    });

    assert!(
        read.is_exact(),
        "the cut cone read is on the flats, not exact"
    );
    let allowed = kernel_tolerance(&cut) * area(&cut) * (1.0 + 1e-12);
    assert!(
        (read.volume() - cut.volume()).abs() <= allowed,
        "the cut cone read encloses {}, the cut cone written {} — {allowed} allowed",
        read.volume(),
        cut.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&cut),
        "the cut cone read has other faces"
    );
}

/// The box with a hole of `BOX_WITH_A_HOLE_BY_OPEN_CASCADE`, both rims of its
/// hole written by the same hand the way another program writes a circle it
/// does not name one: a cubic B-spline of four arcs, one to each quarter
/// turn, its handles 4/3 tan(π/8) of the radius along the tangents — within
/// 2.7·10⁻⁴ of the radius of the circle — on knots 0, 1, 3, 4 and 7, three
/// times over inside; the file declaring an uncertainty of 10⁻⁵ mm.
const BOX_WITH_A_HOLE_ITS_RIMS_AS_B_SPLINES: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_rims_are_written_as_b_splines.step");

/// The same box, every straight edge of it written by the same hand as a
/// B-spline of degree one from one end to the other.
const BOX_WITH_A_HOLE_ITS_STRAIGHT_EDGES_AS_B_SPLINES: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_straight_edges_are_written_as_b_splines.step");

/// `text` read to the very body the box with a hole written with circles and
/// lines reads to: exact, of its volume within the kernel's tolerance, its
/// faces and its bounds.
fn reads_to_the_box_with_a_hole(text: &str, written: &str) {
    let as_written = read_solid(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a hole is not read: {unread:?}"));
    let tolerance = kernel_tolerance(&as_written);

    let read = read_solid(text, 1.0).unwrap_or_else(|unread| {
        panic!("the box with a hole whose {written} is not read: {unread:?}")
    });

    assert!(
        read.is_exact(),
        "the box whose {written} is on the flats, not exact"
    );
    let allowed = tolerance * area(&as_written);
    assert!(
        (read.volume() - as_written.volume()).abs() <= allowed,
        "the box whose {written} encloses {}, the box with circles and lines {} — {allowed} \
         allowed",
        read.volume(),
        as_written.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&as_written),
        "the box whose {written} has other faces"
    );
    let (low, high) = read.bounds().expect("the box read holds matter");
    let (written_low, written_high) = as_written.bounds().expect("the box holds matter");
    assert!(
        (low - written_low).abs().max_element() <= tolerance
            && (high - written_high).abs().max_element() <= tolerance,
        "the box whose {written} spans {low} to {high}, with circles and lines {written_low} \
         to {written_high}"
    );
}

#[test]
fn a_circle_a_foreign_cad_writes_as_a_b_spline_reads_back_on_the_kernel_s_circle() {
    reads_to_the_box_with_a_hole(
        BOX_WITH_A_HOLE_ITS_RIMS_AS_B_SPLINES,
        "rims are written as B-splines",
    );
}

#[test]
fn a_straight_edge_a_foreign_cad_writes_as_a_b_spline_of_degree_one_reads_back_on_the_kernel_s_line()
 {
    reads_to_the_box_with_a_hole(
        BOX_WITH_A_HOLE_ITS_STRAIGHT_EDGES_AS_B_SPLINES,
        "straight edges are written as B-splines of degree one",
    );
}

/// `text`, every point of it and its declared uncertainty given in units
/// of `millimetres` each.
fn in_units_of(text: &str, millimetres: f64) -> String {
    let scaled = |value: &str| real(value.parse::<f64>().expect("a length") / millimetres);
    let lines: Vec<String> = (text.lines())
        .map(|line| {
            if let Some((head, coordinates)) = line
                .split_once("=CARTESIAN_POINT('',(")
                .filter(|_| line.ends_with("));"))
            {
                let each: Vec<String> = (coordinates.trim_end_matches("));").split(','))
                    .map(scaled)
                    .collect();
                format!("{head}=CARTESIAN_POINT('',({}));", each.join(","))
            } else if let Some((head, rest)) = line.split_once("LENGTH_MEASURE(") {
                let (value, tail) = rest.split_once(')').expect("a measure closed");
                format!("{head}LENGTH_MEASURE({}){tail}", scaled(value))
            } else {
                line.to_owned()
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

#[test]
fn a_block_written_in_every_prefix_of_the_metre_reads_at_its_true_size() {
    let block = block();
    let tolerance = kernel_tolerance(&block);
    let in_millimetres = step::of(&block, 1.0).expect("the block is written");
    let unit = "SI_UNIT(.MILLI.,.METRE.)";
    assert!(
        in_millimetres.contains(unit),
        "the block is not written in millimetres"
    );
    let prefixes = [
        (".EXA.", 18),
        (".PETA.", 15),
        (".TERA.", 12),
        (".GIGA.", 9),
        (".MEGA.", 6),
        (".KILO.", 3),
        (".HECTO.", 2),
        (".DECA.", 1),
        ("$", 0),
        (".DECI.", -1),
        (".CENTI.", -2),
        (".MICRO.", -6),
        (".NANO.", -9),
        (".PICO.", -12),
        (".FEMTO.", -15),
        (".ATTO.", -18),
    ];

    for (prefix, power) in prefixes {
        let text = in_units_of(&in_millimetres, 1000.0 * 10f64.powi(power))
            .replace(unit, &format!("SI_UNIT({prefix},.METRE.)"));

        let read = read_solid(&text, 1.0).unwrap_or_else(|unread| {
            panic!("the block in {prefix} metres is not read: {unread:?}")
        });

        assert!(
            (read.volume() - block.volume()).abs() <= tolerance * area(&block),
            "the block in {prefix} metres encloses {} mm³, not {} mm³",
            read.volume(),
            block.volume()
        );
        let (low, high) = read.bounds().expect("the block read holds matter");
        let (block_low, block_high) = block.bounds().expect("the block holds matter");
        assert!(
            (low - block_low).abs().max_element() <= tolerance
                && (high - block_high).abs().max_element() <= tolerance,
            "the block in {prefix} metres spans {low} to {high} mm"
        );
    }
}

#[test]
fn the_uncertainty_a_file_declares_is_read_in_its_own_unit_and_given_back_in_the_part_s() {
    let shaft = shaft_cut_at_a_slant();
    let (moved_a_little, _) = the_slanted_shaft_with_its_ellipse_s_end_moved(5e-3, None);
    let last = moved_a_little
        .rfind("ENDSEC;")
        .expect("the data section closes");
    let in_metres = format!(
        "{}#9000=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));\n{}",
        &moved_a_little[..last],
        &moved_a_little[last..]
    );
    let start = in_metres
        .find("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(")
        .expect("the file declares its uncertainty");
    let (head, rest) = in_metres.split_at(start);
    let (_, tail) = rest.split_once("),#").expect("a measure, then its unit");
    let (_, after_unit) = tail.split_once(',').expect("then its name");
    let declared_in_metres =
        format!("{head}UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-6),#9000,{after_unit}");

    let read = read_solid(&declared_in_metres, 1.0).unwrap_or_else(|unread| {
        panic!(
            "an ellipse end five thousandths of a millimetre off, in a file declaring a \
             micrometre, is not read: {unread:?}"
        )
    });
    assert!(
        (read.volume() - shaft.volume()).abs() <= kernel_tolerance(&shaft) * area(&shaft),
        "the shaft read encloses {}, not {}",
        read.volume(),
        shaft.volume()
    );

    let (moved_further, edge) = the_slanted_shaft_with_its_ellipse_s_end_moved(1e-2, None);
    let declined = step::read(&moved_further, 1000.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::EdgeOffItsFaces { edge }),
        "an ellipse end a hundredth of a millimetre off, in a file declaring four tenths of a \
         micrometre, read into a part in metres, is not declined by its number, #{edge}"
    );
}

/// The OpenCascade box with its instance #9 written as `decoy`, beside a
/// context of its own assigning inches.
fn the_box_with_a_decoy(decoy: &str) -> String {
    let lines: Vec<String> = (BOX_WITH_A_HOLE_BY_OPEN_CASCADE.lines())
        .map(|line| {
            if line.starts_with("#9 = ") {
                decoy.to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect();
    let text = lines.join("\n") + "\n";
    let last = text.rfind("ENDSEC;").expect("the data section closes");
    format!(
        "{}#1000 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#1001,#432,#433)) REPRESENTATION_CONTEXT('','') );\n\
         #1001 = ( CONVERSION_BASED_UNIT('INCH',#1002) LENGTH_UNIT() NAMED_UNIT(#1003) );\n\
         #1002 = LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#431);\n\
         #1003 = DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.);\n{}",
        &text[..last],
        &text[last..]
    )
}

#[test]
fn the_units_are_those_of_the_representation_holding_the_solid() {
    let as_written = read_solid(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a hole is not read: {unread:?}"));
    assert!(
        BOX_WITH_A_HOLE_BY_OPEN_CASCADE.contains("#9 = PRODUCT_DEFINITION_CONTEXT(")
            && BOX_WITH_A_HOLE_BY_OPEN_CASCADE
                .contains("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#11,#15),")
            && BOX_WITH_A_HOLE_BY_OPEN_CASCADE
                .contains("#10 = ADVANCED_BREP_SHAPE_REPRESENTATION("),
        "the box's representation is no longer #10, holding the solid #15 beside its placement"
    );

    for (decoy, what) in [
        (
            "#9 = SHAPE_REPRESENTATION('',(#11),#1000);",
            "a representation in inches of the placement alone",
        ),
        (
            "#9 = SOLID_GROUP('',(#15),#1000);",
            "an instance in inches shaped as a representation of the solid",
        ),
    ] {
        let read = read_solid(&the_box_with_a_decoy(decoy), 1.0)
            .unwrap_or_else(|unread| panic!("the box beside {what} is not read: {unread:?}"));

        assert!(
            (read.volume() - as_written.volume()).abs()
                <= kernel_tolerance(&as_written) * area(&as_written),
            "the box beside {what} encloses {} mm³, not {} mm³",
            read.volume(),
            as_written.volume()
        );
    }
}

#[test]
fn a_length_converted_by_a_measure_of_angle_is_declined_by_its_unit() {
    let conversion = "#432 = LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#433);";
    assert!(
        BOX_WITH_A_HOLE_IN_INCHES.contains(conversion),
        "the inch is no longer converted by {conversion}"
    );
    let text = BOX_WITH_A_HOLE_IN_INCHES.replace(
        conversion,
        "#432 = LENGTH_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(25.4),#433);",
    );

    let declined = step::read(&text, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldUnit { entity: 431 }),
        "an inch converted by twenty-five radians and a half is not declined by its unit, #431"
    );
}

#[test]
fn a_name_holding_a_semicolon_the_marks_of_a_comment_and_a_doubled_quote_is_read_whole() {
    let (text, top) = box_bulging_on_two_b_spline_faces();
    let line = (text.lines())
        .find(|line| line.contains("ADVANCED_FACE('Top',"))
        .expect("the face 'Top'");
    let (bounds, surface) = line.split_once("),#").expect("its surface");
    let (surface, sense) = surface.split_once(',').expect("its sense");
    let renamed = bounds.replace("'Top'", "'Top; it''s /* not a comment */'");
    let named = text.replace(
        line,
        &format!("{renamed}),#900,{sense}\n#900=OFFSET_SURFACE('',#{surface},1.,.F.);"),
    );
    assert_ne!(named, text, "the face 'Top' is not renamed");

    let declined = step::read(&named, 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldSurface {
            face: top,
            name: "Top; it's /* not a comment */".to_owned(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "the face's name is not read whole"
    );
}

#[test]
fn comments_between_and_within_instances_are_passed_over() {
    let as_written = read_solid(BOX_WITH_A_HOLE_BY_OPEN_CASCADE, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a hole is not read: {unread:?}"));
    let shell = "#16 = CLOSED_SHELL('',(";
    assert!(
        BOX_WITH_A_HOLE_BY_OPEN_CASCADE.contains(shell),
        "the box's shell is no longer #16"
    );
    let commented = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .replace(
            "DATA;\n",
            "DATA;\n/* written by hand: a lone * and a lone / stand in this comment */\n",
        )
        .replace(shell, "#16 = CLOSED_SHELL('',/* its faces, a/b * c */(");

    let read = read_solid(&commented, 1.0)
        .unwrap_or_else(|unread| panic!("the box with comments is not read: {unread:?}"));

    assert!(
        (read.volume() - as_written.volume()).abs()
            <= kernel_tolerance(&as_written) * area(&as_written),
        "the box with comments encloses {} mm³, without them {} mm³",
        read.volume(),
        as_written.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&as_written),
        "the box with comments has other faces"
    );
}

#[test]
fn a_plane_on_a_placement_the_reader_does_not_take_is_declined_by_the_placement() {
    let mut lines: Vec<String> = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .lines()
        .map(str::to_owned)
        .collect();
    let face = (lines.iter())
        .find(|line| line.contains("= ADVANCED_FACE("))
        .expect("the box has a face")
        .clone();
    let (_, after_bounds) = face.split_once("),#").expect("the face names its surface");
    let plane = after_bounds[..after_bounds.find(',').expect("then its sense")].to_owned();
    let placement = (lines.iter())
        .find(|line| line.starts_with(&format!("#{plane} = PLANE('',#")))
        .and_then(|line| line.split_once(",#"))
        .map(|(_, rest)| rest.trim_end_matches(");").to_owned())
        .expect("the box's first face stands on a plane");
    let at = (lines.iter())
        .position(|line| line.starts_with(&format!("#{placement} = AXIS2_PLACEMENT_3D(")))
        .expect("the plane's placement");
    lines[at] = lines[at].replace("AXIS2_PLACEMENT_3D(", "AXIS2_PLACEMENT_2D(");

    let declined = step::read(&(lines.join("\n") + "\n"), 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::Unheld {
            entity: placement.parse().expect("a placement number"),
            keyword: "AXIS2_PLACEMENT_2D".to_owned(),
        }),
        "a plane on a placement in two dimensions is not declined by the placement"
    );
}

#[test]
fn a_cylinder_of_no_radius_is_declined_as_malformed() {
    let mut lines: Vec<String> = BOX_WITH_A_HOLE_BY_OPEN_CASCADE
        .lines()
        .map(str::to_owned)
        .collect();
    let at = (lines.iter())
        .position(|line| line.contains("= CYLINDRICAL_SURFACE("))
        .expect("the hole's wall is a cylinder");
    let cylinder = instance_of(&lines[at]);
    let (head, _) = lines[at].rsplit_once(',').expect("its radius comes last");
    lines[at] = format!("{head},0.);");

    let declined = step::read(&(lines.join("\n") + "\n"), 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::Malformed {
            entity: Some(cylinder)
        }),
        "a cylinder of radius nought is not declined as malformed"
    );
}

#[test]
fn an_elliptic_wall_raised_along_a_slant_is_declined_as_a_surface_the_kernel_does_not_hold() {
    let text = step::of(&elliptic_post(), 1.0).expect("the post is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let wall = (lines.iter())
        .find(|line| line.contains("=SURFACE_OF_LINEAR_EXTRUSION("))
        .expect("the post's wall is an ellipse raised")
        .clone();
    let surface = instance_of(&wall);
    let vector: usize = wall
        .trim_end_matches(");")
        .rsplit_once(",#")
        .and_then(|(_, number)| number.parse().ok())
        .expect("the wall is raised along a vector");
    let direction: usize = (lines.iter())
        .find(|line| line.starts_with(&format!("#{vector}=VECTOR('',#")))
        .and_then(|line| line.split_once("('',#"))
        .and_then(|(_, rest)| rest.split(',').next()?.parse().ok())
        .expect("the vector's direction");
    let at = (lines.iter())
        .position(|line| line.starts_with(&format!("#{direction}=DIRECTION(")))
        .expect("the direction is in the file");
    lines[at] = format!("#{direction}=DIRECTION('',(0.3,0.0,1.0));");
    let face = (lines.iter())
        .find(|line| line.contains("=ADVANCED_FACE(") && line.contains(&format!("),#{surface},")))
        .map(|line| instance_of(line))
        .expect("a face stands on the wall");

    let declined = step::read(&(lines.join("\n") + "\n"), 1.0).err();

    assert_eq!(
        declined,
        Some(step::Unread::UnheldSurface {
            face,
            name: String::new(),
            keyword: "SURFACE_OF_LINEAR_EXTRUSION".to_owned(),
        }),
        "an ellipse raised along a slant is not declined as a surface the kernel does not hold"
    );
}

#[test]
fn an_ellipse_placed_with_a_reference_leaning_on_its_axis_reads_as_its_projection() {
    let shaft = shaft_cut_at_a_slant();
    let text = step::of(&shaft, 1.0).expect("the shaft is written");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let placement: usize = (lines.iter())
        .find(|line| line.contains("=ELLIPSE('',#"))
        .and_then(|line| line.split_once("('',#"))
        .and_then(|(_, rest)| rest.split(',').next()?.parse().ok())
        .expect("the shaft's rim is an ellipse");
    let references: Vec<usize> = (lines.iter())
        .find(|line| line.starts_with(&format!("#{placement}=AXIS2_PLACEMENT_3D(")))
        .map(|line| {
            (line.split('#').skip(2))
                .map(|reference| {
                    (reference.trim_end_matches(");").trim_end_matches(','))
                        .parse()
                        .expect("a reference")
                })
                .collect()
        })
        .expect("the ellipse's placement");
    let direction = |number: usize| {
        let line = (lines.iter())
            .find(|line| line.starts_with(&format!("#{number}=DIRECTION(")))
            .expect("a direction of the placement");
        let (_, coordinates) = line.split_once("('',(").expect("its coordinates");
        let each: Vec<f64> = (coordinates.trim_end_matches("));").split(','))
            .map(|coordinate| coordinate.parse().expect("a coordinate"))
            .collect();
        DVec3::new(each[0], each[1], each[2])
    };
    let leaning = direction(references[2]) + direction(references[1]) * 0.5;
    let at = (lines.iter())
        .position(|line| line.starts_with(&format!("#{}=DIRECTION(", references[2])))
        .expect("the reference direction is in the file");
    lines[at] = format!(
        "#{}=DIRECTION('',({},{},{}));",
        references[2],
        real(leaning.x),
        real(leaning.y),
        real(leaning.z)
    );

    let read = read_solid(&(lines.join("\n") + "\n"), 1.0).unwrap_or_else(|unread| {
        panic!("an ellipse whose reference leans on its axis is not read: {unread:?}")
    });

    assert!(
        (read.volume() - shaft.volume()).abs() <= kernel_tolerance(&shaft) * area(&shaft),
        "the shaft read encloses {}, not {}",
        read.volume(),
        shaft.volume()
    );
    assert_eq!(
        faces(&read),
        faces(&shaft),
        "the shaft read has other faces"
    );
}

/// A block of 30 by 20 by 10, its four upright edges rounded to a radius of
/// 4: on its top and its bottom, four arcs of a quarter turn each, standing
/// a quarter turn apart.
fn block_rounded_at_its_upright_edges() -> Body {
    let corners = vec![
        DVec2::new(4.0, 0.0),
        DVec2::new(26.0, 0.0),
        DVec2::new(30.0, 4.0),
        DVec2::new(30.0, 16.0),
        DVec2::new(26.0, 20.0),
        DVec2::new(4.0, 20.0),
        DVec2::new(0.0, 16.0),
        DVec2::new(0.0, 4.0),
    ];
    let round = |x: f64, y: f64| Run::Round {
        center: DVec2::new(x, y),
        turn: FRAC_PI_2,
    };
    let runs = vec![
        Run::Straight,
        round(26.0, 4.0),
        Run::Straight,
        round(26.0, 16.0),
        Run::Straight,
        round(4.0, 16.0),
        Run::Straight,
        round(4.0, 4.0),
    ];
    on_a_part(raised(Contour { corners, runs }, GROUND, 10.0))
}

#[test]
fn a_block_rounded_at_its_four_upright_edges_reads_back_exact() {
    reads_back_as_written_with(
        &block_rounded_at_its_upright_edges(),
        &["CIRCLE", "CYLINDRICAL_SURFACE"],
    );
}

/// The faces of a block standing square to the axes, as FreeCAD lists them:
/// the way each faces, and how far along it its plane stands.
fn faces_of_a_block(low: DVec3, high: DVec3) -> [(DVec3, f64); 6] {
    [
        (DVec3::NEG_X, -low.x),
        (DVec3::NEG_Y, -low.y),
        (DVec3::Z, high.z),
        (DVec3::Y, high.y),
        (DVec3::NEG_Z, -low.z),
        (DVec3::X, high.x),
    ]
}

fn assert_flat_faces_numbered(body: &Body, expected: &[(DVec3, f64)], what: &str) {
    for (face, &(normal, level)) in expected.iter().enumerate() {
        let plane = body
            .plane_of(face)
            .unwrap_or_else(|| panic!("{what}: face {face} is not flat"));
        assert!(
            plane.normal.abs_diff_eq(normal, 1e-9)
                && !plane.corners.is_empty()
                && (plane.corners.iter()).all(|corner| (corner.dot(normal) - level).abs() <= 1e-9),
            "{what}: face {face} faces {} and holds {:?}, not the plane facing {normal} that \
             stands {level} along it",
            plane.normal,
            plane.corners
        );
    }
}

#[test]
fn the_faces_of_a_step_solid_are_numbered_in_the_order_of_its_shells() {
    let bored = "the box with a hole";
    let read = read_solid(
        include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step"),
        1.0,
    )
    .unwrap_or_else(|unread| panic!("{bored} is not read: {unread:?}"));
    let outer = faces_of_a_block(DVec3::ZERO, DVec3::new(40.0, 30.0, 20.0));
    assert_eq!(read.faces_end(), 7, "{bored}: where its numbers end");
    assert_flat_faces_numbered(&read, &outer, bored);
    let wall = read
        .ray_hit(DVec3::new(20.0, 15.0, 10.0), DVec3::X)
        .expect("a ray from within the hole meets its wall");
    assert_eq!(wall.face, 6, "{bored}: the wall of its hole");

    let hollow = "the box with a cubic void";
    let read = read_solid(
        include_str!("fixtures/a_box_with_a_cubic_void_exported_by_freecad.step"),
        1.0,
    )
    .unwrap_or_else(|unread| panic!("{hollow} is not read: {unread:?}"));
    let void = faces_of_a_block(DVec3::new(10.0, 12.0, 14.0), DVec3::new(20.0, 22.0, 24.0))
        .map(|(normal, level)| (-normal, -level));
    let shells = [
        faces_of_a_block(DVec3::ZERO, DVec3::splat(40.0)).as_slice(),
        void.as_slice(),
    ]
    .concat();
    assert_eq!(read.faces_end(), 12, "{hollow}: where its numbers end");
    assert_flat_faces_numbered(&read, &shells, hollow);
}
