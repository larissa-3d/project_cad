//! A measure on every kind of face and edge a body read from a STEP holds,
//! each against a closed form or an integral worked out here: the area of a
//! cone, of a ring's quarter, of a flat face bounded by an ellipse and of an
//! elliptic wall; the length of a straight edge whose line is written through
//! another of its points, of a curve where two walls meet and of an ellipse;
//! and the shortest distance where a line's nearest point falls past an end,
//! where an arc starts away from where its circle does, and whichever of two
//! is picked first. The closed forms the first tests of #1197 held are in
//! `a_body_read_from_step_is_measured.rs`, and the parts both read in
//! `measuring/mod.rs`.
//!
//! Closes #1197 — the whole transcription is in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`; these are
//! the bullets the mutants campaign and the criteria checker found.
//! - found by the mutants campaign: a straight edge is as long as its corners
//!   are apart, its line written through a point before its first corner, so
//!   that the edge starts along its line away from where the line does —
//!   `a_straight_edge_whose_line_is_written_through_a_point_before_it_is_as_long_as_its_corners_are_apart`
//! - found by the mutants campaign: two straight edges whose lines come
//!   nearest inside one of them and past the end of the other are nearest at
//!   that end — `two_straight_edges_whose_lines_come_nearest_past_the_end_of_one_are_nearest_at_that_end`
//! - found by the mutants campaign: a vertex facing an arc that starts a
//!   quarter turn round its circle is nearest the arc's point facing it —
//!   `a_vertex_facing_an_arc_that_starts_a_quarter_turn_round_its_circle_is_nearest_the_point_facing_it`
//! - found by the criteria checker: the area of a cone, of a ring's quarter,
//!   of a flat face bounded by an ellipse and of an elliptic wall, pointed at
//!   as a user points, against its closed form —
//!   `a_cone_a_ring_s_quarter_an_elliptic_face_and_an_elliptic_wall_have_the_areas_of_their_closed_forms`
//! - found by the criteria checker: the length of a curve where two walls
//!   meet and of an ellipse, against the integral of the curve worked out here
//!   — `a_curve_where_two_walls_meet_and_an_ellipse_are_as_long_as_their_integrals`
//! - found by the mutants campaign: a vertex and a straight edge are nearest
//!   where the vertex falls square onto the edge, or at the edge's end when
//!   it falls past it, whichever is picked first —
//!   `a_vertex_and_a_straight_edge_are_nearest_square_onto_it_or_at_its_end`
//! - found by the mutants campaign: two edges read the same distance and swap
//!   their nearest points whichever is picked first — a line and a line, a
//!   circle and a line, two curves where walls meet —
//!   `two_edges_read_the_same_distance_and_swap_their_nearest_points_whichever_is_picked_first`
//! - found in review: the spacing of two holes read off their rims, the case
//!   the issue gives for measuring between edges: two rims in one plane, and
//!   in two parallel planes, are as far apart as their centres less their
//!   radii, the height between them aside, whichever is picked first —
//!   `two_rims_of_holes_are_as_far_apart_as_their_centres_less_their_radii_whichever_is_picked_first`
//! - from the issue's "What it does", the palette shows a face's perimeter
//!   beside its area: how far round a face runs, the edges of its loops, its
//!   holes' included, a seam it runs along twice left out, against the closed
//!   form of each kind of face; a whole ball, which has no edge, has none to
//!   read, and a mesh none either —
//!   `the_perimeter_of_a_face_is_the_length_of_the_edges_round_it_its_seams_left_out`
//! - found by the mutants campaign: a measure at a scale other than one — no
//!   test: no part a measure reads can have one. A STEP is read in
//!   millimetres whatever its unit, and opens at a scale of one; only an STL
//!   is given a unit when opened, and a mesh is not measured; a part of one's
//!   own, which may have a scale, is not measured without a sketch

mod measuring;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::{Body, Element, Loop, step, stl};

