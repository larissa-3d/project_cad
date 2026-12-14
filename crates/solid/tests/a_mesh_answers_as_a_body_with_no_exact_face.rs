//! What a mesh read from an STL file answers where a part answers by its
//! exact faces: no face to name, to number, to light whole or to lay a
//! drawing on — while the exact part beside it still answers by its own — and
//! its tolerances taken from how far its triangles reach.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; these are bullets the mutants
//! campaign found, each holding a place of `Body` the branch changed for
//! meshes from both sides, the mesh's and the exact part's.
//! - found by the mutants campaign: a mesh read from a file holds matter,
//!   and one of no triangle holds none —
//!   `a_mesh_read_from_a_file_holds_matter_and_one_of_no_triangle_none`
//! - found by the mutants campaign: a ray names the face of the exact part it
//!   meets, and nothing on the mesh of the same part —
//!   `a_ray_names_a_face_of_the_exact_part_and_nothing_on_its_mesh`
//! - found by the mutants campaign: a mesh numbers no face, holds none, has
//!   none flat, offers no plane and lights none whole, where the exact part
//!   numbers its faces past one and answers for a flat face of its own —
//!   `a_mesh_numbers_no_face_where_the_exact_part_numbers_its_own`
//! - found by the mutants campaign: what stands in front of a plane starts a
//!   drawing tolerance of the mesh's own reach off it, for a mesh reaching 30
//!   and one reaching 120 —
//!   `what_stands_in_front_of_a_plane_starts_a_drawing_tolerance_of_the_mesh_s_reach_off_it`
//! - found by the mutants campaign: a face of a mesh lying on a plane goes
//!   behind it, and never in front —
//!   `a_face_of_a_mesh_lying_on_a_plane_goes_behind_it_and_never_in_front`
//! - found by the mutants campaign: a mesh lies on a plane within the
//!   kernel's tolerance of its own reach —
//!   `a_mesh_lies_on_a_plane_within_the_kernel_s_tolerance_of_its_own_reach`

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::{Body, Loop, stl};

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

/// How far in front of a plane [`Body::in_front`] starts, as a share of the
/// body's reach: the drawing tolerance, a fifth of a thousandth.
const DRAWN: f64 = 2e-4;

/// The exact part: 30 by 20 by 10, standing on the ground at the origin.
fn block() -> Body {
    let outline = Contour::rectangle(DVec2::ZERO, DVec2::new(30.0, 20.0));
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let tool = Body::default()
        .tool_raised(&profile, GROUND, DVec3::Z * 10.0)
        .expect("the exact kernel raises it");
    Body::default()
        .union(&tool)
        .expect("the part takes the tool")
}

/// The block written to STL, read back with each of the file's millimetres
/// standing for `units` of the mesh.
fn the_block_s_mesh(units: f64) -> Body {
    let file = stl::of(&block(), 0.02, 1.0).expect("the block is written");
    stl::read(&file, 1.0 / units).expect("the file is read")
}

/// How far a body reaches from the origin as its box says, never less than
/// one: what its tolerances are taken against.
fn reach_of(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    Scale::of(low.abs().max(high.abs()).max_element()).reach()
}

#[test]
fn a_mesh_read_from_a_file_holds_matter_and_one_of_no_triangle_none() {
    let nothing = stl::read(&[[0u8; 80].as_slice(), &0u32.to_le_bytes()].concat(), 1.0)
        .expect("a file of no triangle is read");

    assert!(
        !the_block_s_mesh(1.0).is_empty(),
        "the block's mesh holds no matter"
    );
    assert!(nothing.is_empty(), "a mesh of no triangle holds matter");
}

#[test]
fn a_ray_names_a_face_of_the_exact_part_and_nothing_on_its_mesh() {
    let (from_above, down) = (DVec3::new(15.0, 10.0, 50.0), DVec3::NEG_Z);

    let on_the_part = block().ray_hit(from_above, down);
    let on_the_mesh = the_block_s_mesh(1.0).ray_hit(from_above, down);

    let hit = on_the_part.expect("a ray down the middle of the block meets no face of it");
    assert!(
        (hit.distance - 40.0).abs() < 1e-9 && hit.normal.distance(DVec3::Z) < 1e-9,
        "the ray meets the block {} along, facing {}, not its top 40 along, facing up",
        hit.distance,
        hit.normal,
    );
    assert!(
        block().has_face(hit.face),
        "the ray names face {}, which the block does not hold",
        hit.face
    );
    assert_eq!(
        on_the_mesh, None,
        "a ray names a face of a mesh, which has none"
    );
}

