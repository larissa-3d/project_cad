//! The curves that are cast on a surface, as weighted polynomials.

use std::f64::consts::FRAC_PI_2;

use glam::{DVec3, DVec4};

use super::Left;
use crate::brep::curve::{Circle, Curve, Line, SplineCurve};
use crate::brep::knots::Net;

/// The curve between two of its parameters as weighted polynomials from
/// `origin`, each with the stretch of the trace it makes; none for a kind that
/// is not cast.
pub(super) fn strands(curve: &Curve, from: f64, to: f64, origin: DVec3) -> Option<Vec<Left>> {
    let net = |poles: Vec<DVec4>| Net {
        counts: [poles.len(), 1],
        poles,
    };
    match curve {
        Curve::Line(line) => Some(vec![(net(straight(line, from, to, origin)), [0.0, 1.0])]),
        Curve::Circle(circle) => {
            let count = ((to - from) / FRAC_PI_2).ceil().max(1.0);
            let at = |rank: f64| from + (to - from) * rank / count;
            let arcs = (0..count as usize).map(|rank| {
                let ends = [rank as f64, rank as f64 + 1.0];
                let [start, end] = ends.map(at);
                (
                    net(arc(circle, start, end, origin)),
                    ends.map(|end| end / count),
                )
            });
            Some(arcs.collect())
        }
        Curve::Spline(spline) => {
            Some(stretch(spline, from, to, origin)).filter(|pieces| !pieces.is_empty())
        }
        Curve::Conic(_) | Curve::Meet(_) => None,
    }
}

fn straight(line: &Line, from: f64, to: f64, origin: DVec3) -> Vec<DVec4> {
    ([from, to].into_iter())
        .map(|at| (line.point(at) - origin).extend(1.0))
        .collect()
}

/// An arc of a quarter turn at most: its middle pole where the tangents at its
/// ends meet, weighing the cosine of half of it.
fn arc(circle: &Circle, from: f64, to: f64, origin: DVec3) -> Vec<DVec4> {
    let half = ((to - from) / 2.0).cos();
    let center = circle.center - origin;
    let middle = circle.point((from + to) / 2.0) - circle.center;
    vec![
        (circle.point(from) - origin).extend(1.0),
        (center * half + middle).extend(half),
        (circle.point(to) - origin).extend(1.0),
    ]
}

fn stretch(spline: &SplineCurve, from: f64, to: f64, origin: DVec3) -> Vec<Left> {
    let shift = spline.origin() - origin;
    let pieces = spline.between(from, to);
    let last = pieces.len().saturating_sub(1);
    // The knots may stop a rounding short of the stretch.
    let along = |rank: usize| match rank {
        0 => 0.0,
        _ if rank > last => 1.0,
        _ => (pieces[rank].spans[0][0] - from) / (to - from),
    };
    (pieces.iter().enumerate())
        .map(|(rank, piece)| {
            let net = piece.net.map(|pole| pole + (shift * pole.w).extend(0.0));
            (net, [along(rank), along(rank + 1)])
        })
        .collect()
}