use measuring::{
    WITHIN_THE_LAST_FIGURE, a_slanted_block_with_a_hole, a_tetrahedron,
    a_tetrahedron_written_through, edge_through, reads, the_box_with_a_hole, vertex_at,
};

/// Reads a file of one solid.
fn read_solid(text: &str, millimetres_per_unit: f64) -> Result<Body, step::Unread> {
    step::read(text, millimetres_per_unit).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

/// Where two points read as one, for the ends of a shortest distance worked
/// out in closed form, and for the same figure read either way round.
const AS_ONE: f64 = 1e-9;

/// The body a STEP text opens as, in millimetres.
fn opened(text: &str, part: &str) -> Body {
    read_solid(text, 1.0).unwrap_or_else(|unread| panic!("{part} does not open: {unread:?}"))
}

/// The tetrahedron of corners `(0, 15, 0)`, `(40, 15, 0)`, `(10, 0, 20)` and
/// `(30, 30, 20)`, each line written through the point 7 before its edge's
/// first corner: each edge is as long as its two corners are apart.
#[test]
fn a_straight_edge_whose_line_is_written_through_a_point_before_it_is_as_long_as_its_corners_are_apart()
 {
    let corners = [
        DVec3::new(0.0, 15.0, 0.0),
        DVec3::new(40.0, 15.0, 0.0),
        DVec3::new(10.0, 0.0, 20.0),
        DVec3::new(30.0, 30.0, 20.0),
    ];
    let body = opened(
        &a_tetrahedron_written_through(corners, 7.0),
        "the tetrahedron written through points before its corners",
    );

    let misread: Vec<String> = (body.drawn_edges().into_iter())
        .filter_map(|edge| {
            let (start, end) = (*edge.points.first()?, *edge.points.last()?);
            let read = body.length_of(&edge.name);
            (!reads(read, start.distance(end)))
                .then(|| format!("{start} to {end} reads {read:?} mm long"))
        })
        .collect();
    assert!(
        body.drawn_edges().len() == 6 && misread.is_empty(),
        "of the tetrahedron's {} edges, {}",
        body.drawn_edges().len(),
        misread.join("; ")
    );
}

/// The tetrahedron of corners `(0, 0, 0)`, `(40, 0, 0)`, `(20, 5, 10)` and
/// `(20, 25, 10)`: the line of its edge along X and the line of its edge along
/// Y at 10 come nearest at `(20, 0, 0)` and `(20, 0, 10)`, 10 apart, inside
/// the first edge but 5 short of the second, which starts at `(20, 5, 10)`. The
/// two edges are nearest at that start and the point of the first beneath it,
/// √(5² + 10²) = 5√5 apart.
#[test]
fn two_straight_edges_whose_lines_come_nearest_past_the_end_of_one_are_nearest_at_that_end() {
    let body = opened(
        &a_tetrahedron([
            DVec3::ZERO,
            DVec3::new(40.0, 0.0, 0.0),
            DVec3::new(20.0, 5.0, 10.0),
            DVec3::new(20.0, 25.0, 10.0),
        ]),
        "the tetrahedron",
    );
    let along_x = Element::Edge(edge_through(&body, DVec3::new(30.0, 0.0, 0.0)).name);
    let along_y = Element::Edge(edge_through(&body, DVec3::new(20.0, 15.0, 10.0)).name);

    let read = body.distance_between(&along_x, &along_y);
    let ends = body.nearest_points_between(&along_x, &along_y);

    let (under, start) = (DVec3::new(20.0, 0.0, 0.0), DVec3::new(20.0, 5.0, 10.0));
    assert!(
        reads(read, 5.0 * 5f64.sqrt())
            && ends.is_some_and(|(one, other)| {
                one.distance(under) <= AS_ONE && other.distance(start) <= AS_ONE
            }),
        "the two edges read {read:?} mm apart, nearest at {ends:?}, not 5√5 at ({under}, {start})"
    );
}

/// A block standing from 0 to 20 on the outline `(0, 0)`, `(40, 0)`,
/// `(40, 30)`, `(30, 30)`, `(20, 20)`, `(0, 20)`, bitten between `(30, 30)` and
/// `(20, 20)` by the quarter of the circle of radius 10 about `(20, 30)` that
/// runs from its point at 0 back to its point at -90°: built by the kernel,
/// written to a STEP by Larissa and read back.
fn a_block_bitten_by_a_quarter_circle() -> Body {
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let outline = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(40.0, 0.0),
            DVec2::new(40.0, 30.0),
            DVec2::new(30.0, 30.0),
            DVec2::new(20.0, 20.0),
            DVec2::new(0.0, 20.0),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::new(20.0, 30.0),
                turn: -FRAC_PI_2,
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let built = Body::default()
        .tool_raised(&profile, ground, DVec3::Z * 20.0)
        .and_then(|tool| Body::default().union(&tool))
        .expect("the exact kernel raises the bitten block");
    let written = step::of(&built, 1.0).expect("an exact body is written");
    opened(&written, "the bitten block Larissa wrote")
}

/// The bitten block's corner `(40, 0, 20)` stands √(20² + 30²) = √1300 from
/// the bite's centre, `(20, 30)`, in the direction of -56° round from +X, inside
/// the quarter the bite runs over, from -90° to 0: its nearest point of the
/// bite's top arc faces it, `(20, 30) + 10·(20, -30)/√1300`, √1300 - 10 away;
/// whichever is picked first. The ends of the arc stand √800 and √1000 from
/// the corner.
#[test]
fn a_vertex_facing_an_arc_that_starts_a_quarter_turn_round_its_circle_is_nearest_the_point_facing_it()
 {
    let body = a_block_bitten_by_a_quarter_circle();
    let corner_point = DVec3::new(40.0, 0.0, 20.0);
    let centre = DVec3::new(20.0, 30.0, 20.0);
    let corner = Element::Vertex(vertex_at(&body, corner_point).name);
    let bite = Element::Edge(
        edge_through(
            &body,
            centre + DVec3::new(1.0, -1.0, 0.0).normalize() * 10.0,
        )
        .name,
    );

    let (there, back) = (
        body.distance_between(&corner, &bite),
        body.distance_between(&bite, &corner),
    );
    let ends = body.nearest_points_between(&corner, &bite);

    let facing = centre + (corner_point - centre).normalize() * 10.0;
    assert!(
        reads(there, 1300f64.sqrt() - 10.0)
            && reads(back, 1300f64.sqrt() - 10.0)
            && ends.is_some_and(|(_, on_the_bite)| on_the_bite.distance(facing) <= AS_ONE),
        "the corner and the bite read {there:?} and {back:?} mm apart, nearest at {ends:?}, not \
         √1300 - 10 at {facing}"
    );
}

/// The perimeter of the ellipse of half-axes `a` and `b`, by the Gauss-Kummer
/// series `π (a + b) Σ C(1/2, n)² hⁿ`, `h = ((a - b)/(a + b))²`, summed until
/// its terms no longer count.
fn the_round_of_an_ellipse(a: f64, b: f64) -> f64 {
    let h = ((a - b) / (a + b)).powi(2);
    let (mut sum, mut coefficient, mut power) = (0.0, 1.0, 1.0);
    for n in 0..60 {
        if n > 0 {
            coefficient *= (0.5 - f64::from(n - 1)) / f64::from(n);
            power *= h;
        }
        sum += coefficient * coefficient * power;
    }
    PI * (a + b) * sum
}

/// An elliptic post of half-axes 15 along X and 8 along Y, standing from 0 to
/// 10: built by the kernel, written to a STEP by Larissa — its wall as an
/// ellipse raised — and read back.
fn an_elliptic_post() -> Body {
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let profile = Profile {
        exact: Some((
            Contour {
                corners: vec![DVec2::new(15.0, 0.0)],
                runs: vec![Run::Oval {
                    center: DVec2::ZERO,
                    first: DVec2::new(15.0, 0.0),
                    second: 8.0,
                    turn: TAU,
                }],
            },
            Vec::new(),
        )),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let built = Body::default()
        .tool_raised(&profile, ground, DVec3::Z * 10.0)
        .and_then(|tool| Body::default().union(&tool))
        .expect("the exact kernel raises the elliptic post");
    let written = step::of(&built, 1.0).expect("an exact body is written");
    opened(&written, "the elliptic post Larissa wrote")
}

/// Each face pointed at as a user points, by the ray from far off along a
/// line meeting it first:
///
/// - the turned shaft FreeCAD exported with a cone from radius 20 at 10 to
///   radius 12 at 18, met at 14: `π (20 + 12) √(8² + 8²)`;
/// - the cone to a point FreeCAD exported, radius 10 on the ground, its apex
///   at 25, met at 10: `π·10·√(10² + 25²)`;
/// - the turned shaft FreeCAD exported with a rounded shoulder, a quarter of a
///   ring of tube radius 6 about the circle of radius 14 at 10, from radius 20
///   out to radius 14 up, met at 10 + 6 sin 45°: `∫₀^{π/2} 2π (14 + 6 cos θ)·6
///   dθ = 12π (7π + 6)`;
/// - the shaft FreeCAD cut at a slant, its top the plane `z = 25 + y tan 30°`
///   over the circle of radius 10, an ellipse of half-axes 10 and
///   10 / cos 30°, met from above: `π·10·10 / cos 30°`;
/// - the elliptic post, its wall the ellipse of half-axes 15 and 8 raised 10,
///   met from the side: the ellipse's round, by its Gauss-Kummer series, times
///   10; and its top, met from above: `π·15·8`.
#[test]
fn a_cone_a_ring_s_quarter_an_elliptic_face_and_an_elliptic_wall_have_the_areas_of_their_closed_forms()
 {
    let shaft_with_a_cone = opened(
        include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step"),
        "the turned shaft with a cone",
    );
    let cone_to_a_point = opened(
        include_str!("fixtures/a_cone_to_a_point_exported_by_freecad.step"),
        "the cone to a point",
    );
    let shoulder = opened(
        include_str!("fixtures/a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step"),
        "the turned shaft with a rounded shoulder",
    );
    let slant = opened(
        include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step"),
        "the shaft cut at a slant",
    );
    let post = an_elliptic_post();
    let from_the_side = |z: f64| (DVec3::new(100.0, 0.0, z), DVec3::NEG_X);
    let from_above = (DVec3::new(0.0, 0.0, 100.0), DVec3::NEG_Z);
    let faces = [
        (
            "the shaft's cone",
            &shaft_with_a_cone,
            from_the_side(14.0),
            PI * 32.0 * (128f64).sqrt(),
        ),
        (
            "the cone to a point's wall",
            &cone_to_a_point,
            from_the_side(10.0),
            PI * 10.0 * 725f64.sqrt(),
        ),
        (
            "the shoulder's ring",
            &shoulder,
            from_the_side(10.0 + 6.0 / 2f64.sqrt()),
            12.0 * PI * (7.0 * PI + 6.0),
        ),
        (
            "the slant's top",
            &slant,
            from_above,
            PI * 100.0 / 30f64.to_radians().cos(),
        ),
        (
            "the post's wall",
            &post,
            from_the_side(5.0),
            the_round_of_an_ellipse(15.0, 8.0) * 10.0,
        ),
        ("the post's top", &post, from_above, PI * 15.0 * 8.0),
    ];

    let misread: Vec<String> = (faces.iter())
        .filter_map(|(face, body, (origin, direction), area)| {
            let met = body.ray_hit(*origin, *direction);
            let read = met.and_then(|met| body.area_of(met.face));
            let right =
                read.is_some_and(|read| (read - area).abs() <= WITHIN_THE_LAST_FIGURE * area);
            (!right).then(|| format!("{face} reads {read:?} mm², not {area} mm²"))
        })
        .collect();
    assert!(misread.is_empty(), "{}", misread.join("; "));
}

/// The length of a curve `point(t)`, `t` from 0 to 2π, by Simpson's rule over
/// enough panels that a smooth closed curve's integral reads to the rounding
/// of its figures.
fn the_length_of(point: impl Fn(f64) -> DVec3) -> f64 {
    const PANELS: usize = 4000;
    let step = TAU / PANELS as f64;
    let speed = |t: f64| (point(t + 1e-6) - point(t - 1e-6)).length() / 2e-6;
    let inner: f64 = (1..PANELS)
        .map(|panel| {
            let weight = if panel % 2 == 1 { 4.0 } else { 2.0 };
            weight * speed(panel as f64 * step)
        })
        .sum();
    (speed(0.0) + inner + speed(TAU)) * step / 3.0
}

/// The shaft FreeCAD drilled from the side, radius 10 about Z, by a hole of
/// radius 4 along X about `y = 0, z = 20`: where the walls meet, either side
/// of the axis, the curve `(±√(100 - 16 cos² t), 4 cos t, 20 + 4 sin t)`. The
/// far side's is one edge; the near side's two, parted where the shaft's seam
/// crosses it; either side runs the curve's whole length, its integral worked
/// out here. The shaft FreeCAD cut at a slant has an ellipse for its top's
/// rim, of half-axes 10 and 10 / cos 30°, as long as its Gauss-Kummer series.
#[test]
fn a_curve_where_two_walls_meet_and_an_ellipse_are_as_long_as_their_integrals() {
    let drilled = opened(
        include_str!("fixtures/a_shaft_drilled_from_the_side_exported_by_freecad.step"),
        "the shaft drilled from the side",
    );
    let slant = opened(
        include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step"),
        "the shaft cut at a slant",
    );
    let meet = the_length_of(|t| {
        DVec3::new(
            (100.0 - 16.0 * t.cos().powi(2)).sqrt(),
            4.0 * t.cos(),
            20.0 + 4.0 * t.sin(),
        )
    });
    let on_the_side = |sign: f64| -> f64 {
        let edges = drilled.drawn_edges();
        let side: Vec<_> = (edges.iter())
            .filter(|edge| {
                edge.points
                    .iter()
                    .all(|point| point.x * sign > 0.0 && point.z > 10.0 && point.z < 30.0)
            })
            .collect();
        side.iter()
            .map(|edge| drilled.length_of(&edge.name).unwrap_or(f64::NAN))
            .sum()
    };
    let rim = slant
        .drawn_edges()
        .into_iter()
        .find(|edge| edge.points.iter().any(|point| point.z > 25.0))
        .expect("the slant's top has a rim");
    let ellipse = the_round_of_an_ellipse(10.0, 10.0 / 30f64.to_radians().cos());

    let (far, near, rim) = (
        on_the_side(-1.0),
        on_the_side(1.0),
        slant.length_of(&rim.name),
    );
    assert!(
        reads(Some(far), meet) && reads(Some(near), meet) && reads(rim, ellipse),
        "the meet reads {far} mm on the far side and {near} mm on the near one, not {meet} mm; \
         the slant's rim reads {rim:?} mm, not {ellipse} mm"
    );
}

/// The slanted block's top edge from `(0, 0, 20)` to `(40, 10, 20)`, along
/// `(4, 1)`, and two of its top corners: `(0, 30, 20)` falls square onto the
/// edge at `30/17·(4, 1)`, inside it, |4·30 - 1·0| / √17 = 120/√17 away;
/// `(40, 30, 20)` would fall square onto its line 190/√17 along, past its end
/// at √1700, so it is nearest that end, `(40, 10, 20)`, 20 away, where the line
/// passes 80/√17. Each pair whichever is picked first.
#[test]
fn a_vertex_and_a_straight_edge_are_nearest_square_onto_it_or_at_its_end() {
    let body = a_slanted_block_with_a_hole();
    let edge = Element::Edge(edge_through(&body, DVec3::new(20.0, 5.0, 20.0)).name);
    let cases = [
        (
            "square onto the edge",
            DVec3::new(0.0, 30.0, 20.0),
            DVec3::new(120.0 / 17.0, 30.0 / 17.0, 20.0),
            120.0 / 17f64.sqrt(),
        ),
        (
            "past its end",
            DVec3::new(40.0, 30.0, 20.0),
            DVec3::new(40.0, 10.0, 20.0),
            20.0,
        ),
    ];

    let misread: Vec<String> = (cases.iter())
        .filter_map(|(case, corner, on_the_edge, apart)| {
            let vertex = Element::Vertex(vertex_at(&body, *corner).name);
            let (there, back) = (
                body.distance_between(&vertex, &edge),
                body.distance_between(&edge, &vertex),
            );
            let ends = body.nearest_points_between(&vertex, &edge);
            let right = reads(there, *apart)
                && reads(back, *apart)
                && ends.is_some_and(|(at_the_corner, on)| {
                    at_the_corner.distance(*corner) <= AS_ONE && on.distance(*on_the_edge) <= AS_ONE
                });
            (!right).then(|| {
                format!(
                    "{case}: {corner} reads {there:?} and {back:?} mm from the edge, nearest at \
                     {ends:?}, not {apart} at {on_the_edge}"
                )
            })
        })
        .collect();
    assert!(misread.is_empty(), "{}", misread.join("; "));
}

/// Three pairs of edges, each read one way and the other: the same figure to
/// the rounding of the last digits, and the same two nearest points, swapped.
/// A line and a line, the tetrahedron's skew edges; a circle and a line, the
/// slanted block's rim and its slanting edge; two curves where walls meet,
/// either side of the shaft FreeCAD drilled beside its axis.
#[test]
fn two_edges_read_the_same_distance_and_swap_their_nearest_points_whichever_is_picked_first() {
    let tetrahedron = opened(
        &a_tetrahedron([
            DVec3::new(0.0, 15.0, 0.0),
            DVec3::new(40.0, 15.0, 0.0),
            DVec3::new(10.0, 0.0, 20.0),
            DVec3::new(30.0, 30.0, 20.0),
        ]),
        "the tetrahedron",
    );
    let slanted = a_slanted_block_with_a_hole();
    let drilled = opened(
        include_str!("fixtures/a_shaft_drilled_beside_its_axis_exported_by_freecad.step"),
        "the shaft drilled beside its axis",
    );
    let edge = |body: &Body, point: DVec3| Element::Edge(edge_through(body, point).name);
    let meet = 51f64.sqrt();
    let pairs = [
        (
            "the skew edges",
            &tetrahedron,
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 0.0)),
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 20.0)),
        ),
        (
            "the rim and the slanting edge",
            &slanted,
            edge(&slanted, DVec3::new(26.0, 18.0, 20.0)),
            edge(&slanted, DVec3::new(20.0, 5.0, 20.0)),
        ),
        (
            "the two meets",
            &drilled,
            edge(&drilled, DVec3::new(meet, 7.0, 20.0)),
            edge(&drilled, DVec3::new(-meet, 7.0, 20.0)),
        ),
    ];

    let uneven: Vec<String> = (pairs.iter())
        .filter_map(|(pair, body, one, other)| {
            let (there, back) = (
                body.distance_between(one, other),
                body.distance_between(other, one),
            );
            let (ends, swapped) = (
                body.nearest_points_between(one, other),
                body.nearest_points_between(other, one),
            );
            let same = there
                .zip(back)
                .is_some_and(|(there, back)| (there - back).abs() <= 1e-12)
                && ends.zip(swapped).is_some_and(|((a, b), (c, d))| {
                    a.distance(d) <= 1e-12 && b.distance(c) <= 1e-12
                });
            (!same).then(|| {
                format!("{pair} read {there:?} and {back:?}, nearest at {ends:?} and {swapped:?}")
            })
        })
        .collect();
    assert!(uneven.is_empty(), "{}", uneven.join("; "));
}

