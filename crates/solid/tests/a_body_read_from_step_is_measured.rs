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
//! where they come from and what each part is. Two parts are added here, for
//! pairs of edges no fixture holds: a tetrahedron written by hand in the style
//! of the STEP Larissa writes, whose two skew edges are nearest inside both;
//! and a block with a slanting side and a hole, built by the kernel and
//! written by Larissa, whose rim is nearest the slanting edge between two of
//! the points the rim is drawn through. In the fixtures' own pairs below, the
//! nearest points are points the edges are drawn through, which a distance
//! read off the drawing would find as well.
//!
//! Closes #1197 — the whole transcription is in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`; these are
//! the kernel's bullets.
//! - With « Mesurer » (Sketch tab or Extrusion tab) on an imported STEP body, a
//!   vertex, an edge or a face lights up under the pointer; pointing at a face
//!   writes its area in the view; pointing at two vertices or edges writes the
//!   shortest distance between them, with a line between the two nearest
//!   points; under test, on a body with a curved face and a void; the palette
//!   lists them — the line's two ends are the kernel's: for a corner and the
//!   rim of a hole, the corner and the rim's point facing it, either way round;
//!   for the rim and a straight edge beside it, the two points facing each
//!   other; for two corners, themselves; for two skew edges, their middles —
//!   `the_nearest_points_of_two_vertices_or_edges_are_the_ends_of_their_shortest_distance`;
//!   the ball of the void of the box FreeCAD hollowed, a curved face with no edge,
//!   has the area of a sphere of its radius —
//!   `the_ball_of_a_void_read_from_step_has_the_area_of_a_sphere`; two
//!   corners of the box FreeCAD bored are the length of its diagonal apart —
//!   `two_corners_of_a_box_read_from_step_are_its_diagonal_apart`; a corner
//!   of it and the rim of its hole, a whole circle, are as far apart as the
//!   corner stands from the hole's axis less the radius, whichever is picked
//!   first —
//!   `a_corner_and_the_rim_of_a_hole_read_from_step_are_their_shortest_distance_apart`;
//!   two edges are as far apart as their nearest points, inside both edges:
//!   the rim and a straight edge of the box beside it, a rim and a slanting
//!   edge nearest it between two of the rim's drawn points, two skew edges of
//!   a tetrahedron, and the two curves where the walls of a shaft drilled
//!   beside its axis meet —
//!   `two_edges_read_from_step_are_their_shortest_distance_apart`
//! - from the issue's "What it does", an edge picked alone reads its length:
//!   the rim of the hole is a circle's round, a straight edge its two
//!   vertices' distance, and a rounded edge's arc a quarter of its circle —
//!   `an_edge_read_from_step_has_the_length_of_its_curve`
//! - On an imported STL, « Mesurer » writes nothing and says a mesh has no
//!   faces — a mesh lights no vertex and no edge, and gives no face an area,
//!   no edge a length and no two places a distance, rather than one read off
//!   its triangles, where the exact part it was written from reads them —
//!   `a_mesh_read_from_stl_gives_no_face_an_area_and_no_edge_a_length`
//! - The section view cuts an imported STEP body through its void, under
//!   test, and leaves the part as it was — the box hollowed by a ball, cut
//!   through the ball's centre, stays exact, encloses half its matter, and
//!   is closed by a face on the plane holed where the ball was, of the
//!   square's area less the ball's great circle's, through which a ray meets
//!   the bottom of the void —
//!   `a_box_read_from_step_cut_through_its_void_is_closed_by_a_face_holed_by_the_void`
//! - found in review: two edges nearest each other just before the seam of
//!   a circle, less than half a sample short of where it ends, read their
//!   shortest distance, the search not closing in on the seam —
//!   `an_edge_nearest_another_just_before_its_seam_reads_their_shortest_distance`
//! - found in review: a ball's poles were offered as vertices where nothing
//!   is drawn. A vertex is offered where an edge ends, or where the surface
//!   comes to a point, a cone's apex, which a measure may well start from,
//!   though no edge ends there; never at a pole of a smooth surface —
//!   `the_vertices_offered_are_where_edges_end_or_a_cone_comes_to_a_point_never_a_ball_s_poles`

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::{Body, DrawnEdge, DrawnVertex, Element, Loop, step, stl};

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

