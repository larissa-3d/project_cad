//! The line two planes a hair apart in angle share: fixed only to rounding
//! over the sine of that angle, and an arc between the corners lying on both
//! all the same (#707). The planes are the caps of two bars, one let into the
//! side of the other, both ends flush but for the hair it leans: seeds
//! 352000000003714, and 353000000004533, where the leaning bar is the narrower
//! and laid first.
//!
//! The line is laid again through those corners only where nothing else fixes
//! it. Two planes whose angle has a sine of a ten-thousandth fix it far within
//! the tolerance, and a third surface carrying it, the floor of a notch in one
//! bar, fixes it whatever their angle: it stays there as it was registered,
//! though corners standing half a tolerance aside of it lie on both caps.

use glam::{DQuat, DVec3};

use super::*;
use crate::brep::topology::EdgeId;

const LEANING: f64 = 1e-5;
const ASIDE: f64 = 1.2e-8;

fn bar(origin: [f64; 3], degrees: f64, outline: Contour, length: f64) -> Body {
    let turn =
        DQuat::from_rotation_x(90_f64.to_radians()) * DQuat::from_rotation_y(degrees.to_radians());
    let frame = Frame {
        origin: DVec3::from(origin),
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    };
    Body::raised(&outline, &[], frame, frame.normal() * length).expect("a bar raises")
}

fn joining<const N: usize>(corners: [[f64; 2]; N]) -> Contour {
    Contour {
        corners: corners.map(DVec2::from).to_vec(),
        runs: vec![Run::Straight; N],
    }
}

struct Shared {
    caps: [SurfaceId; 2],
    sine: f64,
    corners: Vec<usize>,
    arcs: Vec<EdgeId>,
}

fn shared_by_caps_a_hair_apart(laid: &Arena) -> Vec<Shared> {
    let body = &laid.body;
    let normal = |surface: SurfaceId| match body.surface(surface) {
        Surface::Plane(plane) => plane.normal,
        other => panic!("a bar has none but planes: {other:?}"),
    };
    let mut found = Vec::new();
    for one in 0..body.surfaces.len() as u32 {
        for other in one + 1..body.surfaces.len() as u32 {
            let caps = [SurfaceId(one), SurfaceId(other)];
            let sine = normal(caps[0]).cross(normal(caps[1])).length();
            let corners: Vec<usize> = (0..body.vertices.len())
                .filter(|&corner| {
                    caps.iter()
                        .all(|cap| body.vertices[corner].on.contains(cap))
                })
                .collect();
            if !(1e-9..1e-3).contains(&sine) || corners.is_empty() {
                continue;
            }
            let arcs = body
                .edge_ids()
                .filter(|edge| {
                    caps.iter()
                        .all(|cap| laid.supports[edge.0 as usize].contains(cap))
                })
                .collect();
            found.push(Shared {
                caps,
                sine,
                corners,
                arcs,
            });
        }
    }
    found
}

fn caps_share_an_arc(first: &Body, second: &Body) {
    let eps = first.scale().joined(second.scale()).eps();
    let laid = arena(first, second);
    let body = &laid.body;
    let shared = shared_by_caps_a_hair_apart(&laid);
    assert_eq!(shared.len(), 2, "the bars cross at both caps");
    for Shared {
        caps,
        corners,
        arcs,
        ..
    } in shared
    {
        let [arc] = arcs[..] else {
            panic!(
                "{} arcs join the corners {corners:?} the caps {caps:?} share",
                arcs.len()
            );
        };
        let stretch = body.edge(arc);
        let ends = stretch.ends.expect("the arc ends on two corners");
        let mut joined = ends.map(|end| end.0 as usize);
        joined.sort_unstable();
        assert_eq!(corners, joined);
        for (end, at) in ends.into_iter().zip([stretch.from, stretch.to]) {
            let off = body.point_on(arc, at).distance(body.vertex(end).point);
            assert!(off <= eps, "{arc:?} ends {off:e} off {end:?}");
        }
    }
}

fn tolerances_aside(body: &Body, corners: &[usize], line: &Line) -> f64 {
    corners
        .iter()
        .map(|&corner| {
            let from = body.vertices[corner].point - line.origin;
            from.cross(line.direction).length() / line.direction.length()
        })
        .fold(0.0, f64::max)
        / body.scale().eps()
}

