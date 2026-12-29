//! The first face whose loops run the wrong way round it, told by its area:
//! every flat, wall and cone turned over, near the origin or far from it, and
//! no face that is right, however small or thin: a patch of a cone no more than
//! any other, whose area far from the origin is a small difference of large
//! numbers unless it is counted from the patch itself (#1346).

use std::f64::consts::{FRAC_PI_2, TAU};

use super::*;
use crate::brep::conic::Conic;
use crate::brep::curve::{Circle, Curve, Line};
use crate::brep::scale::Scale;
use crate::brep::surface::{Cone, Cylinder, EllipticCylinder, Plane};
use crate::brep::topology::{
    Coedge, CurveId, Edge, EdgeId, Face, FaceId, SurfaceId, Vertex, VertexId,
};
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{apple, ball, bent, ring, rounded_shaft};
use crate::profile::Run;
use crate::soundness::Random;
use crate::turning::Straight;

const AWAY: DVec3 = DVec3::new(400_000.0, -300_000.0, 0.0);

fn raised(outline: &Contour, holes: &[Contour], frame: Frame, height: f64) -> Body {
    Body::raised(outline, holes, frame, frame.normal() * height).expect("a profile raises")
}

fn turned_at(frame: Frame, profile: &Straight, degrees: f64) -> Body {
    let mut profile = profile.clone();
    for corner in profile.contours.iter_mut().flatten() {
        corner.at *= 10.0;
        if let Some(bend) = &mut corner.bend {
            bend.center *= 10.0;
        }
    }
    Body::turned(&profile, frame, &about_y(degrees)).expect("the profile turns")
}

fn straight(corners: &[[f64; 2]]) -> Straight {
    let laid: Vec<_> = corners.iter().map(|&corner| (corner, None)).collect();
    bent(&[&laid])
}

fn oval(turn: f64) -> Contour {
    let radii = DVec2::new(24.0, 14.0);
    let arc = Run::Oval {
        center: DVec2::ZERO,
        first: DVec2::X * radii.x,
        second: radii.y,
        turn,
    };
    if turn == TAU {
        return Contour {
            corners: vec![DVec2::X * radii.x],
            runs: vec![arc],
        };
    }
    Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::X * radii.x,
            DVec2::from_angle(turn) * radii,
        ],
        runs: vec![Run::Straight, arc, Run::Straight],
    }
}

fn bodies(place: DVec3) -> Vec<(&'static str, Body)> {
    let frame = Frame {
        origin: place,
        ..leaning()
    };
    let block = Contour::rectangle(DVec2::new(-40.0, -40.0), DVec2::new(40.0, 40.0));
    let hole = Contour::circle(DVec2::new(8.0, 0.0), 15.0);
    let point = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]];
    vec![
        ("a bored plate", raised(&block, &[hole], frame, 10.0)),
        ("a slot", raised(&slot(), &[], frame, -7.0)),
        ("an oval post", raised(&oval(TAU), &[], frame, 8.0)),
        (
            "a sector of an oval",
            raised(&oval(FRAC_PI_2), &[], frame, 8.0),
        ),
        ("an oval bore", raised(&block, &[oval(TAU)], frame, 8.0)),
        ("a shaft", turned_at(frame, &straight(&CHAMFERED), 360.0)),
        (
            "a quarter shaft",
            turned_at(frame, &straight(&CHAMFERED), 90.0),
        ),
        (
            "a countersink",
            turned_at(frame, &straight(&COUNTERSUNK), 360.0),
        ),
        ("a point", turned_at(frame, &straight(&point), 360.0)),
        (
            "a third of a point",
            turned_at(frame, &straight(&point), 120.0),
        ),
        ("a ball", turned_at(frame, &ball(), 360.0)),
        ("a quarter ball", turned_at(frame, &ball(), 90.0)),
        ("a ring", turned_at(frame, &ring(), 360.0)),
        ("a quarter ring", turned_at(frame, &ring(), 90.0)),
        ("a rounded shaft", turned_at(frame, &rounded_shaft(), 360.0)),
        ("an apple", turned_at(frame, &apple(), 360.0)),
    ]
}

fn facing_the_other_way(body: &Body, face: FaceId) -> Body {
    let mut turned = body.clone();
    let face = &mut turned.faces[face.0 as usize];
    face.flipped = !face.flipped;
    turned
}

fn run_the_other_way(body: &Body, face: FaceId) -> Body {
    let mut turned = body.clone();
    for lap in &mut turned.faces[face.0 as usize].loops {
        lap.reverse();
        for coedge in lap {
            coedge.forward = !coedge.forward;
        }
    }
    turned
}

