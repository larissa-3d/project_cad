//! Where two edges touch between their vertices: a circle whose wall a plane
//! touches, its rim meeting the line the plane cuts on another wall at one
//! point, or two curves grazing each other at a place of both grids. The
//! kernel puts no vertex there, the two edges crossing nowhere, but their
//! samples stand within rounding of each other — or of the line — and the
//! faces holding both cross themselves there unless that place is one
//! sample of both.
//!
//! Two walls the kernel takes to touch may leave the two samples further apart
//! than rounding, on a third wall crossing both (#872). They are made one only
//! on a body found cut wrong: joined on every body, edges that pass near each
//! other and do not touch were too.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use glam::DVec3;

use super::{Samples, TOUCHING};

/// The samples placed so far, found by where they stand.
pub(super) struct Places {
    near: f64,
    cells: HashMap<[i64; 3], Vec<(usize, usize)>>,
}

impl Places {
    /// Samples standing within `near` of each other are one place.
    pub(super) fn new(near: f64) -> Places {
        Places {
            near,
            cells: HashMap::new(),
        }
    }

    fn cell(&self, point: DVec3) -> [i64; 3] {
        (point / self.near).floor().as_i64vec3().to_array()
    }

    /// The sample of another edge standing within rounding of `point`.
    pub(super) fn found(&self, points: &[DVec3], point: DVec3, edge: usize) -> Option<usize> {
        let [x, y, z] = self.cell(point);
        (-1..=1)
            .flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| [dx, dy, dz])))
            .filter_map(|[dx, dy, dz]| self.cells.get(&[x + dx, y + dy, z + dz]))
            .flatten()
            .filter(|(_, owner)| *owner != edge)
            .map(|(id, _)| *id)
            .find(|id| (points[*id] - point).length() <= self.near)
    }

    pub(super) fn place(&mut self, point: DVec3, id: usize, edge: usize) {
        let cell = self.cell(point);
        self.cells.entry(cell).or_default().push((id, edge));
    }
}

impl Samples {
    /// Every sample standing within [`TOUCHING`] of `eps` of one of another
    /// edge made that one, on every edge holding it, a vertex's own point
    /// aside; whether any was.
    pub(in crate::brep::tessellation) fn join_touches(&mut self, eps: f64) -> bool {
        let mut places = Places::new(eps * TOUCHING);
        let mut met = BTreeSet::new();
        let mut joined = BTreeMap::new();
        for (edge, run) in self.edges.iter().enumerate() {
            for &id in run {
                if self.is_vertex(id) || !met.insert(id) {
                    continue;
                }
                let point = self.points[id];
                match places.found(&self.points, point, edge) {
                    Some(shared) => {
                        joined.insert(id, shared);
                    }
                    None => places.place(point, id, edge),
                }
            }
        }
        for run in &mut self.edges {
            for id in run.iter_mut() {
                *id = *joined.get(id).unwrap_or(id);
            }
            run.dedup();
            let ring = run.first().is_some_and(|&start| start >= self.vertices);
            if ring && run.len() > 1 && run.first() == run.last() {
                run.pop();
            }
        }
        !joined.is_empty()
    }
}

/// The samples standing on the line from `start` to `end` within `near`,
/// further than `eps` from either end, in their order along it.
pub(super) fn on_the_line(
    points: &[DVec3],
    [start, end]: [usize; 2],
    near: f64,
    eps: f64,
) -> Vec<usize> {
    let (from, to) = (points[start], points[end]);
    let length = (to - from).length();
    if length <= 2.0 * eps {
        return Vec::new();
    }
    let along = (to - from) / length;
    let mut on: Vec<(f64, usize)> = points
        .iter()
        .enumerate()
        .filter(|(id, _)| *id != start && *id != end)
        .filter_map(|(id, point)| {
            let t = (*point - from).dot(along);
            let off = (*point - from - along * t).length();
            (t > eps && t < length - eps && off <= near).then_some((t, id))
        })
        .collect();
    on.sort_by(|one, other| one.0.total_cmp(&other.0));
    on.into_iter().map(|(_, id)| id).collect()
}