/// The shortest distance from `point` to the points an edge is drawn through,
/// joined by straight runs.
fn drawn_distance(edge: &DrawnEdge, point: DVec3) -> f64 {
    edge.points
        .windows(2)
        .map(|run| {
            let (from, along) = (run[0], run[1] - run[0]);
            let share = ((point - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            point.distance(from + along * share)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The edge a view lights under a cursor resting on `point`: the one drawn
/// nearest it, within a drawing's tolerance.
fn edge_through(body: &Body, point: DVec3) -> DrawnEdge {
    body.drawn_edges()
        .into_iter()
        .filter(|edge| drawn_distance(edge, point) <= 1e-2)
        .min_by(|one, other| drawn_distance(one, point).total_cmp(&drawn_distance(other, point)))
        .unwrap_or_else(|| panic!("no edge of the body is drawn through {point}"))
}

/// Whether `measured` is `expected` to well under the last decimal the top
/// bar reads.
fn reads(measured: Option<f64>, expected: f64) -> bool {
    measured.is_some_and(|measured| (measured - expected).abs() <= WELL_UNDER_THE_LAST_DECIMAL)
}

/// The two opposite corners of the box with a hole, `(0, 0, 0)` and
/// `(40, 30, 20)`, are its diagonal apart, √(40² + 30² + 20²), whichever is
/// picked first.
#[test]
fn two_corners_of_a_box_read_from_step_are_its_diagonal_apart() {
    let body = the_box_with_a_hole();
    let (low, high) = (
        Element::Vertex(vertex_at(&body, DVec3::ZERO).name),
        Element::Vertex(vertex_at(&body, DVec3::new(40.0, 30.0, 20.0)).name),
    );

    let (there, back) = (
        body.distance_between(&low, &high),
        body.distance_between(&high, &low),
    );

    let diagonal = (40.0f64 * 40.0 + 30.0 * 30.0 + 20.0 * 20.0).sqrt();
    assert!(
        reads(there, diagonal) && reads(back, diagonal),
        "the corners read {there:?} mm apart one way and {back:?} mm the other; the diagonal is \
         {diagonal} mm"
    );
}

/// A block standing from 0 to 20 on the outline `(0, 0)`, `(40, 10)`,
/// `(40, 30)`, `(0, 30)`, its front side slanting, bored through by a hole of
/// radius 6 about `(20, 18)`: built by the kernel, written to a STEP by
/// Larissa and read back.
fn a_slanted_block_with_a_hole() -> Body {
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
    let outline = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(40.0, 10.0),
            DVec2::new(40.0, 30.0),
            DVec2::new(0.0, 30.0),
        ],
        runs: vec![Run::Straight; 4],
    };
    let hole = Contour {
        corners: vec![DVec2::new(26.0, 18.0)],
        runs: vec![Run::Round {
            center: DVec2::new(20.0, 18.0),
            turn: TAU,
        }],
    };
    let below = Frame {
        origin: DVec3::NEG_Z,
        ..ground
    };
    let built = Body::default()
        .union(&raised(outline, ground, 20.0))
        .and_then(|block| block.difference(&raised(hole, below, 22.0)))
        .expect("the exact kernel bores the slanted block");
    let written = step::of(&built, 1.0).expect("an exact body is written");
    step::read(&written, 1.0).unwrap_or_else(|unread| {
        panic!("the slanted block Larissa wrote does not open: {unread:?}")
    })
}

/// A tetrahedron written by hand, as Larissa writes a STEP: four flat faces,
/// each facing away from the corner it does not hold, and six straight edges,
/// in millimetres.
fn a_tetrahedron(corners: [DVec3; 4]) -> String {
    fn add(lines: &mut Vec<String>, line: String) -> usize {
        lines.push(line);
        lines.len()
    }
    fn listed(numbers: &[usize]) -> String {
        let listed: Vec<String> = numbers.iter().map(|number| format!("#{number}")).collect();
        listed.join(",")
    }
    let number = |value: f64| format!("{value:.15}");
    let point = |at: DVec3| {
        format!(
            "CARTESIAN_POINT('',({},{},{}))",
            number(at.x),
            number(at.y),
            number(at.z)
        )
    };
    let direction = |along: DVec3| {
        let along = along.normalize();
        format!(
            "DIRECTION('',({},{},{}))",
            number(along.x),
            number(along.y),
            number(along.z)
        )
    };
    let mut lines = Vec::new();
    let vertices: Vec<usize> = corners
        .iter()
        .map(|&corner| {
            let at = add(&mut lines, point(corner));
            add(&mut lines, format!("VERTEX_POINT('',#{at})"))
        })
        .collect();
    let mut edges = std::collections::BTreeMap::new();
    for from in 0..4 {
        for to in from + 1..4 {
            let at = add(&mut lines, point(corners[from]));
            let along = add(&mut lines, direction(corners[to] - corners[from]));
            let vector = add(&mut lines, format!("VECTOR('',#{along},1.)"));
            let line = add(&mut lines, format!("LINE('',#{at},#{vector})"));
            let (start, end) = (vertices[from], vertices[to]);
            let edge = add(
                &mut lines,
                format!("EDGE_CURVE('',#{start},#{end},#{line},.T.)"),
            );
            edges.insert((from, to), edge);
        }
    }
    let faces: Vec<usize> = (0..4)
        .map(|opposite| {
            let mut held: Vec<usize> = (0..4).filter(|&corner| corner != opposite).collect();
            let normal = |held: &[usize]| {
                (corners[held[1]] - corners[held[0]]).cross(corners[held[2]] - corners[held[0]])
            };
            if normal(&held).dot(corners[opposite] - corners[held[0]]) > 0.0 {
                held.swap(1, 2);
            }
            let used: Vec<usize> = (0..3)
                .map(|side| {
                    let (from, to) = (held[side], held[(side + 1) % 3]);
                    let (edge, along) = match edges.get(&(from, to)) {
                        Some(&edge) => (edge, ".T."),
                        None => (edges[&(to, from)], ".F."),
                    };
                    add(&mut lines, format!("ORIENTED_EDGE('',*,*,#{edge},{along})"))
                })
                .collect();
            let bound_loop = add(&mut lines, format!("EDGE_LOOP('',({}))", listed(&used)));
            let bound = add(&mut lines, format!("FACE_BOUND('',#{bound_loop},.T.)"));
            let at = add(&mut lines, point(corners[held[0]]));
            let axis = add(&mut lines, direction(normal(&held)));
            let across = add(&mut lines, direction(corners[held[1]] - corners[held[0]]));
            let placement = add(
                &mut lines,
                format!("AXIS2_PLACEMENT_3D('',#{at},#{axis},#{across})"),
            );
            let plane = add(&mut lines, format!("PLANE('',#{placement})"));
            add(
                &mut lines,
                format!("ADVANCED_FACE('',(#{bound}),#{plane},.T.)"),
            )
        })
        .collect();
    let shell = add(&mut lines, format!("CLOSED_SHELL('',({}))", listed(&faces)));
    let solid = add(&mut lines, format!("MANIFOLD_SOLID_BREP('',#{shell})"));
    let length = add(
        &mut lines,
        "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".to_owned(),
    );
    let angle = add(
        &mut lines,
        "(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".to_owned(),
    );
    let solid_angle = add(
        &mut lines,
        "(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())".to_owned(),
    );
    let uncertainty = add(
        &mut lines,
        format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-7),#{length},\
             'distance_accuracy_value','')"
        ),
    );
    let context = add(
        &mut lines,
        format!(
            "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty}))\
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle},#{solid_angle}))\
             REPRESENTATION_CONTEXT('',''))"
        ),
    );
    add(
        &mut lines,
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{context})"),
    );
    let data: String = (lines.iter().enumerate())
        .map(|(rank, line)| format!("#{}={line};\n", rank + 1))
        .collect();
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n{data}\
         ENDSEC;\nEND-ISO-10303-21;\n"
    )
}