/// A plate 60 by 30 by 10, bored through by a hole of radius 5 about
/// `(15, 15)` and one of radius 8 about `(42, 15)`: built by the kernel,
/// written to a STEP by Larissa and read back.
fn a_plate_with_two_holes() -> Body {
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let raised = |outline: Contour, frame: Frame, height: f64| {
        let profile = Profile {
            exact: Some((outline, Vec::new())),
            sampled: Loop::straight(&[]),
            sampled_holes: Vec::new(),
            triangles: &[],
        };
        Body::default()
            .tool_raised(&profile, frame, frame.normal() * height)
            .expect("the exact kernel raises it")
    };
    let disc = |center: DVec2, radius: f64| Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    let below = Frame {
        origin: DVec3::NEG_Z,
        ..ground
    };
    let built = Body::default()
        .union(&raised(
            Contour::rectangle(DVec2::ZERO, DVec2::new(60.0, 30.0)),
            ground,
            10.0,
        ))
        .and_then(|plate| plate.difference(&raised(disc(DVec2::new(15.0, 15.0), 5.0), below, 12.0)))
        .and_then(|plate| plate.difference(&raised(disc(DVec2::new(42.0, 15.0), 8.0), below, 12.0)))
        .expect("the exact kernel bores the plate twice");
    let written = step::of(&built, 1.0).expect("an exact body is written");
    opened(&written, "the plate with two holes Larissa wrote")
}

