//! What an exact body read from a STEP answers a measure with: the area of one
//! of its faces, the length of one of its edges, and the shortest distance
//! between two of its vertices or edges; and what it shows cut through its
//! void. Pointing at them, the top bar and a part left as it was are the
//! interface's, held in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`.
//!
//! Each figure is held to a closed form of the part FreeCAD drew, never to a
//! figure FreeCAD gives, which OpenCascade approximates. The fixtures are
//! those of `a_part_other_cad_programs_wrote_reads_from_step.rs`, which says
//! where they come from and what each part is.
//!
//! Closes #1197 — the whole transcription is in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`; these are
//! the kernel's bullets.
//! - Pointing at a face of an imported STEP body with « Mesurer » reads its
//!   area; pointing at two vertices or edges reads the shortest distance
//!   between them; under test, on a body with a curved face and a void — the
//!   ball of the void of the box FreeCAD hollowed, a curved face with no edge,
//!   has the area of a sphere of its radius —
//!   `the_ball_of_a_void_read_from_step_has_the_area_of_a_sphere`; two
//!   corners of the box FreeCAD bored are the length of its diagonal apart —
//!   `two_corners_of_a_box_read_from_step_are_its_diagonal_apart`; a corner
//!   of it and the rim of its hole, a whole circle, are as far apart as the
//!   corner stands from the hole's axis less the radius, whichever is picked
//!   first —
//!   `a_corner_and_the_rim_of_a_hole_read_from_step_are_their_shortest_distance_apart`;
//!   the rim and a straight edge of the box beside it are as far apart as the
//!   edge stands from the axis less the radius, both nearest points inside
//!   their edges —
//!   `the_rim_of_a_hole_and_an_edge_beside_it_read_from_step_are_their_shortest_distance_apart`
//! - from the issue's "What it does", an edge picked alone reads its length:
//!   the rim of the hole is a circle's round, a straight edge its two
//!   vertices' distance —
//!   `an_edge_read_from_step_has_the_length_of_its_curve`
//! - On an imported STL, « Mesurer » reads nothing and says a mesh has no
//!   faces — a mesh gives no face an area, no edge a length and no two
//!   places a distance, rather than one read off its triangles —
//!   `a_mesh_read_from_stl_gives_no_face_an_area_and_no_edge_a_length`
//! - The section view cuts an imported STEP body through its void, under
//!   test, and leaves the part as it was — the box hollowed by a ball, cut
//!   through the ball's centre, stays exact, encloses half its matter, and
//!   is closed by a face on the plane holed where the ball was, of the
//!   square's area less the ball's great circle's —
//!   `a_box_read_from_step_cut_through_its_void_is_closed_by_a_face_holed_by_the_void`

use std::f64::consts::PI;

use glam::{DVec2, DVec3};
use larissa_solid::{Body, DrawnEdge, DrawnVertex, Element, step};

/// Six significant figures are the most the top bar reads a measure to
/// (`larissa_prefs::config::ALL_FIGURES`). A ten-millionth of a value is a
/// tenth of what its sixth figure weighs at the least, so a figure held within
/// it reads as its closed form does, whatever its first figure. A face summed
/// from the triangles it is drawn with falls short by far more.
const WITHIN_THE_LAST_FIGURE: f64 = 1e-7;

/// The top bar reads a length to the tenth of a micron at the most, four
/// decimals of a millimetre; a hundredth of that, in millimetres, leaves the
/// last of them as the closed form's. A distance taken to the points an edge
/// is drawn through misses by far more.
const WELL_UNDER_THE_LAST_DECIMAL: f64 = 1e-6;

const BOX_WITH_A_SPHERICAL_VOID: &str =
    include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step");

const BOX_WITH_A_HOLE: &str = include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step");

/// The block 40 by 30 by 20 FreeCAD bored through its height by a hole of
/// radius 6 about `(20, 15)`, read in millimetres.
fn the_box_with_a_hole() -> Body {
    step::read(BOX_WITH_A_HOLE, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a hole does not open: {unread:?}"))
}

/// The vertex a view lights at `point`.
fn vertex_at(body: &Body, point: DVec3) -> DrawnVertex {
    body.drawn_vertices()
        .into_iter()
        .find(|vertex| vertex.point.distance(point) <= 1e-6)
        .unwrap_or_else(|| panic!("no vertex of the body stands at {point}"))
}

/// The edge a view lights along the rim of the hole at `height`: the one
/// drawn wholly on the circle of radius 6 about the hole's axis there.
fn rim_at(body: &Body, height: f64) -> DrawnEdge {
    let on_the_rim = |point: &DVec3| {
        (point.z - height).abs() <= 1e-3
            && (point.truncate().distance(DVec2::new(20.0, 15.0)) - 6.0).abs() <= 1e-3
    };
    body.drawn_edges()
        .into_iter()
        .find(|edge| edge.points.iter().all(on_the_rim))
        .unwrap_or_else(|| panic!("no edge of the body is drawn along the hole's rim at {height}"))
}

/// The cube of side 40 FreeCAD hollowed by a ball of radius 10 about its
/// centre, `(20, 20, 20)`. The ball's face has no edge: it is the whole
/// sphere, whose area is 4πr², and the only face of the body that is not
/// flat.
#[test]
fn the_ball_of_a_void_read_from_step_has_the_area_of_a_sphere() {
    let body = step::read(BOX_WITH_A_SPHERICAL_VOID, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a spherical void does not open: {unread:?}"));
    let ball = body
        .ray_hit(DVec3::splat(20.0), DVec3::X)
        .expect("a ray from the void's centre meets the box");
    assert!(
        !body.is_flat(ball.face),
        "a ray from the void's centre meets the flat face {}, not the void's ball",
        ball.face
    );

    let area = body.area_of(ball.face);

    let sphere = 4.0 * PI * 10.0 * 10.0;
    assert!(
        area.is_some_and(|area| (area - sphere).abs() <= WITHIN_THE_LAST_FIGURE * sphere),
        "the void's ball reads an area of {area:?} mm², a sphere of radius 10 has {sphere} mm²"
    );
}

/// The corner of the box's top at the origin's side, `(0, 0, 20)`, stands 25
/// from the hole's axis, `(20, 15)`, in the top's plane; the top's rim is the
/// circle of radius 6 about it there, so its nearest point is the one facing
/// the corner, 25 - 6 = 19 away. The rim is read as a whole circle with no
/// vertex of its own, and the corner reads the same whichever is picked
/// first.
#[test]
fn a_corner_and_the_rim_of_a_hole_read_from_step_are_their_shortest_distance_apart() {
    let body = the_box_with_a_hole();
    let corner = Element::Vertex(vertex_at(&body, DVec3::new(0.0, 0.0, 20.0)).name);
    let rim = Element::Edge(rim_at(&body, 20.0).name);

    let (there, back) = (
        body.distance_between(&corner, &rim),
        body.distance_between(&rim, &corner),
    );

    let apart = |distance: Option<f64>| {
        distance.is_some_and(|distance| (distance - 19.0).abs() <= WELL_UNDER_THE_LAST_DECIMAL)
    };
    assert!(
        apart(there) && apart(back),
        "the corner reads {there:?} mm from the rim, the rim {back:?} mm from the corner; they \
         are 19 mm apart"
    );
}
