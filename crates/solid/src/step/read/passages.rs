//! Where on its curve an edge starts and where it ends. A curve that crosses
//! itself passes the crossing more than once, and an edge ending there is on
//! one of those passages alone: the points of the file's curve, which all
//! stand between the edge's two ends, say which. From the crossing back to
//! it an edge runs one lobe, or the whole curve where they stand all round.

use glam::DVec3;

use super::geometry::Followed;
use crate::brep::Curve;

/// The parameters an edge starts and ends at, going up the curve it follows
/// from the first of `ends` to the second: of the runs between a passage at
/// the one and a passage at the other, the shortest that holds every point
/// of the file's curve, or the shortest of all where none does. An end stands
/// at a crossing within `eps` of it.
pub(super) fn run(followed: &Followed, ends: [DVec3; 2], eps: f64) -> [f64; 2] {
    let curve = &followed.curve;
    let [starts, stops] = ends.map(|end| passages(curve, end, eps));
    let mut runs: Vec<[f64; 2]> = (starts.iter())
        .flat_map(|&start| stops.iter().map(move |&stop| [start, stop]))
        .collect();
    if runs.len() > 1
        && let Some(period) = curve.period()
    {
        let points: Vec<f64> = (followed.points.iter())
            .map(|&point| curve.parameter(point))
            .collect();
        let length = |[start, stop]: [f64; 2]| match (stop - start).rem_euclid(period) {
            0.0 => period,
            ahead => ahead,
        };
        let misses = |run: [f64; 2]| {
            (points.iter()).any(|point| (point - run[0]).rem_euclid(period) > length(run))
        };
        runs.sort_by(|&one, &other| {
            (misses(one).cmp(&misses(other))).then_with(|| length(one).total_cmp(&length(other)))
        });
    }
    runs[0]
}

/// Every parameter `curve` passes `point` at: several where it crosses
/// itself there, else the one the point is read at.
fn passages(curve: &Curve, point: DVec3, eps: f64) -> Vec<f64> {
    let crossing = match curve {
        Curve::Meet(meet) => meet.passes(point, eps),
        _ => Vec::new(),
    };
    if crossing.len() > 1 {
        crossing
    } else {
        vec![curve.parameter(point)]
    }
}