fn kind(body: &Body, face: FaceId) -> &'static str {
    match body.surface(body.face(face).surface) {
        Surface::Plane(_) => "flat",
        Surface::Cylinder(_) => "round wall",
        Surface::Cone(_) => "cone",
        Surface::Elliptic(_) => "elliptic wall",
        Surface::Sphere(_) => "ball",
        Surface::Torus(_) => "ring",
        Surface::Spline(_) => "free form",
    }
}

#[test]
fn a_body_whose_every_face_is_right_has_none_turned_over_wherever_it_stands() {
    for place in [DVec3::ZERO, AWAY] {
        for (what, body) in bodies(place) {
            assert_eq!(body.turned_over(), None, "{what} at {place}");
        }
    }
}

#[test]
fn a_flat_a_wall_or_a_cone_turned_over_is_found_by_its_rank_wherever_it_stands() {
    for place in [DVec3::ZERO, AWAY] {
        let mut found = Vec::new();
        for (what, body) in bodies(place) {
            for face in body.face_ids() {
                let kind = kind(&body, face);
                if matches!(kind, "ball" | "ring") {
                    continue;
                }
                for turned in [
                    facing_the_other_way(&body, face),
                    run_the_other_way(&body, face),
                ] {
                    assert_eq!(
                        turned.turned_over(),
                        Some(face),
                        "the {kind} {face:?} of {what} at {place}"
                    );
                }
                found.push(kind);
            }
        }
        for kind in ["flat", "round wall", "cone", "elliptic wall"] {
            assert!(found.contains(&kind), "no {kind} was turned over");
        }
    }
}

#[test]
fn a_part_of_a_ball_or_of_a_ring_turned_over_is_the_rest_of_it_and_is_never_found() {
    for place in [DVec3::ZERO, AWAY] {
        let mut asked = 0;
        for (what, body) in bodies(place) {
            for face in body.face_ids() {
                if matches!(kind(&body, face), "ball" | "ring") {
                    let turned = facing_the_other_way(&body, face);
                    assert_eq!(turned.turned_over(), None, "{face:?} of {what} at {place}");
                    asked += 1;
                }
            }
        }
        assert!(asked >= 6, "{asked} faces of a ball or a ring");
    }
}

#[test]
fn the_first_of_two_faces_turned_over_is_the_one_found() {
    let (_, plate) = bodies(DVec3::ZERO).swap_remove(0);
    let last = plate.face_ids().last().expect("a plate has faces");
    let both = facing_the_other_way(&facing_the_other_way(&plate, last), FaceId(2));
    assert_eq!(both.turned_over(), Some(FaceId(2)));
}

const SLACK: f64 = 0.01;

fn stepped(step: f64) -> Body {
    let outline = Contour::straight(
        [
            [0.0, 0.0],
            [40.0, 0.0],
            [40.0, 10.0 + step],
            [20.0, 10.0 + step],
            [20.0, 10.0],
            [0.0, 10.0],
        ]
        .map(DVec2::from)
        .to_vec(),
    );
    let body = raised(&outline, &[], ground(), 10.0);
    let scale = body.scale.slackened(SLACK);
    Body { scale, ..body }
}

const RISER: FaceId = FaceId(5);

fn with_its_step_crossed(step: f64) -> Body {
    facing_the_other_way(&stepped(-step), RISER)
}

#[test]
fn a_right_face_a_tolerance_wide_is_not_found_though_its_corners_stand_past_each_other() {
    for step in [SLACK, -SLACK] {
        assert_eq!(stepped(step).turned_over(), None, "a step of {step}");
    }
    let crossed = with_its_step_crossed(SLACK);
    let reads = crossed.area(RISER);
    assert!((reads + 10.0 * SLACK).abs() <= 1e-9, "{reads}");
    assert_eq!(crossed.turned_over(), None);
    assert_eq!(
        with_its_step_crossed(4.0 * SLACK).turned_over(),
        Some(RISER)
    );
}

