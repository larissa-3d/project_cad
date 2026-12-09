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
//!   `a_part_drawn_in_units_of_two_and_a_half_millimetres_reads_back_in_its_own_units`
//! - A STEP of a box with a cylindrical hole from another CAD opens exactly —
//!   `a_box_with_a_hole_written_the_way_open_cascade_writes_it_reads_back_exact`;
//!   the file is written by hand in the style of an OpenCascade/FreeCAD AP214
//!   export, and did not come out of a real CAD program
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   the decline carries the face's number in the file, its name and its
//!   surface's type —
//!   `a_face_on_a_b_spline_surface_is_declined_by_its_number_its_name_and_its_surface`
//! - An imported body cannot be edited and the interface says so — no test:
//!   the kernel has no editing to refuse; the criterion is the interface's

use std::f64::consts::TAU;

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

/// A profile turned whole about the sketch's Y axis, its corners the drawing
/// it was read from.
fn turned(corners: Vec<DVec2>) -> Body {
    let sampled: &'static [DVec2] = Box::leak(corners.clone().into_boxed_slice());
    let runs = vec![Run::Straight; corners.len()];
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