/// Four pairs of edges, each read against its closed form, the nearest
/// points inside both edges of every pair so that no vertex stands in for
/// either:
///
/// - the box with a hole: the top's rim, the circle of radius 6 about
///   `(20, 15)` at 20, and the top's edge along `y = 0`, which stands 15 from
///   the hole's axis, are 15 - 6 = 9 apart, from `(20, 9, 20)` to
///   `(20, 0, 20)`;
/// - the slanted block Larissa wrote: the top's rim, the circle of radius 6
///   about `(20, 18)` at 20, and the top's slanting edge from `(0, 0)` to
///   `(40, 10)`, along `(4, 1)`, which stands |4·18 - 1·20| / √17 = 52/√17
///   from the hole's axis, are 52/√17 - 6 apart. The rim's nearest point
///   faces the edge, about 284° round from where the circle starts, between
///   two of the points it is drawn through, and a distance taken to those
///   points misses by seven thousandths; the nearest a vertex of the edge
///   stands to the rim is over 15;
/// - a tetrahedron written by hand, of corners `(0, 15, 0)`, `(40, 15, 0)`,
///   `(10, 0, 20)` and `(30, 30, 20)`: its first two corners' edge lies in
///   the ground and its last two's in the plane at 20, their plans crossing
///   at `(20, 15)`, halfway along each, so the two skew edges are 20 apart;
///   the nearest any of their four ends stands to the other edge is 25;
/// - the shaft FreeCAD drilled beside its axis, radius 10 about Z, by a hole
///   of radius 4 along X about `y = 3, z = 20`: the curves where the two
///   walls meet, either side of the shaft's axis, stand at `x = ±√(100 - y²)`
///   with `y` at most 7 on the hole, so they are never nearer than
///   2√(100 - 7²) = 2√51, which they are at `(±√51, 7, 20)`. The near side's
///   curve is read in three edges, parted where the walls' seams cross it;
///   the one through that point is the one a view lights there.
#[test]
fn two_edges_read_from_step_are_their_shortest_distance_apart() {
    let bored = the_box_with_a_hole();
    let tetrahedron = step::read(
        &a_tetrahedron([
            DVec3::new(0.0, 15.0, 0.0),
            DVec3::new(40.0, 15.0, 0.0),
            DVec3::new(10.0, 0.0, 20.0),
            DVec3::new(30.0, 30.0, 20.0),
        ]),
        1.0,
    )
    .unwrap_or_else(|unread| panic!("the tetrahedron written by hand does not open: {unread:?}"));
    let drilled = step::read(
        include_str!("fixtures/a_shaft_drilled_beside_its_axis_exported_by_freecad.step"),
        1.0,
    )
    .unwrap_or_else(|unread| panic!("the shaft drilled beside its axis does not open: {unread:?}"));
    let slanted = a_slanted_block_with_a_hole();
    let edge = |body: &Body, point: DVec3| Element::Edge(edge_through(body, point).name);
    let meet = 51.0f64.sqrt();
    let pairs = [
        (
            "the rim and the box's edge",
            &bored,
            Element::Edge(rim_at(&bored, 20.0).name),
            edge(&bored, DVec3::new(20.0, 0.0, 20.0)),
            9.0,
        ),
        (
            "the rim and the slanted block's slanting edge",
            &slanted,
            edge(&slanted, DVec3::new(26.0, 18.0, 20.0)),
            edge(&slanted, DVec3::new(20.0, 5.0, 20.0)),
            52.0 / 17f64.sqrt() - 6.0,
        ),
        (
            "the tetrahedron's skew edges",
            &tetrahedron,
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 0.0)),
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 20.0)),
            20.0,
        ),
        (
            "the shaft's two meets of walls",
            &drilled,
            edge(&drilled, DVec3::new(meet, 7.0, 20.0)),
            edge(&drilled, DVec3::new(-meet, 7.0, 20.0)),
            2.0 * meet,
        ),
    ];

    let misread: Vec<String> = (pairs.iter())
        .map(|(pair, body, one, other, apart)| (pair, body.distance_between(one, other), apart))
        .filter(|&(_, read, &apart)| !reads(read, apart))
        .map(|(pair, read, apart)| format!("{pair} read {read:?} mm apart, not {apart} mm"))
        .collect();
    assert!(misread.is_empty(), "{}", misread.join("; "));
}

