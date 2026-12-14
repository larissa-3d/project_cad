//! How a mesh read from an STL file is lit: each facet a face of its own, so
//! each lit flat by its own normal at its three corners — and a mesh of a
//! few hundred thousand facets lit in a fraction of the time the smoothing
//! of an exact part's faces takes, again on every section plane.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; these are bullets the review
//! found.
//! - found in review: each facet of a mesh is lit at its three corners by its
//!   own unit normal, turned as the file winds it, what the smoothing gives a
//!   mesh whose every facet is a face of its own —
//!   `each_facet_of_a_mesh_is_lit_by_its_own_normal_at_its_three_corners`; a
//!   facet of no area is lit by a finite normal, never by one that is not a
//!   number — `a_facet_of_no_area_is_lit_by_a_finite_normal`
//! - found in review: lighting a mesh of two hundred thousand facets, and the
//!   half of it behind a section plane, takes well under a second — each in
//!   under a tenth of a second here, where the smoothing took close to half a
//!   second on the Mac and twice that in the CI —
//!   `a_mesh_of_two_hundred_thousand_facets_is_lit_in_a_tenth_of_a_second_and_its_section_too`

use std::f64::consts::TAU;
use std::time::{Duration, Instant};

use glam::DVec3;
use larissa_solid::{Body, stl};

/// How long lighting a mesh of two hundred thousand facets may take on the
/// wall clock. Flat normals take some 3 ms on the Mac, so the CI, twice as
/// slow, has some fifteen times its own need; the smoothing they replace took
/// 470 ms on the Mac, more than four times the bound.
const QUICK: Duration = Duration::from_millis(100);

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

/// A closed ring of radius 40 about Z, its tube of radius 10, cut into
/// `around` steps about its axis and `across` about its tube, each step two
/// facets turned outwards.
fn ring(around: usize, across: usize) -> Vec<[DVec3; 3]> {
    let at = |step: usize, turn: usize| {
        let u = TAU * (step % around) as f64 / around as f64;
        let v = TAU * (turn % across) as f64 / across as f64;
        let from_the_axis = 40.0 + 10.0 * v.cos();
        DVec3::new(
            from_the_axis * u.cos(),
            from_the_axis * u.sin(),
            10.0 * v.sin(),
        )
    };
    let mut triangles = Vec::with_capacity(2 * around * across);
    for step in 0..around {
        for turn in 0..across {
            let (a, b) = (at(step, turn), at(step + 1, turn));
            let (c, d) = (at(step + 1, turn + 1), at(step, turn + 1));
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    triangles
}

/// The unit normal a facet's winding turns it to.
fn own_normal([a, b, c]: [DVec3; 3]) -> DVec3 {
    (b - a).cross(c - a).normalize()
}

#[test]
fn each_facet_of_a_mesh_is_lit_by_its_own_normal_at_its_three_corners() {
    let mesh = mesh_of(&ring(24, 12));

    let lit = mesh.triangles_with_normals();

    let triangles = mesh.triangles();
    assert_eq!(
        lit.iter().map(|(corners, _)| *corners).collect::<Vec<_>>(),
        triangles,
        "the mesh is lit as other triangles than it is made of, or in another order"
    );
    let mut wrong = Vec::new();
    for (rank, (corners, normals)) in lit.iter().enumerate() {
        let own = own_normal(*corners);
        for (corner, normal) in normals.iter().enumerate() {
            if normal.distance(own) > 1e-12 {
                wrong.push(format!(
                    "facet {rank}, corner {corner}: lit by {normal}, its own normal {own}"
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a facet of a mesh is not lit flat by its own normal:\n  {}",
        wrong
            .iter()
            .take(8)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}

#[test]
fn a_facet_of_no_area_is_lit_by_a_finite_normal() {
    let mut triangles = ring(8, 6);
    let [a, b, _] = triangles[0];
    triangles.push([a, b, (a + b) / 2.0]);
    triangles.push([a, a, b]);

    let lit = mesh_of(&triangles).triangles_with_normals();

    let not_a_number: Vec<usize> = lit
        .iter()
        .enumerate()
        .filter(|(_, (_, normals))| !normals.iter().all(|normal| normal.is_finite()))
        .map(|(rank, _)| rank)
        .collect();
    assert_eq!(
        not_a_number,
        Vec::<usize>::new(),
        "a facet of no area is lit by a normal that is not a number"
    );
}

#[test]
fn a_mesh_of_two_hundred_thousand_facets_is_lit_in_a_tenth_of_a_second_and_its_section_too() {
    let mesh = mesh_of(&ring(500, 200));
    assert_eq!(mesh.triangles().len(), 200_000);

    let started = Instant::now();
    let lit = mesh.triangles_with_normals();
    let whole = started.elapsed();
    let behind = mesh.behind(DVec3::Z, 0.0);
    let started = Instant::now();
    let lit_behind = behind.triangles_with_normals();
    let section = started.elapsed();

    assert_eq!(lit.len(), 200_000, "the mesh is not lit whole");
    assert!(!lit_behind.is_empty(), "nothing is lit behind the plane");
    assert!(
        whole <= QUICK && section <= QUICK,
        "two hundred thousand facets are lit in {whole:?} and the half behind a section \
         plane in {section:?}, past {QUICK:?}"
    );
}