#[test]
fn a_mesh_numbers_no_face_where_the_exact_part_numbers_its_own() {
    let part = block();
    let mesh = the_block_s_mesh(1.0);
    let numbered = 0..part.faces_end();

    assert!(
        part.faces_end() > 1,
        "the block's faces end at {}",
        part.faces_end()
    );
    let top = numbered
        .clone()
        .find(|&face| {
            part.plane_of(face)
                .is_some_and(|plane| plane.normal.distance(DVec3::Z) < 1e-9)
        })
        .expect("the block offers its top's plane to a drawing");
    assert!(
        part.has_face(top) && part.is_flat(top) && part.triangles_of(top).next().is_some(),
        "the block's top, face {top}, is not held, flat and drawn"
    );
    assert_eq!(mesh.faces_end(), 0, "a mesh numbers its faces");
    let answered: Vec<usize> = numbered
        .filter(|&face| {
            mesh.has_face(face)
                || mesh.is_flat(face)
                || mesh.plane_of(face).is_some()
                || mesh.triangles_of(face).next().is_some()
        })
        .collect();
    assert_eq!(
        answered,
        Vec::<usize>::new(),
        "a mesh answers for faces of the exact part's numbers"
    );
}

#[test]
fn what_stands_in_front_of_a_plane_starts_a_drawing_tolerance_of_the_mesh_s_reach_off_it() {
    let mut wrong = Vec::new();
    for (units, height) in [(1.0, 5.0), (4.0, 20.0)] {
        let mesh = the_block_s_mesh(units);
        let reach = reach_of(&mesh);

        let in_front = mesh.in_front(DVec3::Z, height);

        let lowest = in_front.bounds().expect("matter stands in front").0.z;
        let expected = height + DRAWN * reach;
        if (lowest - expected).abs() > 1e-9 {
            wrong.push(format!(
                "a mesh reaching {reach}, in front of z = {height}: its lowest at {lowest}, \
                 not {expected}"
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_face_of_a_mesh_lying_on_a_plane_goes_behind_it_and_never_in_front() {
    let mesh = the_block_s_mesh(1.0);
    let reach = reach_of(&mesh);

    let behind_its_top = mesh.behind(DVec3::Z, 10.0);
    let in_front_of_its_top = mesh.in_front(DVec3::Z, 10.0);
    let behind_its_bottom = mesh.behind(DVec3::Z, 0.0);
    let in_front_of_its_bottom = mesh.in_front(DVec3::Z, 0.0);

    assert_eq!(
        behind_its_top.triangles(),
        mesh.triangles(),
        "the block behind the plane of its top is not the whole block"
    );
    assert!(
        in_front_of_its_top.is_empty(),
        "something of the block stands in front of the plane of its top"
    );
    let (low, high) = behind_its_bottom
        .bounds()
        .expect("the bottom lies on its plane and goes behind it");
    let area: f64 = behind_its_bottom
        .triangles()
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum();
    assert!(
        low.z == 0.0 && high.z == 0.0 && (area - 600.0).abs() < 1e-9,
        "the block behind the plane of its bottom spans z = {} to {} over {area}, not its \
         bottom alone",
        low.z,
        high.z,
    );
    let lowest = in_front_of_its_bottom
        .bounds()
        .expect("the block stands in front of its bottom")
        .0
        .z;
    assert!(
        (lowest - DRAWN * reach).abs() < 1e-9,
        "the block in front of the plane of its bottom starts at z = {lowest}, not a drawing \
         tolerance off it"
    );
}

#[test]
fn a_mesh_lies_on_a_plane_within_the_kernel_s_tolerance_of_its_own_reach() {
    let mut wrong = Vec::new();
    for units in [1.0, 4.0] {
        let mesh = the_block_s_mesh(units);
        let expected = Scale::of(reach_of(&mesh)).eps();

        let read = mesh.on_a_plane();

        if (read - expected).abs() > 1e-6 * expected {
            wrong.push(format!(
                "a mesh reaching {} lies on a plane within {read}, not {expected}",
                reach_of(&mesh)
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
