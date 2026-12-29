//! Arcs of the curve two walls meet along leaving a vertex (#853), ordered by
//! where they stand once each has run as far, as conics are.
//!
//! On a post of radius 2, a square bore of radius 1 and a plane of slope 2
//! leave the bore's lowest point along curves of one tangent and one bend:
//! at the angle `φ` round from there the bore's rim stands at
//! `1 − √(1 − 4 sin² φ)` and the plane's ellipse at `4 (1 − cos φ)`, below it.
//! The rim's parameter runs its first half shorter than its second.

use glam::DVec3;

use super::*;
use crate::brep::conic::{Conic, On, Round};
use crate::brep::curve::{Meet, Wall};
use crate::brep::meet::Meeting;
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, Plane};

/// Where round the post both curves leave their vertex, clear of the seam.
const START: f64 = 0.5;

/// How far round the post either curve runs.
const RUN: f64 = 0.3;

/// The end of a stretch from `from`, no more than half a period from it.
fn nearest(end: f64, from: f64, period: f64) -> f64 {
    end + period * ((from - end) / period).round()
}

#[test]
fn the_curve_two_walls_meet_along_leaving_a_vertex_as_a_conic_bending_alike_is_ordered_by_where_each_stands_once_run_as_far()
 {
    let post = Cylinder::about(DVec3::ZERO, DVec3::Z, 2.0);
    let outward = post.radial(START);
    let bore = Cylinder::about(DVec3::Z, outward, 1.0);
    let vertex = outward * 2.0;
    let (plane, _) = Plane::through(vertex, outward * 2.0 + DVec3::Z);
    let scale = Scale::of(4.0);

    let on_the_rim = |angle: f64| 1.0 - (1.0 - 4.0 * angle.sin().powi(2)).sqrt();
    let on_the_ellipse = |angle: f64| 4.0 * (1.0 - angle.cos());
    let place = |angle: f64, height: f64| DVec2::new(START + angle, height);
    let [high, low] = [on_the_rim(RUN), on_the_ellipse(RUN)];

    let meet = Meeting::of(&Wall::Cylinder(post), &Wall::Cylinder(bore), scale)
        .components
        .into_iter()
        .find(|meet: &Meet| meet.point(meet.parameter(vertex)).distance(vertex) <= 1e-12)
        .expect("a loop through the bore's lowest point");
    let from = meet.parameter(vertex);
    let end = meet.parameter(post.point(place(RUN, high)));
    let rim = Trace::Graph {
        meet,
        on_first: meet.first == Wall::Cylinder(post),
        beside: None,
        from,
        to: nearest(end, from, meet.period().expect("a loop closes")),
    };
    let [conic] = Conic::cut(&plane, &Round::Cylinder(post), scale)[..] else {
        panic!("a plane at a slant cuts a post along one ellipse");
    };
    let from = conic.parameter(vertex);
    let end = conic.parameter(post.point(place(RUN, low)));
    let ellipse = Trace::Conic {
        conic,
        on: On::Wall,
        from,
        to: nearest(end, from, conic.period().expect("an ellipse closes")),
    };
    for share in [0.0, 0.1, 0.25, 0.5, 0.75, 1.0] {
        for (trace, height) in [
            (&rim, &on_the_rim as &dyn Fn(f64) -> f64),
            (&ellipse, &on_the_ellipse),
        ] {
            let at = trace.at(share)[0];
            let angle = at.x - START;
            assert!((-1e-12..=RUN + 1e-12).contains(&angle), "{at} at {share}");
            assert!((at.y - height(angle)).abs() <= 1e-12, "{at} at {share}");
            assert!(on_the_rim(angle) >= on_the_ellipse(angle));
        }
    }

    let arcs = [
        Arc {
            trace: rim,
            ends: Some([0, 1]),
        },
        Arc {
            trace: ellipse,
            ends: Some([0, 2]),
        },
        segment([START, 0.0], [START, -1.0], Some([0, 3])),
        segment([START + RUN, low], [START + RUN, high], Some([2, 1])),
    ];
    let vertices = [
        place(0.0, 0.0),
        place(RUN, high),
        place(RUN, low),
        place(0.0, -1.0),
    ];
    let cycles =
        star::cycles(&arcs, &vertices, Some(TURN)).expect("the rim runs above the ellipse");
    assert_eq!(
        cycles.list,
        vec![
            vec![(0, true), (3, false), (1, false), (2, true), (2, false)],
            vec![(0, false), (1, true), (3, true)],
        ],
        "the ruling below both curves hangs outside the sliver between them"
    );
}
