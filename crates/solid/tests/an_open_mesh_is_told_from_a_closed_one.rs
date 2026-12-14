//! Whether a mesh read from an STL file is closed: every edge of it run by as
//! many triangles one way as the other, its corners compared exactly as the
//! file wrote them. That is what makes the volume its triangles enclose the
//! same wherever it is measured from, and so worth showing without a warning.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; this is the second
//! criterion's bullet, the kernel's half of it. The part document's half is
//! to be held in `crates/part/tests/an_stl_file_opens_as_a_reference_part.rs`,
//! the alert itself in `crates/app/tests/importing_an_stl_file.rs`.
//! - An open mesh shows the alert — a part written to STL and read back is
//!   closed, as the exact part was, round walls and all: the writer lays every
//!   corner two faces share at one place —
//!   `a_part_written_to_stl_reads_back_closed_as_the_part_was`; with one
//!   triangle taken out, a hole, it is open —
//!   `a_mesh_with_a_triangle_taken_out_is_open`; with one triangle turned
//!   over, a flipped face, it is open —
//!   `a_mesh_with_a_triangle_turned_over_is_open`; with a third triangle
//!   along one of its edges it is open —
//!   `a_mesh_with_an_edge_three_triangles_meet_along_is_open`; while two
//!   closed meshes touching along an edge, two triangles running it each way,
//!   are closed and enclose both their volumes —
//!   `two_closed_meshes_touching_along_an_edge_are_closed`; and a mesh of no
//!   triangle is closed, no edge of it lacking its partner and the nothing it
//!   encloses being exact — `a_mesh_of_no_triangle_is_closed`
//! - found in review: a place one facet writes `-0.000000e+00` and the next
//!   `0.000000e+00` is one corner, and the mesh round it closed —
//!   `a_corner_written_minus_zero_in_one_facet_and_zero_in_the_next_is_one_corner`

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, stl};

/// The export's coarse, normal and fine levels, in millimetres.
const LEVELS: [f64; 3] = [0.1, 0.02, 0.005];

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

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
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

/// 10 high, standing on the rectangle from `low` to `high`.
fn block_between(low: DVec2, high: DVec2) -> Body {
    on_a_part(raised(Contour::rectangle(low, high), GROUND, 10.0))
}