/// The spacing of two holes, as a user reads it off their rims. On the plate
/// with two holes, 27 apart, of radii 5 and 8: the two top rims, in one
/// plane, are 27 - 5 - 8 = 14 apart, nearest at `(20, 15, 10)` and
/// `(34, 15, 10)`, where the line of the centres crosses them; the first's top
/// rim and the second's bottom one, 10 lower, are √(14² + 10²) apart, at
/// `(20, 15, 10)` and `(34, 15, 0)`. Each pair reads the same figure either way
/// round, its nearest points swapped.
#[test]
fn two_rims_of_holes_are_as_far_apart_as_their_centres_less_their_radii_whichever_is_picked_first()
{
    let plate = a_plate_with_two_holes();
    let rim = |point: DVec3| Element::Edge(edge_through(&plate, point).name);
    let (first, second) = (DVec3::new(20.0, 15.0, 10.0), DVec3::new(34.0, 15.0, 10.0));
    let under = DVec3::new(34.0, 15.0, 0.0);
    let pairs = [
        (
            "the two top rims",
            rim(first),
            rim(second),
            (first, second),
            14.0,
        ),
        (
            "a top rim and a bottom one",
            rim(first),
            rim(under),
            (first, under),
            296f64.sqrt(),
        ),
    ];

    let misread: Vec<String> = (pairs.iter())
        .filter_map(|(pair, one, other, (near, far), apart)| {
            let (there, back) = (
                plate.distance_between(one, other),
                plate.distance_between(other, one),
            );
            let (ends, swapped) = (
                plate.nearest_points_between(one, other),
                plate.nearest_points_between(other, one),
            );
            let right = reads(there, *apart)
                && reads(back, *apart)
                && ends.is_some_and(|(a, b)| a.distance(*near) <= 1e-6 && b.distance(*far) <= 1e-6)
                && swapped
                    .is_some_and(|(a, b)| a.distance(*far) <= 1e-6 && b.distance(*near) <= 1e-6);
            (!right).then(|| {
                format!(
                    "{pair} read {there:?} and {back:?}, nearest at {ends:?} and {swapped:?}, not \
                     {apart} at ({near}, {far})"
                )
            })
        })
        .collect();
    assert!(misread.is_empty(), "{}", misread.join("; "));
}

