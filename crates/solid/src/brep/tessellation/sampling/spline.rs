//! The edges beside a free form, and those along a free-form curve, sampled
//! between the samples they have already (#1432).
//!
//! A stretch is halved until its chord stands within the tolerance of the curve
//! and each patch beside it holds it ([`Bends::holds`]), no longer than a cell: a
//! straight border left with its two ends alone would have every triangle
//! inside the face reach one of them. It comes after the corners standing on a
//! line are placed, and never moves a sample, so that what it adds falls in
//! order between two of them. What a patch makes of an edge is bounded twice: one
//! that asks for too many cells asks nothing of its edges ([`Bends::of`]), and an
//! edge that takes more than [`STRETCHES`] is left with no point, the faces along it
//! undrawn.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use glam::{DVec2, DVec3};

use super::Samples;
use super::chords::{halved_until, straight};
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::tessellation::bends::Bends;
use crate::brep::topology::{Body, EdgeId, SurfaceId};

/// How many stretches of one edge are looked at before it is given up.
const STRETCHES: usize = 1 << 15;

pub(super) fn halved_beside_patches(body: &Body, samples: &mut Samples, tolerance: f64) {
    let mut patches: BTreeMap<SurfaceId, Option<Bends>> = BTreeMap::new();
    let mut beside: BTreeMap<EdgeId, Vec<SurfaceId>> = BTreeMap::new();
    for face in body.face_ids().map(|id| body.face(id)) {
        if let Surface::Spline(patch) = body.surface(face.surface) {
            if let Entry::Vacant(entry) = patches.entry(face.surface) {
                entry.insert(Bends::of(patch, tolerance));
            }
            for coedge in face.loops.iter().flatten() {
                beside.entry(coedge.edge).or_default().push(face.surface);
            }
        }
    }
    for id in body.edge_ids() {
        if matches!(body.curve(body.edge(id).curve), Curve::Spline(_)) {
            beside.entry(id).or_default();
        }
    }
    for (id, surfaces) in beside {
        let patches: Vec<&Bends> = (surfaces.iter())
            .filter_map(|surface| patches[surface].as_ref())
            .collect();
        halve(body, samples, id, &patches, tolerance);
    }
}

fn halve(body: &Body, samples: &mut Samples, id: EdgeId, patches: &[&Bends], tolerance: f64) {
    let edge = body.edge(id);
    let curve = body.curve(edge.curve);
    let mut run = std::mem::take(&mut samples.edges[id.0 as usize]);
    let mut marks: Vec<f64> = (run.iter())
        .map(|&sample| body.parameter_on(id, samples.points[sample]))
        .collect();
    if let (Some(_), [first, .., last]) = (edge.ends, &mut marks[..]) {
        [*first, *last] = [edge.from, edge.to];
    } else if let (Some(period), Some(&first)) = (curve.period(), marks.first()) {
        // Round from the first sample back to it.
        let way = (edge.to - edge.from).signum() * period;
        for mark in &mut marks[1..] {
            *mark = first + ((*mark - first) / way).rem_euclid(1.0) * way;
        }
        marks.push(first + way);
        run.push(run[0]);
    }
    let left = Cell::new(STRETCHES);
    let eps = body.scale().eps();
    let feet: Vec<Foot> = (patches.iter())
        .map(|bends| Foot {
            bends,
            last: Cell::default(),
            eps,
        })
        .collect();
    let first = samples.count();
    let mut halved = Vec::new();
    for (pair, marks) in run.windows(2).zip(marks.windows(2)) {
        halved.push(pair[0]);
        let [from, to] = [marks[0], marks[1]];
        let ends = [pair[0], pair[1]].map(|sample| samples.points[sample]);
        let point = |at: f64| match curve {
            // Between the samples themselves, which may stand off the line.
            Curve::Line(_) => ends[0].lerp(ends[1], (at - from) / (to - from)),
            _ => curve.point(at),
        };
        for at in within(curve, [from, to], &point, &feet, (tolerance, &left)) {
            halved.push(samples.added(point(at)));
        }
    }
    if left.get() == 0 {
        samples.points.truncate(first);
        halved.clear();
    } else if edge.ends.is_some() {
        halved.extend(run.last());
    }
    samples.edges[id.0 as usize] = halved;
}

/// Where the points of an edge stand on a patch beside it, one after the other.
struct Foot<'a> {
    bends: &'a Bends<'a>,
    last: Cell<DVec2>,
    eps: f64,
}

impl Foot<'_> {
    /// Looked for from the last one: a place the point stands on is the nearest.
    fn of(&self, point: DVec3) -> DVec2 {
        let patch = self.bends.patch;
        let near = patch.near(point, self.last.get());
        let at = if patch.point(near).distance(point) <= self.eps {
            near
        } else {
            patch.parameters(point)
        };
        self.last.set(at);
        at
    }
}

/// The places a stretch is cut at, in order: the knots of a free-form curve,
/// then as many halves as it takes, each looked at taken off those `left`.
fn within(
    curve: &Curve,
    [from, to]: [f64; 2],
    point: &dyn Fn(f64) -> DVec3,
    feet: &[Foot],
    (tolerance, left): (f64, &Cell<usize>),
) -> Vec<f64> {
    let mut cuts = vec![from];
    if let Curve::Spline(spline) = curve {
        let pieces = spline.between(from.min(to), from.max(to));
        cuts.extend(pieces.iter().skip(1).map(|piece| piece.spans[0][0]));
        if to < from {
            cuts[1..].reverse();
        }
    }
    cuts.push(to);
    let done = |from: f64, to: f64| {
        left.set(left.get().saturating_sub(1));
        if left.get() == 0 {
            return true;
        }
        let ends = [from, to].map(point);
        straight(point, from, to, tolerance)
            && feet.iter().all(|foot| {
                let [from, to] = ends.map(|end| foot.of(end));
                foot.bends.holds(from, to)
            })
    };
    let mut places = Vec::new();
    for pair in cuts.windows(2) {
        halved_until(&done, pair[0], pair[1], &mut places);
        places.push(pair[1]);
    }
    places.pop();
    places
}