/// The patch of a surface between two of its rulings, a quarter of a turn
/// apart, and two of its rims, its corners those of the first rim then those of
/// the second.
fn quarter(
    place: DVec3,
    surface: Surface,
    rims: [Circle; 2],
    rulings: [Line; 2],
    points: [DVec3; 4],
) -> Body {
    let edge = |curve: u32, ends: [u32; 2], [from, to]: [f64; 2]| Edge {
        curve: CurveId(curve),
        ends: Some(ends.map(VertexId)),
        from,
        to,
    };
    let read = |rim: usize| [0, 1].map(|end| rims[rim].parameter(points[2 * rim + end]));
    let risen = |side: usize| [0, 2].map(|end| rulings[side].parameter(points[side + end]));
    let used = |edge: u32, forward: bool| Coedge {
        edge: EdgeId(edge),
        forward,
    };
    Body {
        surfaces: vec![surface],
        curves: (rims.map(Curve::Circle).into_iter())
            .chain(rulings.map(Curve::Line))
            .collect(),
        vertices: points
            .map(|point| Vertex {
                point,
                on: vec![SurfaceId(0)],
            })
            .to_vec(),
        edges: vec![
            edge(0, [0, 1], read(0)),
            edge(1, [2, 3], read(1)),
            edge(2, [0, 2], risen(0)),
            edge(3, [1, 3], risen(1)),
        ],
        faces: vec![Face {
            surface: SurfaceId(0),
            flipped: false,
            loops: vec![vec![
                used(0, true),
                used(3, true),
                used(1, false),
                used(2, false),
            ]],
            numbers: Vec::new(),
            poles: Vec::new(),
        }],
        scale: Scale::of(place.abs().max_element()),
        arrivals: Vec::new(),
        unstable: None,
        doubt: false,
    }
}

fn quarter_wall(place: DVec3, axis: DVec3, [radius, height]: [f64; 2]) -> Body {
    let wall = Cylinder::about(place, axis, radius);
    let foot = (place - wall.origin).dot(wall.axis);
    let rims = [foot, foot + height].map(|level| Circle::on(&wall, level));
    let [near, far] = [wall.u, wall.v].map(|out| place + out * radius);
    let up = wall.axis * height;
    let points = [near, far, near + up, far + up];
    let rulings = [near, far].map(|corner| Line::through(corner, wall.axis));
    quarter(place, Surface::Cylinder(wall), rims, rulings, points)
}

#[test]
fn a_right_round_wall_too_small_to_be_read_so_far_away_is_not_found_and_a_large_one_turned_over_is()
{
    let wall = FaceId(0);
    let mut read_negative = 0;
    for seed in 0..400 {
        let mut random = Random::seeded(seed);
        let mut way = || DVec3::from_array([(); 3].map(|()| random.between(-1.0, 1.0)));
        let (place, axis) = (way() * 5_080_000.0, way().normalize());
        let small = quarter_wall(place, axis, [0.05; 2]);
        let rim = small.perimeter(&[wall]).expect("a wall has a rim");
        read_negative += usize::from(small.area(wall) < -small.scale.eps() * rim);
        assert_eq!(small.turned_over(), None, "seed {seed}");

        let large = quarter_wall(place, axis, [10.0, 20.0]);
        assert_eq!(large.turned_over(), None, "seed {seed}");
        let turned = facing_the_other_way(&large, wall);
        assert_eq!(turned.turned_over(), Some(wall), "seed {seed}");
    }
    assert!(read_negative > 0, "every small wall read right");
}

/// A quarter of a cone clear of its apex, `wide` at its foot and `narrow` at
/// its top, facing the way the cone's own normal does.
fn quarter_cone(place: DVec3, axis: DVec3, [wide, narrow, height]: [f64; 3]) -> Body {
    let corners = [[0.0, wide], [height, narrow]].map(DVec2::from);
    let cone = Cone::through(place, axis, corners);
    let along = [narrow, wide].map(|radius| (radius - cone.foot.y) / cone.ruling.y);
    let rims = along.map(|l| cone.circle(cone.height_at(l), cone.radius_at(l)));
    let points = [0, 1, 2, 3].map(|corner| {
        let turned = FRAC_PI_2 * f64::from(corner % 2);
        cone.point(DVec2::new(turned, along[corner as usize / 2]))
    });
    let rulings = [0, 1].map(|side| Line::through(points[side], points[side + 2] - points[side]));
    quarter(place, Surface::Cone(cone), rims, rulings, points)
}