/// An edge reads the length of its own curve: the top's rim of the box with a
/// hole is a circle of radius 6, 12π; the top's edge along `y = 0` runs from
/// one corner to the other, 40; and on the box FreeCAD rounded along its
/// upright edges by 4, the top's round at the origin's corner is a quarter of
/// a circle of radius 4 about `(4, 4)`, 2π.
#[test]
fn an_edge_read_from_step_has_the_length_of_its_curve() {
    let bored = the_box_with_a_hole();
    let rounded = step::read(
        include_str!("fixtures/a_box_with_rounded_upright_edges_exported_by_freecad.step"),
        1.0,
    )
    .unwrap_or_else(|unread| {
        panic!("the box with rounded upright edges does not open: {unread:?}")
    });
    let on_the_round = DVec3::new(4.0, 4.0, 20.0) - DVec3::new(1.0, 1.0, 0.0) * 8f64.sqrt();
    let edges = [
        ("the rim", &bored, rim_at(&bored, 20.0), 12.0 * PI),
        (
            "the box's edge",
            &bored,
            edge_through(&bored, DVec3::new(20.0, 0.0, 20.0)),
            40.0,
        ),
        (
            "the round",
            &rounded,
            edge_through(&rounded, on_the_round),
            2.0 * PI,
        ),
    ];

    let misread: Vec<String> = (edges.iter())
        .map(|(edge, body, drawn, length)| (edge, body.length_of(&drawn.name), length))
        .filter(|&(_, read, &length)| !reads(read, length))
        .map(|(edge, read, length)| format!("{edge} reads {read:?} mm long, not {length} mm"))
        .collect();
    assert!(misread.is_empty(), "{}", misread.join("; "));
}

