//! What the tests of a measure on a body read from a STEP share: the
//! tolerances a measure is held to, the parts they measure, and how they find
//! the vertex or the edge a view lights where a user points.

// Every test file that says `mod measuring;` compiles this module afresh, and
// reads what it needs of it. What another file relies on is dead code here,
// which is a fact about the compilation unit rather than about the repository.
#![allow(dead_code)]

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::{Body, DrawnEdge, DrawnVertex, Loop, step};

/// Reads a file of one solid.
fn read_solid(text: &str, millimetres_per_unit: f64) -> Result<Body, step::Unread> {
    step::read(text, millimetres_per_unit).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

/// Six significant figures are the most the top bar reads a measure to
/// (`larissa_prefs::config::ALL_FIGURES`). A ten-millionth of a value is a
/// tenth of what its sixth figure weighs at the least, so a figure held within
/// it reads as its closed form does, whatever its first figure. A face summed
/// from the triangles it is drawn with falls short by far more.
pub const WITHIN_THE_LAST_FIGURE: f64 = 1e-7;

/// The top bar reads a length to the tenth of a micron at the most, four
/// decimals of a millimetre; a hundredth of that, in millimetres, leaves the
/// last of them as the closed form's. A distance taken to the points an edge
/// is drawn through misses by far more.
pub const WELL_UNDER_THE_LAST_DECIMAL: f64 = 1e-6;

pub const BOX_WITH_A_HOLE: &str =
    include_str!("../fixtures/a_box_with_a_hole_exported_by_freecad.step");

/// The block 40 by 30 by 20 FreeCAD bored through its height by a hole of
/// radius 6 about `(20, 15)`, read in millimetres.
pub fn the_box_with_a_hole() -> Body {
    read_solid(BOX_WITH_A_HOLE, 1.0)
        .unwrap_or_else(|unread| panic!("the box with a hole does not open: {unread:?}"))
}

/// The vertex a view lights at `point`.
pub fn vertex_at(body: &Body, point: DVec3) -> DrawnVertex {
    body.drawn_vertices()
        .into_iter()
        .find(|vertex| vertex.point.distance(point) <= 1e-6)
        .unwrap_or_else(|| panic!("no vertex of the body stands at {point}"))
}

/// The shortest distance from `point` to the points an edge is drawn through,
/// joined by straight runs.
pub fn drawn_distance(edge: &DrawnEdge, point: DVec3) -> f64 {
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
pub fn edge_through(body: &Body, point: DVec3) -> DrawnEdge {
    body.drawn_edges()
        .into_iter()
        .filter(|edge| drawn_distance(edge, point) <= 1e-2)
        .min_by(|one, other| drawn_distance(one, point).total_cmp(&drawn_distance(other, point)))
        .unwrap_or_else(|| panic!("no edge of the body is drawn through {point}"))
}

/// Whether `measured` is `expected` to well under the last decimal the top
/// bar reads.
pub fn reads(measured: Option<f64>, expected: f64) -> bool {
    measured.is_some_and(|measured| (measured - expected).abs() <= WELL_UNDER_THE_LAST_DECIMAL)
}

/// A block standing from 0 to 20 on the outline `(0, 0)`, `(40, 10)`,
/// `(40, 30)`, `(0, 30)`, its front side slanting, bored through by a hole of
/// radius 6 about `(20, 18)`: built by the kernel, written to a STEP by
/// Larissa and read back.
pub fn a_slanted_block_with_a_hole() -> Body {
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
    read_solid(&written, 1.0).unwrap_or_else(|unread| {
        panic!("the slanted block Larissa wrote does not open: {unread:?}")
    })
}

/// A tetrahedron written by hand, as Larissa writes a STEP: four flat faces,
/// each facing away from the corner it does not hold, and six straight edges,
/// in millimetres, each line written through its edge's first corner.
pub fn a_tetrahedron(corners: [DVec3; 4]) -> String {
    a_tetrahedron_written_through(corners, 0.0)
}

/// The same tetrahedron, each line written through the point `before` its
/// edge's first corner, as a file may write a line through any of its points:
/// the edge then starts `before` along its line rather than where it does.
pub fn a_tetrahedron_written_through(corners: [DVec3; 4], before: f64) -> String {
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
            let way = (corners[to] - corners[from]).normalize();
            let at = add(&mut lines, point(corners[from] - way * before));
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