/// How far round each face runs, the face pointed at as a user points, by the
/// ray from far off along a line meeting it first, against its closed form:
///
/// - the top of the box FreeCAD bored: its four sides, 2·(40 + 30), and the
///   hole's rim, 2π·6;
/// - the wall of its hole, met from inside the hole: its two rims, 2·2π·6, and
///   not the seam it runs along twice, from one rim to the other;
/// - the cone to a point's wall: its base's rim, 2π·10, its apex ending no
///   edge;
/// - the turned shaft's cone: its two rims, 2π·20 and 2π·12;
/// - the shoulder's quarter ring: its two rims, 2π·20 and 2π·14;
/// - the slanted shaft's top: its ellipse, of half-axes 10 and 10 / cos 30°,
///   by its Gauss-Kummer series.
///
/// The ball of the box FreeCAD hollowed, a face with no edge, has no perimeter
/// to read — the interface shows « — » for it rather than 0, which would read
/// as a face of nothing; and a mesh, which has no face, gives none.
#[test]
fn the_perimeter_of_a_face_is_the_length_of_the_edges_round_it_its_seams_left_out() {
    let bored = the_box_with_a_hole();
    let cone_to_a_point = opened(
        include_str!("fixtures/a_cone_to_a_point_exported_by_freecad.step"),
        "the cone to a point",
    );
    let shaft_with_a_cone = opened(
        include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step"),
        "the turned shaft with a cone",
    );
    let shoulder = opened(
        include_str!("fixtures/a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step"),
        "the turned shaft with a rounded shoulder",
    );
    let slant = opened(
        include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step"),
        "the shaft cut at a slant",
    );
    let from_the_side = |z: f64| (DVec3::new(100.0, 0.0, z), DVec3::NEG_X);
    let faces = [
        (
            "the bored box's top",
            &bored,
            (DVec3::new(10.0, 5.0, 100.0), DVec3::NEG_Z),
            2.0 * (40.0 + 30.0) + TAU * 6.0,
        ),
        (
            "the wall of its hole",
            &bored,
            (DVec3::new(20.0, 15.0, 10.0), DVec3::X),
            2.0 * TAU * 6.0,
        ),
        (
            "the cone to a point's wall",
            &cone_to_a_point,
            from_the_side(10.0),
            TAU * 10.0,
        ),
        (
            "the shaft's cone",
            &shaft_with_a_cone,
            from_the_side(14.0),
            TAU * (20.0 + 12.0),
        ),
        (
            "the shoulder's ring",
            &shoulder,
            from_the_side(10.0 + 6.0 / 2f64.sqrt()),
            TAU * (20.0 + 14.0),
        ),
        (
            "the slant's top",
            &slant,
            (DVec3::new(0.0, 0.0, 100.0), DVec3::NEG_Z),
            the_round_of_an_ellipse(10.0, 10.0 / 30f64.to_radians().cos()),
        ),
    ];

    let mut misread: Vec<String> = (faces.iter())
        .filter_map(|(face, body, (origin, direction), around)| {
            let met = body.ray_hit(*origin, *direction);
            let read = met.and_then(|met| body.perimeter_of(met.face));
            let right =
                read.is_some_and(|read| (read - around).abs() <= WITHIN_THE_LAST_FIGURE * around);
            (!right).then(|| format!("{face} runs {read:?} mm round, not {around} mm"))
        })
        .collect();
    let hollow = opened(
        include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step"),
        "the box with a spherical void",
    );
    let ball = hollow
        .ray_hit(DVec3::splat(20.0), DVec3::X)
        .map(|met| hollow.perimeter_of(met.face));
    if ball != Some(None) {
        misread.push(format!(
            "the void's ball, met as {ball:?}, reads a perimeter"
        ));
    }
    let mesh = stl::read(
        &stl::of(&bored, 0.02, 1.0).expect("the box is covered by triangles"),
        1.0,
    )
    .expect("the box's STL reads back");
    let on_the_mesh: Vec<Option<f64>> = (0..bored.faces_end())
        .map(|face| mesh.perimeter_of(face))
        .filter(Option::is_some)
        .collect();
    if !on_the_mesh.is_empty() {
        misread.push(format!("the mesh reads perimeters {on_the_mesh:?}"));
    }
    assert!(misread.is_empty(), "{}", misread.join("; "));
}