/// 30 by 20 by 10.
fn block() -> Body {
    block_between(DVec2::ZERO, DVec2::new(30.0, 20.0))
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

/// A cone of radius 10 and height 20, turned about the sketch's Y axis.
fn cone() -> Body {
    let corners: &'static [DVec2] = Box::leak(Box::new([
        DVec2::new(0.0, 0.0),
        DVec2::new(10.0, 0.0),
        DVec2::new(0.0, 20.0),
    ]));
    let triangles: &'static [[DVec2; 3]] =
        Box::leak(Box::new([[corners[0], corners[1], corners[2]]]));
    let profile = Profile {
        exact: Some((Contour::straight(corners.to_vec()), Vec::new())),
        sampled: Loop::straight(corners),
        sampled_holes: Vec::new(),
        triangles,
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

/// The part written to STL at the normal level, then read back.
fn read_back(part: &Body) -> Body {
    let bytes = stl::of(part, 0.02, 1.0).expect("the part is written");
    stl::read(&bytes, 1.0).expect("the file the export wrote is read")
}

/// `triangles` as a binary STL, read back: a mesh holding exactly them.
fn mesh_of(triangles: &[[DVec3; 3]]) -> Body {
    let mut bytes = vec![0; 80];
    bytes.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for &[a, b, c] in triangles {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for vector in [normal, a, b, c] {
            for number in vector.to_array() {
                bytes.extend_from_slice(&(number as f32).to_le_bytes());
            }
        }
        bytes.extend_from_slice(&[0, 0]);
    }
    stl::read(&bytes, 1.0).expect("the file is read")
}

#[test]
fn a_part_written_to_stl_reads_back_closed_as_the_part_was() {
    for (name, part) in [
        ("block", block()),
        ("bored cylinder", bored_cylinder()),
        ("cone", cone()),
    ] {
        assert!(part.is_closed(), "the exact {name} is a closed solid");
        for gap in LEVELS {
            let bytes = stl::of(&part, gap, 1.0).expect("the part is written");
            let read = stl::read(&bytes, 1.0).expect("the file the export wrote is read");

            assert!(
                read.is_closed(),
                "the {name} written at {gap} mm reads back open"
            );
        }
    }
}

#[test]
fn a_mesh_with_a_triangle_taken_out_is_open() {
    let mut triangles = read_back(&block()).triangles();
    assert!(
        mesh_of(&triangles).is_closed(),
        "the whole block reads back closed"
    );

    triangles.remove(5);

    assert!(
        !mesh_of(&triangles).is_closed(),
        "the block with a hole where its sixth triangle was reads as closed"
    );
}

#[test]
fn a_mesh_with_a_triangle_turned_over_is_open() {
    let mut triangles = read_back(&block()).triangles();
    assert!(
        mesh_of(&triangles).is_closed(),
        "the whole block reads back closed"
    );

    triangles[5].swap(1, 2);

    assert!(
        !mesh_of(&triangles).is_closed(),
        "the block with its sixth triangle facing inwards reads as closed"
    );
}

#[test]
fn a_mesh_with_an_edge_three_triangles_meet_along_is_open() {
    let mut triangles = read_back(&block()).triangles();
    assert!(
        mesh_of(&triangles).is_closed(),
        "the whole block reads back closed"
    );

    let [a, b, _] = triangles[0];
    triangles.push([b, a, (a + b) / 2.0 + DVec3::new(7.0, -3.0, 11.0)]);

    assert!(
        !mesh_of(&triangles).is_closed(),
        "the block with a fin standing on the edge from {a} to {b} reads as closed"
    );
}

#[test]
fn two_closed_meshes_touching_along_an_edge_are_closed() {
    let first = read_back(&block_between(DVec2::ZERO, DVec2::new(30.0, 20.0)));
    let second = read_back(&block_between(
        DVec2::new(30.0, 20.0),
        DVec2::new(60.0, 40.0),
    ));
    let both = mesh_of(&[first.triangles(), second.triangles()].concat());

    assert!(
        both.is_closed(),
        "two blocks touching along the upright at (30, 20) read as open"
    );
    assert!(
        (both.volume() - 2.0 * 6000.0).abs() < 1e-9,
        "two blocks of 6000 each enclose {}",
        both.volume(),
    );
}

#[test]
fn a_mesh_of_no_triangle_is_closed() {
    let nothing = mesh_of(&[]);

    assert!(
        nothing.is_empty(),
        "a file of no triangle reads as something"
    );
    assert!(nothing.is_closed());
}

/// A tetrahedron with its right angle at the origin and its legs 10, 20 and
/// 30 long along the axes, its faces turned outwards, as clear text: the
/// origin written `-0.000000e+00` on each axis in its first facet, as an
/// exporter that rounds a hair under nothing writes it, and `0.000000e+00`
/// in the others.
const A_TETRAHEDRON_WRITTEN_WITH_MINUS_ZEROS: &str = "\
solid signed zeros
  facet normal 0.000000e+00 0.000000e+00 -1.000000e+00
    outer loop
      vertex -0.000000e+00 -0.000000e+00 -0.000000e+00
      vertex 0.000000e+00 2.000000e+01 0.000000e+00
      vertex 1.000000e+01 0.000000e+00 0.000000e+00
    endloop
  endfacet
  facet normal 0.000000e+00 -1.000000e+00 0.000000e+00
    outer loop
      vertex 0.000000e+00 0.000000e+00 0.000000e+00
      vertex 1.000000e+01 0.000000e+00 0.000000e+00
      vertex 0.000000e+00 0.000000e+00 3.000000e+01
    endloop
  endfacet
  facet normal -1.000000e+00 0.000000e+00 0.000000e+00
    outer loop
      vertex 0.000000e+00 0.000000e+00 0.000000e+00
      vertex 0.000000e+00 0.000000e+00 3.000000e+01
      vertex 0.000000e+00 2.000000e+01 0.000000e+00
    endloop
  endfacet
  facet normal 8.571429e-01 4.285714e-01 2.857143e-01
    outer loop
      vertex 1.000000e+01 0.000000e+00 0.000000e+00
      vertex 0.000000e+00 2.000000e+01 0.000000e+00
      vertex 0.000000e+00 0.000000e+00 3.000000e+01
    endloop
  endfacet
endsolid signed zeros
";

#[test]
fn a_corner_written_minus_zero_in_one_facet_and_zero_in_the_next_is_one_corner() {
    let mesh = stl::read(A_TETRAHEDRON_WRITTEN_WITH_MINUS_ZEROS.as_bytes(), 1.0)
        .expect("the clear text is read");

    assert!(
        mesh.is_closed(),
        "the origin written -0 in one facet and 0 in the next splits the tetrahedron open"
    );
}
