//! How many panels a stretch of the curve a cone meets another wall along is
//! read in (#1419): counted off how often the reading asks for a place of it.
//!
//! Halving gains the rule sixteen binary digits a cut where what is read is
//! smooth, and where the curve turns within a hair, or comes to a corner, takes
//! one halving towards it for each binary digit of the hair: some fifty for all
//! a number holds. A stretch is let that on either side of two such places.

use std::cell::Cell;
use std::f64::consts::{PI, TAU};

use glam::{DQuat, DVec2, DVec3};

use super::*;
use crate::profile::{Profile, Run};
use crate::turning::{Axis, Turn};
use crate::{Loop, brep};

const MOST: usize = 200;

/// How many panels a stretch is first cut in, and the places the rule asks for
/// on one.
const FIRST: usize = 16;
const PLACES: usize = 8;

fn profile(outline: Contour, sampled: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn standing(far: f64) -> Frame {
    let turn = DQuat::from_axis_angle(DVec3::new(1.0, -2.0, 0.5).normalize(), 0.66);
    Frame {
        origin: DVec3::new(0.62, -0.55, 0.56) * far,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    }
}

/// `corners`, each its distance from the axis and its height, turned about the
/// `v` of `frame`.
fn turned_about(frame: Frame, past: &crate::Body, corners: &[[f64; 2]]) -> crate::Body {
    let corners: Vec<DVec2> = corners.iter().copied().map(DVec2::from).collect();
    let profile = profile(Contour::straight(corners.clone()), &corners);
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    past.tool_turned(&profile, frame, &Turn::of(about, TAU, 0.0, &profile))
        .expect("the outline is turned")
}

/// The ridge of a key 20 between its ends' centres, chamfered at half its width,
/// rounded at a tenth of that.
fn rounded_ridge(frame: Frame) -> crate::Body {
    const HALF: f64 = 2.18;
    const LONG: f64 = 20.0;
    let end = |x: f64| Run::Round {
        center: DVec2::new(x, HALF),
        turn: PI,
    };
    let key = Contour {
        corners: [
            [0.0, 0.0],
            [LONG, 0.0],
            [LONG, 2.0 * HALF],
            [0.0, 2.0 * HALF],
        ]
        .map(DVec2::from)
        .to_vec(),
        runs: vec![Run::Straight, end(LONG), Run::Straight, end(0.0)],
    };
    let up = frame.normal();
    let key = crate::Body::default()
        .tool_raised(&profile(key, &[]), frame, up * HALF)
        .expect("the key is raised");
    let edge = |body: &crate::Body, from: DVec2, to: DVec2| {
        let ends = [from, to].map(|at| frame.at(at) + up * HALF);
        (body.drawn_edges().into_iter())
            .find(|edge| {
                let drawn = [edge.points[0], edge.points[edge.points.len() - 1]];
                let near = |[one, other]: [DVec3; 2]| {
                    drawn[0].distance(one) < 1e-6 && drawn[1].distance(other) < 1e-6
                };
                near(ends) || near([ends[1], ends[0]])
            })
            .expect("the edge is there")
            .name
    };
    let side = edge(&key, DVec2::ZERO, DVec2::new(LONG, 0.0));
    let roof = key.chamfer_edges(&[side], HALF).expect("it is chamfered");
    let ridge = edge(&roof.body, DVec2::new(0.0, HALF), DVec2::new(LONG, HALF));
    let rounded = roof.body.fillet_edges(&[ridge], HALF / 10.0);
    rounded.expect("the ridge is rounded").body
}

/// A pointed cone 8 high less a wall touching it from inside half way up: a
/// shaft holding all of the cone's flank but for the touch, or a cone of 15
/// degrees from its axis, held within that flank but for it.
fn touched(frame: Frame, conical: bool) -> crate::Body {
    let (up, foot, high) = (frame.normal(), 6.0, 8.0);
    let upright = Frame { v: up, ..frame };
    let cone = turned_about(
        upright,
        &crate::Body::default(),
        &[[0.0, 0.0], [foot, 0.0], [0.0, high]],
    );
    let place = up * high / 2.0 + frame.u * foot / 2.0;
    let normal = (frame.u * high + up * foot).normalize();
    let (radius, opens) = if conical {
        (0.6, PI / 12.0)
    } else {
        (3.5, 0.0)
    };
    let along = (frame.v + normal.cross(frame.v) * 0.3).normalize();
    let away = normal * opens.cos() + along * opens.sin();
    let axis = along * opens.cos() - normal * opens.sin();
    let across = Frame {
        origin: frame.origin + place - away * radius,
        u: axis.any_orthonormal_vector(),
        v: axis,
    };
    let (low, high) = if conical { (-2.0, 20.0) } else { (-20.0, 20.0) };
    let at = |level: f64| radius + opens.tan() * level;
    let wall = turned_about(
        across,
        &cone,
        &[[0.0, low], [at(low), low], [at(high), high], [0.0, high]],
    );
    cone.difference(&wall).expect("the cone is cut")
}

/// The most panels any use of an edge along a cone's rulings is read in, for
/// either integral, and how many such uses there are.
fn most_cuts(body: &brep::Body) -> (usize, usize) {
    let (mut most, mut uses) = (0, 0);
    for face in body.face_ids() {
        let surface = body.read_on(face);
        for coedge in body.face(face).loops.iter().flatten() {
            let edge = body.edge(coedge.edge);
            let curve = body.curve(edge.curve);
            if !matches!(curve, Curve::Meet(meet) if meet.is_along_rulings()) {
                continue;
            }
            for integrand in [Integrand::Flux, Integrand::Area] {
                let anchor = match &surface {
                    Surface::Cone(cone) => body.anchor(face, cone, integrand),
                    _ => 0.0,
                };
                let asked = Cell::new(0);
                let read = integrated(curve, edge.from, edge.to, Some(&surface), |t| {
                    asked.set(asked.get() + 1);
                    integrand.density(&surface, anchor, curve.point(t), curve.derivative(t))
                });
                assert!(read.is_finite(), "the stretch is told");
                uses += 1;
                // Each panel is read once, and its two halves before it is kept
                // or cut: a cut is two panels more.
                let panels = (asked.get() - FIRST * PLACES) / (2 * PLACES);
                most = most.max((panels - FIRST) / 2);
            }
        }
    }
    (most, uses)
}

#[test]
fn a_stretch_is_cut_in_no_more_panels_than_its_corners_and_its_narrow_places_ask_for() {
    let mut wrong = Vec::new();
    for far in [0.0, 300.0, 3000.0] {
        let frame = standing(far);
        for (what, body) in [
            ("the rounded ridge of a key", rounded_ridge(frame)),
            ("a cone a shaft touches", touched(frame, false)),
            ("a cone a cone touches", touched(frame, true)),
        ] {
            let (most, uses) = most_cuts(body.brep().expect("an exact body"));
            assert!(uses > 0, "{what} has an edge along a cone's rulings");
            if most > MOST {
                wrong.push(format!("{what}, {far} mm off: {most} cuts of a stretch"));
            }
        }
    }

    assert!(wrong.is_empty(), "over {MOST}:\n{}", wrong.join("\n"));
}