#[test]
fn a_right_patch_of_a_cone_far_from_the_origin_is_never_found_and_one_turned_over_is_where_it_can_be_told()
 {
    let patch = FaceId(0);
    let far = 508_000.0;
    let a_hundredth_wide = [0.02, 0.01, 0.01];
    let told_so_far_away = [[0.5, 0.3, 0.5], [1.0, 0.5, 0.5], [1.0, 0.5, 2.0]];
    let places = |far: f64| (0..400).map(move |seed| (seed, somewhere(seed, far)));

    for axes in [a_hundredth_wide].iter().chain(&told_so_far_away) {
        let found: Vec<String> = places(far)
            .map(|(seed, [place, axis])| (seed, quarter_cone(place, axis, *axes)))
            .filter(|(_, right)| right.turned_over().is_some())
            .map(|(seed, right)| format!("seed {seed}: its area reads {:.2e}", right.area(patch)))
            .collect();
        assert!(
            found.is_empty(),
            "{} of 400 right patches of {axes:?} found, {far} away:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    let told = [(a_hundredth_wide, 10.0)]
        .into_iter()
        .chain(told_so_far_away.map(|axes| (axes, far)));
    for (axes, far) in told {
        for (seed, [place, axis]) in places(far) {
            let right = quarter_cone(place, axis, axes);
            for turned in [
                facing_the_other_way(&right, patch),
                run_the_other_way(&right, patch),
            ] {
                assert_eq!(
                    turned.turned_over(),
                    Some(patch),
                    "{axes:?} {far} away, seed {seed}"
                );
            }
        }
    }
}

/// A wall all the way round an ellipse, of half axes `major` and `minor`,
/// facing away from its axis.
fn oval_wall(place: DVec3, axis: DVec3, [major, minor, height]: [f64; 3]) -> Body {
    let first = axis.any_orthonormal_vector() * major;
    let wall = EllipticCylinder::about(place, axis, first, minor);
    let foot = (place - wall.origin).dot(wall.axis);
    let rims = [foot, foot + height].map(|level| {
        let (cut, _) = Plane::through(wall.origin + wall.axis * level, wall.axis);
        Conic::rim(&cut, &wall)
    });
    let rim_of = |rim: u32, forward: bool| {
        vec![Coedge {
            edge: EdgeId(rim),
            forward,
        }]
    };
    let mut edges = Vec::new();
    for (curve, rim) in (0..).zip(&rims) {
        edges.push(Edge {
            curve: CurveId(curve),
            ends: None,
            from: 0.0,
            to: rim.period().expect("an ellipse closes"),
        });
    }
    Body {
        surfaces: vec![Surface::Elliptic(wall)],
        curves: rims.map(Curve::Conic).to_vec(),
        vertices: Vec::new(),
        edges,
        faces: vec![Face {
            surface: SurfaceId(0),
            flipped: false,
            loops: vec![rim_of(0, true), rim_of(1, false)],
            numbers: Vec::new(),
            poles: Vec::new(),
        }],
        scale: Scale::of(place.abs().max_element()),
        arrivals: Vec::new(),
        unstable: None,
        doubt: false,
    }
}

const NEEDLES: [(f64, [f64; 3]); 2] =
    [(508_000.0, [1.0, 1e-7, 5.0]), (50_800.0, [5.5, 2e-6, 1e-3])];

fn somewhere(seed: u64, far: f64) -> [DVec3; 2] {
    let mut random = Random::seeded(seed);
    let mut way = || DVec3::from_array([(); 3].map(|()| random.between(-1.0, 1.0)));
    [way() * far, way().normalize()]
}

#[test]
fn a_right_elliptic_wall_as_thin_as_a_rounding_so_far_away_is_not_found() {
    let wall = FaceId(0);
    for (far, axes) in NEEDLES {
        let (mut read_negative, mut found) = (0, Vec::new());
        for seed in 0..400 {
            let [place, axis] = somewhere(seed, far);
            let needle = oval_wall(place, axis, axes);
            let area = needle.area(wall);
            read_negative += usize::from(area < 0.0);
            if needle.turned_over().is_some() {
                found.push(format!("seed {seed}: its area reads {area:.2e}"));
            }
        }
        assert!(read_negative > 0, "every wall of {axes:?} read right");
        assert!(
            found.is_empty(),
            "{} of 400 right walls of {axes:?} found, {far} away:\n{}",
            found.len(),
            found.join("\n")
        );
    }
}

#[test]
fn an_elliptic_wall_turned_over_is_found_unless_it_is_too_thin_to_be_read_so_far_away() {
    let wall = FaceId(0);
    let ordinary = [3.5, 1.5, 5.0];
    let near = NEEDLES.map(|(_, axes)| (10.0, axes));
    let cases = [(10.0, ordinary), (508_000.0, ordinary)]
        .into_iter()
        .chain(near);
    for (far, axes) in cases {
        for seed in 0..100 {
            let [place, axis] = somewhere(seed, far);
            let right = oval_wall(place, axis, axes);
            assert_eq!(
                right.turned_over(),
                None,
                "{axes:?} {far} away, seed {seed}"
            );
            for turned in [
                facing_the_other_way(&right, wall),
                run_the_other_way(&right, wall),
            ] {
                assert_eq!(
                    turned.turned_over(),
                    Some(wall),
                    "{axes:?} {far} away, seed {seed}"
                );
            }
        }
    }
}
