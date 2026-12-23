//! What a trace answers along it: its points, their derivatives, and the
//! point alone. That one is held to the bit to the point given with its
//! derivatives: a start or an end is read by the one and a sample by the
//! other, and two readings of one place a rounding apart are two places.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::*;
use crate::brep::conic::Round;
use crate::brep::curve::Wall;
use crate::brep::scale::Scale;
use crate::brep::surface::{Cone, Cylinder, Plane};

const CLOSE: f64 = 1e-12;

fn numeric(trace: &Trace, u: f64) -> [DVec2; 2] {
    let step = 1e-5;
    let [before, after, here] = [u - step, u + step, u].map(|at| trace.at(at)[0]);
    [
        (after - before) / (2.0 * step),
        (after - 2.0 * here + before) / (step * step),
    ]
}

#[test]
fn a_round_trace_s_derivatives_are_those_of_its_points() {
    let trace = Trace::Round {
        center: DVec2::new(8.0, 0.0),
        radius: 5.0,
        start: 0.3,
        sweep: -2.0,
    };
    let [_, first, second] = trace.at(0.4);
    let [first_seen, second_seen] = numeric(&trace, 0.4);
    assert!((first - first_seen).length() < 1e-6, "{first} {first_seen}");
    assert!(
        (second - second_seen).length() < 1e-3,
        "{second} {second_seen}"
    );
}

#[test]
fn a_trace_run_the_other_way_starts_where_it_ended() {
    let traces = [
        Trace::Segment {
            from: DVec2::new(1.0, 2.0),
            to: DVec2::new(-3.0, 4.0),
        },
        Trace::Round {
            center: DVec2::ZERO,
            radius: 2.0,
            start: 1.0,
            sweep: 4.0,
        },
        slanted(On::Plane),
        slanted(On::Wall),
    ];
    for trace in traces {
        let back = trace.reversed();
        assert!((back.start() - trace.end()).length() < CLOSE);
        assert!((back.end() - trace.start()).length() < CLOSE);
        assert!((back.at(0.25)[0] - trace.at(0.75)[0]).length() < CLOSE);
    }
}

/// The ellipse a plane at a slant cuts a shaft along, seen on its plane or
/// on its wall over half a turn.
fn slanted(on: On) -> Trace {
    let (plane, _) = Plane::through(DVec3::new(0.0, 0.0, 2.0), DVec3::new(0.4, 0.0, 1.0));
    let shaft = Round::Cylinder(Cylinder::about(DVec3::ZERO, DVec3::Z, 5.0));
    let [conic] = Conic::cut(&plane, &shaft, Scale::of(10.0))[..] else {
        panic!("one ellipse");
    };
    Trace::Conic {
        conic,
        on,
        from: -0.4,
        to: 3.0,
    }
}

#[test]
fn a_conic_trace_s_derivatives_are_those_of_its_points_on_its_plane_and_its_wall() {
    for on in [On::Plane, On::Wall] {
        let trace = slanted(on);
        for u in [0.1, 0.5, 0.9] {
            let [_, first, second] = trace.at(u);
            let [first_seen, second_seen] = numeric(&trace, u);
            assert!((first - first_seen).length() < 1e-6, "{first} {first_seen}");
            assert!(
                (second - second_seen).length() < 1e-3,
                "{second} {second_seen}"
            );
        }
    }
}

/// Every component of the curve two walls meet along, at the least one.
fn meets(first: Wall, second: Wall) -> Vec<Meet> {
    let meets: Vec<Meet> = (0..2)
        .map(|component| Meet {
            first,
            second,
            component,
        })
        .filter(|meet| meet.period().is_some())
        .collect();
    assert!(!meets.is_empty(), "{first:?} and {second:?} do not meet");
    meets
}

/// The curves a shaft of radius five meets a wall of radius three along,
/// lying square to it and leaning, and those a pin of ten degrees meets a rod
/// along that pierces it and one it pierces.
fn shared() -> Vec<Meet> {
    let shaft = Cylinder::about(DVec3::ZERO, DVec3::Z, 5.0);
    let square = Cylinder::about(DVec3::new(0.0, 4.0, 2.0), DVec3::X, 3.0);
    let leaning = Cylinder::about(DVec3::new(0.0, 1.0, 0.0), DVec3::new(1.0, 0.0, 0.8), 3.0);
    let slope = 10f64.to_radians().tan();
    let pin = Cone::through(
        DVec3::ZERO,
        -DVec3::Z,
        [DVec2::ZERO, DVec2::new(12.0, 12.0 * slope)],
    );
    let along = DVec3::new(1.0, 0.05, 0.0);
    let thin = Cylinder::about(DVec3::new(0.0, 0.17, -6.0), along, 0.3);
    let wide = Cylinder::about(DVec3::new(0.0, 0.17, -6.0), along, 2.0);
    [
        (Wall::Cylinder(shaft), Wall::Cylinder(square)),
        (Wall::Cylinder(shaft), Wall::Cylinder(leaning)),
        (Wall::Cone(pin), Wall::Cylinder(thin)),
        (Wall::Cone(pin), Wall::Cylinder(wide)),
    ]
    .into_iter()
    .flat_map(|(first, second)| meets(first, second))
    .collect()
}

/// A cylinder a hair beside the wall `meet` is read on, where that is one.
fn beside(meet: &Meet, on_first: bool) -> Option<Cylinder> {
    match if on_first { meet.first } else { meet.second } {
        Wall::Cylinder(own) => Some(Cylinder::about(
            own.origin + own.u * 1e-7,
            own.axis,
            own.radius,
        )),
        _ => None,
    }
}

#[test]
fn the_place_a_trace_gives_alone_is_to_the_bit_the_one_it_gives_with_its_derivatives() {
    let spans = [(0.0, TAU), (0.4, 5.1), (5.3, 7.9), (2.7, 0.3)];
    for meet in shared() {
        for on_first in [true, false] {
            for ((from, to), beside) in spans
                .into_iter()
                .flat_map(|span| [(span, None), (span, beside(&meet, on_first))])
            {
                let trace = Trace::Graph {
                    meet,
                    on_first,
                    beside,
                    from,
                    to,
                };
                for u in [0.0, 0.1, 0.37, 0.5, 0.83, 1.0] {
                    let [alone, with] = [trace.place(u), trace.at(u)[0]];
                    assert!(alone.is_finite(), "{trace:?} at {u}: {alone}");
                    assert_eq!(
                        alone.to_array().map(f64::to_bits),
                        with.to_array().map(f64::to_bits),
                        "{alone} alone and {with} with its derivatives, at {u} of {trace:?}"
                    );
                }
            }
        }
    }
}