/// The box with a hole read from STEP, and the same box written to an STL and
/// read back: the exact one reads the area of its faces and the distance from
/// a corner to the rim, the mesh lights no vertex and no edge, and asked by
/// the exact one's names, gives no face an area, no edge a length and no two
/// of them a distance.
#[test]
fn a_mesh_read_from_stl_gives_no_face_an_area_and_no_edge_a_length() {
    let exact = the_box_with_a_hole();
    let mesh = stl::read(
        &stl::of(&exact, 1e-2, 1.0).expect("the box is covered by triangles"),
        1.0,
    )
    .expect("the box's STL reads back");
    let faces: Vec<usize> = (0..exact.faces_end())
        .filter(|&face| exact.has_face(face))
        .collect();
    let corner = Element::Vertex(vertex_at(&exact, DVec3::new(0.0, 0.0, 20.0)).name);
    let rim = rim_at(&exact, 20.0).name;
    assert!(
        faces.iter().all(|&face| exact.area_of(face).is_some())
            && reads(
                exact.distance_between(&corner, &Element::Edge(rim.clone())),
                19.0
            ),
        "the exact box no longer reads the area of each of its faces {faces:?} or the distance \
         from its corner to its rim"
    );

    let (vertices, edges) = (mesh.drawn_vertices(), mesh.drawn_edges());
    let areas: Vec<Option<f64>> = faces.iter().map(|&face| mesh.area_of(face)).collect();
    let length = mesh.length_of(&rim);
    let distance = mesh.distance_between(&corner, &Element::Edge(rim));

    assert!(
        vertices.is_empty()
            && edges.is_empty()
            && areas.iter().all(Option::is_none)
            && length.is_none()
            && distance.is_none(),
        "the mesh lights {} vertices and {} edges, and reads areas {areas:?}, a length \
         {length:?} and a distance {distance:?}",
        vertices.len(),
        edges.len()
    );
}

