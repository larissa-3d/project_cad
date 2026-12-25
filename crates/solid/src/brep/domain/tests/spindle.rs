//! The floors of a spindle's chart (#1316): the slice of a very large tube an
//! arc of a ring lays reaches neither of its poles, and closes along no floor,
//! wherever on the lobe the arc stands.
//!
//! The chart is one whole turn of the tube, centred on the crest, the place of
//! the tube furthest from the axis, and not on the arc: the lobe is whole in
//! it, its low pole under its high one. An arc over or under the ring stands a
//! quarter of a turn from the crest, a hair from one pole on a very large tube
//! and all but half a turn from the other; the others stand well inside the
//! lobe.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};

use crate::brep::domain::crossing::heights;
use crate::brep::domain::floor::{closed_round, floors_round, poles_of, seam};
use crate::brep::surface::{Surface, Torus};
use crate::brep::trace::Trace;

/// The radius of the circle the tube's centre turns about, and how far to each
/// side of its own middle the arc reaches.
const MIDDLE: f64 = 12.5;
const HALF: f64 = 2.5;

/// Where along the tube the arc's middle stands, from the crest: over and
/// under the ring, and on the side of the tube away from the axis.
const ARCS: [f64; 6] = [FRAC_PI_2, -FRAC_PI_2, 1.0, -1.0, 0.3, -0.3];

/// What rounding leaves between the angle a trace ends at and the one the next
/// starts at, at one corner.
const ROUNDING: f64 = 1e-12;

/// The arc of the circle of radius `tube` whose middle stands at the angle
/// `arc` from the crest, turned half a turn: the torus, and the face's one
/// loop, the face on its left seen from outside.
fn slice(tube: f64, arc: f64, gap: f64) -> (Surface, Vec<Trace>) {
    let center = DVec2::new(0.0, MIDDLE);
    let middle = center + DVec2::new(arc.sin(), arc.cos()) * tube;
    let torus = Torus::through(DVec3::ZERO, DVec3::Z, center, tube, middle);
    let (low, high) = (arc - (HALF / tube).asin(), arc + (HALF / tube).asin());
    let corners = [(0.0, low), (PI, low), (PI, high), (0.0, high)].map(DVec2::from);
    let traces = (0..4)
        .map(|rank| Trace::Segment {
            from: corners[rank] + DVec2::X * gap,
            to: corners[(rank + 1) % 4],
        })
        .collect();
    (Surface::Torus(torus), traces)
}

#[test]
fn a_slice_of_a_spindle_turned_part_way_closes_along_neither_pole_s_floor() {
    let mut wrong = Vec::new();
    for tube in [12.6, 200.0, 20_000.0] {
        for arc in ARCS {
            for gap in [ROUNDING, 0.0, -ROUNDING] {
                let (torus, lap) = slice(tube, arc, gap);
                let (poles, seam, loops) = (poles_of(&torus, 1e-9), seam(&torus), vec![lap]);
                let run: f64 = floors_round(&poles, &loops, false, seam)
                    .iter()
                    .map(|floor| (floor.end().x - floor.start().x).abs())
                    .sum();
                let closed = closed_round(&poles, loops, false, seam);
                let crossed = |from: f64| {
                    heights(&closed, 1.0, true)
                        .into_iter()
                        .filter(|height| *height > from)
                        .count()
                };
                let outside = [arc + 2.0 * HALF / tube, arc - 2.0 * HALF / tube];
                let held = crossed(arc) % 2 == 1 && outside.iter().all(|at| crossed(*at) % 2 == 0);
                if run > TAU * 1e-9 || !held {
                    wrong.push(format!(
                        "a tube of {tube}, its arc {arc} from the crest, the corners {gap:e} \
                         apart: floors {run} long in all, the face told from its outside: {held}"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a face that reaches no pole is closed along a floor:\n{}",
        wrong.join("\n")
    );
}
