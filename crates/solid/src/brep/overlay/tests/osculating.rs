//! The curve two walls meet along, touching a rim to the fourth order (#707).
//!
//! It is seed 122431270514532's kind: a bar whose top ruling grazes a wall of
//! radius 1, its axis a billionth short of the wall, meets it along a curve
//! that touches the rim at that height twice, 9e-5 apart, either side of a
//! corner. The curve bends 3e-10 towards the rim at the corner itself, and runs
//! off the other way as the fourth power of the angle. The rim and the curve
//! bound a sliver on each side of the corner, and the curve is on the far side
//! of the rim from where it bends; at the bar's bottom, the same upside down.

use std::f64::consts::FRAC_PI_2;

use glam::DVec3;

use super::*;
use crate::brep::meet::Meeting;
use crate::brep::scale::Scale;
use crate::brep::surface::Cylinder;

const SHORT: f64 = 1e-9;

#[test]
fn a_curve_bending_a_hair_towards_a_rim_it_runs_away_from_to_the_fourth_order_bounds_a_sliver_beyond_it()
 {
    let wall = Cylinder::about(DVec3::ZERO, DVec3::Z, 1.0);
    let bar = Cylinder::about(DVec3::new(0.0, 1.0 - SHORT, 0.0), DVec3::X, 3.0);
    let meets = Meeting::of(&wall.into(), &bar.into(), Scale::of(20.0)).components;
    for (height, below) in [(3.0, true), (-3.0, false)] {
        let vertex = DVec3::new(0.0, 1.0, height);
        let meet = *meets
            .iter()
            .find(|meet| meet.point(meet.parameter(vertex)).distance(vertex) < 1e-12)
            .expect("the curve runs through the corner");
        let mut drawing = Drawing::default();
        let corner = drawing.vertex([FRAC_PI_2, height]);
        for span in [0.3, -0.3] {
            let from = meet.parameter(vertex);
            let trace = Trace::Graph {
                meet,
                on_first: meet.first == wall.into(),
                beside: None,
                from,
                to: from + span,
            };
            let [_, _, bend] = trace.at(0.0);
            let end = trace.end();
            let bend = bend.y / (span * span);
            assert!((3e-10..4e-10).contains(&bend.abs()), "{bend:e}");
            assert!(bend * (end.y - height) < 0.0, "{bend:e} and {end}");
            let rim_end = drawing.vertex([end.x, height]);
            let meet_end = drawing.vertex(end.to_array());
            drawing.line(corner, rim_end);
            drawing.arc(trace, Some([corner, meet_end]));
            drawing.line(meet_end, rim_end);
        }
        let leftwards = drawing.arcs[0].trace.end().x < FRAC_PI_2;
        let mut cycles = star::cycles(&drawing.arcs, &drawing.vertices, None)
            .expect("the arcs are ordered")
            .list;
        for cycle in &mut cycles {
            cycle.sort_unstable();
        }
        for (rim, ahead) in [(0, below == leftwards), (3, below != leftwards)] {
            let sliver = vec![(rim, ahead), (rim + 1, !ahead), (rim + 2, !ahead)];
            assert!(
                cycles.contains(&sliver),
                "at {height}, {sliver:?} bounds a sliver, not {cycles:?}"
            );
        }
        let overlay = Overlay::of(&drawing.vertices, &drawing.arcs, None)
            .expect("each region holds a point of its own");
        assert_eq!(bounded(&overlay.regions), 2, "at {height}: {overlay:?}");
    }
}