/// The cube of side 40 FreeCAD hollowed by a ball of radius 10 about
/// `(20, 20, 20)`, cut by the plane `z = 20` through the ball's centre and
/// kept below it. What is left is exact, and holds half the cube's matter less
/// half the ball's, within the kernel's tolerance times its area, all a
/// surface moved by the tolerance can change. Its face on the plane is the
/// cube's square less the ball's great circle, 40² - π·10²; a ray down
/// through that face's hole meets the bottom of the void, 10 below the plane,
/// where a face filled across the void would stop it on the plane.
#[test]
fn a_box_read_from_step_cut_through_its_void_is_closed_by_a_face_holed_by_the_void() {
    let part = step::read(BOX_WITH_A_SPHERICAL_VOID, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a spherical void does not open: {unread:?}"));

    let cut = part.behind(DVec3::Z, 20.0);

    assert!(
        cut.is_exact(),
        "the box cut through its void is no longer exact"
    );
    let matter = (40.0 * 40.0 * 40.0 - 4.0 / 3.0 * PI * 10.0 * 10.0 * 10.0) / 2.0;
    let surface = 3.0 * 40.0 * 40.0 + (40.0 * 40.0 - PI * 10.0 * 10.0) + 2.0 * PI * 10.0 * 10.0;
    let allowed = Scale::HAIR * Scale::of(40.0).eps() * surface;
    assert!(
        (cut.volume() - matter).abs() <= allowed,
        "the box cut through its void encloses {} mm³, half the hollowed box {matter} mm³",
        cut.volume()
    );
    let on_the_plane = cut
        .ray_hit(DVec3::new(5.0, 5.0, 30.0), DVec3::NEG_Z)
        .expect("a ray down beside the void meets the cut");
    let face = cut.area_of(on_the_plane.face);
    let holed = 40.0 * 40.0 - PI * 10.0 * 10.0;
    assert!(
        (on_the_plane.distance - 10.0).abs() <= 1e-9
            && face.is_some_and(|face| (face - holed).abs() <= WITHIN_THE_LAST_FIGURE * holed),
        "a ray down beside the void meets a face {} below it of {face:?} mm², not the face on \
         the plane 10 below, of {holed} mm²",
        on_the_plane.distance
    );
    let through = cut
        .ray_hit(DVec3::new(20.0, 20.0, 30.0), DVec3::NEG_Z)
        .expect("a ray down through the void meets the cut");
    assert!(
        (through.distance - 20.0).abs() <= 1e-2 && !cut.is_flat(through.face),
        "a ray down through the void's middle meets a face {} below it, flat: {}; not the \
         bottom of the ball, 20 below",
        through.distance,
        cut.is_flat(through.face)
    );
}

/// A block standing from 0 to 20, its right side leaning by `lean` from
/// upright so that it stands 20 from the axis of a hole of radius 15 about
/// `(20, 18)`, the side's foot on that axis's perpendicular at the angle
/// `-lean` round from +X; bored through by the hole: built by the kernel,
/// written to a STEP by Larissa and read back. The hole's rims start where
/// their circle does, at +X, `(35, 18)`.
fn a_block_leaning_beside_a_hole(lean: f64) -> Body {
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
    let centre = DVec2::new(20.0, 18.0);
    let (out, along) = (
        DVec2::new(lean.cos(), -lean.sin()),
        DVec2::new(lean.sin(), lean.cos()),
    );
    let foot = centre + out * 20.0;
    let at_height = |y: f64| foot + along * ((y - foot.y) / along.y);
    let outline = Contour {
        corners: vec![
            DVec2::new(-30.0, 0.0),
            at_height(0.0),
            at_height(40.0),
            DVec2::new(-30.0, 40.0),
        ],
        runs: vec![Run::Straight; 4],
    };
    let hole = Contour {
        corners: vec![centre + DVec2::X * 15.0],
        runs: vec![Run::Round {
            center: centre,
            turn: TAU,
        }],
    };
    let below = Frame {
        origin: DVec3::NEG_Z,
        ..ground
    };
    let built = Body::default()
        .union(&raised(outline, ground, 20.0))
        .and_then(|block| block.difference(&raised(hole, below, 22.0)))
        .expect("the exact kernel bores the leaning block");
    let written = step::of(&built, 1.0).expect("an exact body is written");
    step::read(&written, 1.0).unwrap_or_else(|unread| {
        panic!("the leaning block Larissa wrote does not open: {unread:?}")
    })
}

/// The top's rim of the block leaning beside a hole, a circle of radius 15
/// about `(20, 18)` at 20, and the top's leaning edge, 20 from its centre, are
/// 20 - 15 = 5 apart, nearest where the rim faces the edge: 0.004 round the
/// circle before its seam, where it ends a turn after it starts, less than
/// half of one of the 512 steps a curve is first sampled at. Found in review:
/// the search closed in on the seam instead, reading 15·(1 - cos 0.004), about
/// a ten-thousandth, too far.
#[test]
fn an_edge_nearest_another_just_before_its_seam_reads_their_shortest_distance() {
    let lean = 0.004;
    let body = a_block_leaning_beside_a_hole(lean);
    let (centre, facing) = (
        DVec3::new(20.0, 18.0, 20.0),
        DVec3::new(lean.cos(), -lean.sin(), 0.0),
    );
    let rim = edge_through(&body, centre + facing * 15.0);
    let side = edge_through(&body, centre + facing * 20.0);
    assert!(
        rim.points
            .first()
            .is_some_and(|start| start.distance(DVec3::new(35.0, 18.0, 20.0)) <= 1e-9),
        "the rim no longer starts at its seam, (35, 18, 20), just past where it faces the edge: \
         {:?}",
        rim.points.first()
    );

    let read = body.distance_between(&Element::Edge(rim.name), &Element::Edge(side.name));

    assert!(
        reads(read, 5.0),
        "the rim and the leaning edge read {read:?} mm apart, not 5 mm"
    );
}

/// Where the vertices a body offers stand.
fn offered(body: &Body) -> Vec<DVec3> {
    body.drawn_vertices()
        .into_iter()
        .map(|vertex| vertex.point)
        .collect()
}

/// Whether `offered` and `expected` are the same places, in any order.
fn same_places(offered: &[DVec3], expected: &[DVec3]) -> bool {
    let within = |one: &[DVec3], other: &[DVec3]| {
        one.iter()
            .all(|point| other.iter().any(|each| each.distance(*point) <= 1e-9))
    };
    offered.len() == expected.len() && within(offered, expected) && within(expected, offered)
}

/// A vertex is offered to a measure where an edge ends, or where the surface
/// comes to a point, a cone's apex; never at a pole of a ball, where the
/// surface is smooth and nothing is drawn. The box hollowed by a ball offers
/// its eight corners and not the ball's poles at `(20, 20, 10)` and
/// `(20, 20, 30)`; the ball and the dome, nothing; the cone to a point, its
/// apex, `(0, 0, 25)`, though no edge ends there either, its only edge the
/// rim of its base.
#[test]
fn the_vertices_offered_are_where_edges_end_or_a_cone_comes_to_a_point_never_a_ball_s_poles() {
    let read = |text: &str| step::read(text, 1.0).expect("the part opens");
    let corners: Vec<DVec3> = (0..8)
        .map(|corner| {
            DVec3::new(
                f64::from(corner & 1),
                f64::from((corner >> 1) & 1),
                f64::from((corner >> 2) & 1),
            ) * 40.0
        })
        .collect();
    let parts = [
        (
            "the box hollowed by a ball",
            BOX_WITH_A_SPHERICAL_VOID,
            corners,
        ),
        (
            "the cone to a point",
            include_str!("fixtures/a_cone_to_a_point_exported_by_freecad.step"),
            vec![DVec3::new(0.0, 0.0, 25.0)],
        ),
        (
            "the ball",
            include_str!("fixtures/a_ball_exported_by_freecad.step"),
            Vec::new(),
        ),
        (
            "the turned dome",
            include_str!("fixtures/a_turned_dome_exported_by_freecad.step"),
            Vec::new(),
        ),
    ];

    let misoffered: Vec<String> = (parts.iter())
        .map(|(part, text, expected)| (part, offered(&read(text)), expected))
        .filter(|(_, offered, expected)| !same_places(offered, expected))
        .map(|(part, offered, expected)| format!("{part} offers {offered:?}, not {expected:?}"))
        .collect();
    assert!(misoffered.is_empty(), "{}", misoffered.join("; "));
}

/// The dashed line a measure draws between two vertices or edges runs between
/// these points, and the pill at its middle reads their distance to the tenth
/// of a micron: each end held to that.
const WHERE_THE_LINE_ENDS: f64 = 1e-4;

/// The ends of the shortest distance between two vertices or edges, each on
/// the one it belongs to, the first picked first:
///
/// - the box with a hole: the corner `(0, 0, 20)` and the top's rim, whose
///   point facing the corner stands 6 from `(20, 15)` towards it, at
///   `(20, 15) - 6·(0.8, 0.6) = (15.2, 11.4)`; picked the other way round, the
///   same two the other way round;
/// - the rim and the top's edge along `y = 0`: `(20, 9, 20)` and
///   `(20, 0, 20)`;
/// - two opposite corners: themselves;
/// - the tetrahedron's skew edges: halfway along each, `(20, 15, 0)` and
///   `(20, 15, 20)`.
///
/// Each pair is as far apart as the distance read between the two.
#[test]
fn the_nearest_points_of_two_vertices_or_edges_are_the_ends_of_their_shortest_distance() {
    let bored = the_box_with_a_hole();
    let tetrahedron = step::read(
        &a_tetrahedron([
            DVec3::new(0.0, 15.0, 0.0),
            DVec3::new(40.0, 15.0, 0.0),
            DVec3::new(10.0, 0.0, 20.0),
            DVec3::new(30.0, 30.0, 20.0),
        ]),
        1.0,
    )
    .unwrap_or_else(|unread| panic!("the tetrahedron written by hand does not open: {unread:?}"));
    let corner = |at: DVec3| Element::Vertex(vertex_at(&bored, at).name);
    let edge = |body: &Body, point: DVec3| Element::Edge(edge_through(body, point).name);
    let rim = Element::Edge(rim_at(&bored, 20.0).name);
    let (near_the_corner, facing) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(15.2, 11.4, 20.0));
    let pairs = [
        (
            "the corner and the rim",
            &bored,
            corner(near_the_corner),
            rim.clone(),
            (near_the_corner, facing),
        ),
        (
            "the rim and the corner",
            &bored,
            rim.clone(),
            corner(near_the_corner),
            (facing, near_the_corner),
        ),
        (
            "the rim and the box's edge",
            &bored,
            rim,
            edge(&bored, DVec3::new(20.0, 0.0, 20.0)),
            (DVec3::new(20.0, 9.0, 20.0), DVec3::new(20.0, 0.0, 20.0)),
        ),
        (
            "two opposite corners",
            &bored,
            corner(DVec3::ZERO),
            corner(DVec3::new(40.0, 30.0, 20.0)),
            (DVec3::ZERO, DVec3::new(40.0, 30.0, 20.0)),
        ),
        (
            "the tetrahedron's skew edges",
            &tetrahedron,
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 0.0)),
            edge(&tetrahedron, DVec3::new(20.0, 15.0, 20.0)),
            (DVec3::new(20.0, 15.0, 0.0), DVec3::new(20.0, 15.0, 20.0)),
        ),
    ];

    let misplaced: Vec<String> = (pairs.iter())
        .filter_map(|(pair, body, from, to, (near, far))| {
            let ends = body.nearest_points_between(from, to);
            let distance = body.distance_between(from, to);
            let right = ends.is_some_and(|(one, other)| {
                one.distance(*near) <= WHERE_THE_LINE_ENDS
                    && other.distance(*far) <= WHERE_THE_LINE_ENDS
                    && reads(distance, one.distance(other))
            });
            (!right).then(|| {
                format!("{pair} end at {ends:?}, not ({near}, {far}), read {distance:?} apart")
            })
        })
        .collect();
    assert!(misplaced.is_empty(), "{}", misplaced.join("; "));
}
