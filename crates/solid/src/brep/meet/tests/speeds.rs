//! The speed along the curve a cone meets another wall along, held to the
//! curve's own places, at a node it passes and beside it (#1419): a lap round
//! the cone through an odd number of nodes comes to a corner at each. Beside the
//! corner its speed is the one of the side it is asked on; at the corner, where
//! it has two, either of them or the mean of both.

use glam::{DQuat, DVec2, DVec3};

use super::*;
use crate::brep::curve::Wall;
use crate::brep::surface::Cone;
use crate::brep::surface::Cylinder;

/// How many roundings of the reach a place the kernel solves for stands off by
/// (`brep/volume/closing.rs`).
const ROUNDINGS: f64 = 512.0;

/// How far from the node each speed is asked, in the curve's parameter: at the
/// node, within the angle the root is read off the node's own term, within the
/// one the speed is, and past both.
const BESIDE: [f64; 10] = [0.0, 1e-9, 1e-7, 1e-6, 5e-6, 1e-5, 5e-5, 1e-4, 3e-4, 1e-3];

/// How far from the node a parameter is no nearer one side than the other: the
/// roundings of a parameter solved for metres from the origin.
const AT_THE_NODE: f64 = 1e-8;

/// The speed the places of `meet` give at `t`, read on the side of it `way` goes
/// to alone, and by how much it may be off. Off the polynomial through eight
/// places, the nearest one step away: a place beside a node is solved from two
/// numbers all but equal, and is told worse than any the speed is read off. What
/// it leaves out is what twice the step changes; what the places are off by
/// counts for as much as the polynomial weighs them.
fn of_its_places(meet: &Meet, t: f64, way: f64, reach: f64) -> (DVec3, f64) {
    const PLACES: usize = 8;
    let read = |step: f64| {
        let mut speed = DVec3::ZERO;
        let mut weighed = 0.0;
        for one in 1..=PLACES {
            let others = || (1..=PLACES).filter(move |other| *other != one);
            let below: f64 = others().map(|other| one as f64 - other as f64).product();
            let slope: f64 = others()
                .map(|left| {
                    (others().filter(|other| *other != left))
                        .map(|other| -(other as f64))
                        .product::<f64>()
                })
                .sum();
            let weight = slope / below / (way * step);
            speed += meet.point(t + way * step * one as f64) * weight;
            weighed += weight.abs();
        }
        (speed, weighed)
    };
    const STEP: f64 = 4e-3;
    let (speed, weighed) = read(STEP);
    let (coarser, _) = read(2.0 * STEP);
    let carried = ROUNDINGS * f64::EPSILON * reach * weighed;
    (speed, speed.distance(coarser) + carried)
}

/// A cone of `degrees` from its axis and a wall touching it from within, `down`
/// its ruling from its point, the wall's radius there `radius` and its own ruling
/// turned by `turn` in the plane the two touch along: a cylinder, or a cone of
/// `opens` degrees from its own axis. `far` from the origin.
fn touching([degrees, down]: [f64; 2], [opens, radius, turn]: [f64; 3], far: f64) -> (Wall, Wall) {
    let to = DVec3::new(0.62, -0.55, 0.56) * far;
    let lean = DQuat::from_axis_angle(DVec3::new(1.0, -2.0, 0.5).normalize(), 0.66);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let ruling = DVec3::new(sin, 0.0, -cos);
    let normal = DVec3::new(cos, 0.0, sin);
    let along = DVec3::Y * turn.cos() + ruling * turn.sin();
    let place = ruling * down;
    let pointed = |apex: DVec3, axis: DVec3, degrees: f64| {
        let slope = degrees.to_radians().tan();
        let profile = [DVec2::ZERO, DVec2::new(8.0, 8.0 * slope)];
        Wall::Cone(Cone::through(to + lean * apex, lean * axis, profile))
    };
    let wall = if opens == 0.0 {
        let middle = place - normal * radius;
        Wall::Cylinder(Cylinder::about(to + lean * middle, lean * along, radius))
    } else {
        let (sin, cos) = opens.to_radians().sin_cos();
        pointed(
            place - along * radius / sin,
            along * cos - normal * sin,
            opens,
        )
    };
    (pointed(DVec3::ZERO, DVec3::NEG_Z, degrees), wall)
}

#[test]
fn the_speed_at_a_node_and_beside_it_is_what_the_curve_s_own_places_give() {
    use Configuration::{FigureOfEight, TwoEllipses};
    let mut wrong = Vec::new();
    let mut asked = 0;
    for far in [0.0, 300.0, 3000.0] {
        for (what, held, cone, wall) in [
            ("a pin in a shaft", TwoEllipses, [5.0, 4.0], [0.0, 2.0, 0.2]),
            (
                "a cone in a shaft",
                TwoEllipses,
                [35.0, 4.0],
                [0.0, 3.5, 0.0],
            ),
            (
                "a cone in a cone",
                TwoEllipses,
                [40.0, 5.0],
                [15.0, 0.6, 0.3],
            ),
            (
                "a shaft in a cone",
                FigureOfEight,
                [35.0, 3.0],
                [0.0, 0.8, 0.3],
            ),
        ] {
            let (cone, wall) = touching(cone, wall, far);
            let meeting = Meeting::of(&cone, &wall, Scale::of(far + 10.0));
            assert_eq!(meeting.configuration, held, "{what}, {far} mm off");
            let [node] = meeting.nodes.as_slice() else {
                panic!("{what}, {far} mm off: one node, not {:?}", meeting.nodes);
            };
            for &(component, at) in &node.on {
                let meet = meeting.components[usize::from(component)];
                for (off, way) in BESIDE.into_iter().flat_map(|off| [(off, -1.0), (off, 1.0)]) {
                    let t = at + way * off;
                    let (places, bound) = of_its_places(&meet, t, way, node.point.length() + 8.0);
                    let speed = meet.derivative(t);
                    let mut gap = speed.distance(places) - bound;
                    if off < AT_THE_NODE {
                        let (other, more) =
                            of_its_places(&meet, t, -way, node.point.length() + 8.0);
                        gap = gap
                            .min(speed.distance(other) - more)
                            .min(speed.distance((places + other) / 2.0) - (bound + more) / 2.0);
                    }
                    asked += 1;
                    if gap > 0.0 || gap.is_nan() {
                        wrong.push(format!(
                            "{what}, {far} mm off, lap {component}, {:+e} from its node: \
                             {:.1e} off a speed of {:.3}, where {bound:.1e} is let",
                            way * off,
                            speed.distance(places),
                            places.length(),
                        ));
                    }
                }
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "{} wrong of {asked}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