#[test]
fn the_line_two_caps_a_hair_apart_in_angle_share_is_an_arc_between_the_corners_on_both() {
    caps_share_an_arc(
        &bar(
            [1.7499999782562756, 10.458236433584458, -2.0000000000000027],
            0.0,
            rectangle([-3.0, -3.0], [3.0, 3.0]),
            25.0,
        ),
        &bar(
            [1.7499978256275524, 10.45823643358427, -2.0000000000000013],
            LEANING,
            rectangle([-2.0, -2.0], [2.0, 1.0]),
            25.0,
        ),
    );
}

#[test]
fn the_line_a_cap_shares_with_one_a_hair_off_it_laid_second_is_an_arc_between_the_corners_on_both()
{
    caps_share_an_arc(
        &bar(
            [0.4999966963730247, 20.928388277183835, 1.9999999999999978],
            LEANING,
            rectangle([-1.0, 4.0], [1.0, 5.0]),
            38.0,
        ),
        &bar(
            [-0.6630548056964215, 20.92838827718412, 1.9999999999999958],
            0.0,
            rectangle([-4.0, 0.0], [4.0, 8.0]),
            38.0,
        ),
    );
}

fn lozenge() -> Contour {
    joining([[3.0, 0.0], [ASIDE, 3.0], [-3.0, 0.0], [-ASIDE, -3.0]])
}

#[test]
fn the_line_two_caps_a_ten_thousandth_apart_share_is_the_one_registered_whatever_corners_lie_by_it()
{
    let first = bar([0.0; 3], 0.0, rectangle([-4.0, -4.0], [4.0, 4.0]), 25.0);
    let second = bar([0.0; 3], 1e-4_f64.to_degrees(), lozenge(), 25.0);
    let operands = Operands::of(&first, &second, first.scale().joined(second.scale()));
    let laid = arena(&first, &second);
    let body = &laid.body;
    let shared = &shared_by_caps_a_hair_apart(&laid)[0];
    let [one, other] = shared.caps.map(|cap| body.surface(cap));
    let related = relation(one, other, operands.scale_of(shared.caps));
    let Relation::Line(registered) = related else {
        panic!("two planes share a line: {related:?}");
    };

    assert!((shared.sine - 1e-4).abs() < 1e-9);
    assert_eq!(shared.corners.len(), 2);
    let aside = tolerances_aside(body, &shared.corners, &registered);
    assert!((0.4..0.6).contains(&aside), "{aside} tolerances aside");
    let [arc] = shared.arcs[..] else {
        panic!("one arc of the line runs between the two corners");
    };
    assert_eq!(laid.supports[arc.0 as usize], shared.caps);
    assert_eq!(*body.curve(body.edge(arc).curve), Curve::Line(registered));
}

#[test]
fn a_line_two_caps_a_hair_apart_share_with_the_floor_of_a_notch_is_left_as_the_notch_laid_it() {
    let notched = joining([
        [-4.0, -4.0],
        [4.0, -4.0],
        [4.0, 4.0],
        [-4.0, 4.0],
        [-4.0, 1.0],
        [0.0, 1.0],
        [0.0, -1.0],
        [-4.0, -1.0],
    ]);
    let first = bar([0.0; 3], 0.0, notched, 25.0);
    let second = bar([0.0; 3], LEANING, lozenge(), 25.0);
    let registered = first
        .curves
        .iter()
        .find_map(|curve| match curve {
            Curve::Line(line) if line.origin.length() < 0.5 && line.direction.z > 0.9 => {
                Some(*line)
            }
            _ => None,
        })
        .expect("the floor of the notch meets the cap along a line");
    let laid = arena(&first, &second);
    let body = &laid.body;
    let shared = &shared_by_caps_a_hair_apart(&laid)[0];

    let aside = tolerances_aside(body, &shared.corners, &registered);
    assert!((0.4..0.6).contains(&aside), "{aside} tolerances aside");
    assert_eq!(
        shared.arcs.len(),
        3,
        "the notch's two corners part the line"
    );
    for &arc in &shared.arcs {
        assert_eq!(laid.supports[arc.0 as usize].len(), 3);
        assert_eq!(*body.curve(body.edge(arc).curve), Curve::Line(registered));
    }
}
