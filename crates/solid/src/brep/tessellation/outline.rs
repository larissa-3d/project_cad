//! A face's loops laid out in its surface's parameters, the region on the
//! left of every segment: what the sweep cuts.

mod central;
mod charted;
mod columns;
mod cone;
mod cylinder;
mod knife;
mod pierced;
mod round;
mod spline;
mod strips;
mod touched;
mod tunnelled;

use std::collections::BTreeMap;

use glam::DVec2;

use super::sampling::{Rounded, Samples, divisions_in};
use super::sweep;
use crate::brep::curve::Curve;
use crate::brep::surface::Surface;
use crate::brep::topology::{Body, FaceId};
pub(in crate::brep) use central::FRONT;

/// Points of the parameters, each standing for a sample, and the segments
/// between them. A face of a sphere or a torus is cut in strips between the
/// rows of its grid, each strip's segments swept alone ([`round`]); any
/// other face is one region, swept whole.
#[derive(Default)]
pub(super) struct Outline {
    pub(super) points: Vec<DVec2>,
    pub(super) samples: Vec<usize>,
    pub(super) segments: Vec<[usize; 2]>,
    at: BTreeMap<[u64; 2], usize>,
    /// The segments closing a face cut open at an angle, along both edges of
    /// the turn: what a round splits at its rows.
    walls: Vec<usize>,
    /// The segments of each strip of a round's face, none for a face swept
    /// whole.
    strips: Vec<Vec<usize>>,
}

impl Outline {
    /// The outline of a face and its triangles. A face of a sphere its
    /// `(θ, φ)` chart cannot lay out, for whatever reason, is laid out and
    /// cut on a chart of its own ([`central`]), with points added inside it,
    /// unless one stands outside the chords of a wall the face meets at a
    /// knife edge ([`knife::within_the_walls`]); or, with a circle of
    /// another axis, as [`charted`] lays it, and
    /// failing those as [`pierced`] does; one the chart lays out is cut there
    /// or not at all. A face of a ring its chart cannot lay out is laid out
    /// as [`tunnelled`] lays a ring with holes in its tube, and one of a free
    /// form as [`spline`] does. None when the face can be neither laid out nor
    /// cut, is a round one a free form bounds, or has an edge given up.
    pub(super) fn cut_of(
        body: &Body,
        samples: &mut Samples,
        id: FaceId,
        tolerance: f64,
    ) -> Option<(Outline, Vec<[usize; 3]>)> {
        let mut edges = body.face(id).loops.iter().flatten();
        if edges.any(|coedge| {
            body.edge(coedge.edge).ends.is_some() && samples.edge(coedge.edge).is_empty()
        }) {
            return None;
        }
        let surface = body.surface(body.face(id).surface);
        if let Surface::Spline(patch) = surface {
            return Outline::patched(body, samples, id, patch, tolerance);
        }
        if !matches!(surface, Surface::Plane(_)) && is_bounded_by_a_free_form(body, id) {
            return None;
        }
        if let Some(outline) = Outline::of(body, samples, id, tolerance) {
            let cut = outline.cut()?;
            return Some((outline, cut));
        }
        let face = body.face(id);
        let sphere = match body.surface(face.surface) {
            Surface::Sphere(sphere) => sphere,
            Surface::Torus(torus) => {
                return Outline::tunnelled(body, samples, id, torus, tolerance);
            }
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Spline(_) => {
                return None;
            }
        };
        let from = samples.count();
        Outline::central(sphere, samples, &laps(body, samples, id)?, tolerance)
            .filter(|(outline, _)| {
                knife::within_the_walls(body, samples, id, (&outline.samples, from))
            })
            .or_else(|| Outline::about(body, samples, id, sphere, tolerance))
            .or_else(|| Outline::charted(body, samples, id, sphere, tolerance))
            .or_else(|| Outline::pierced(body, samples, id, sphere, tolerance))
    }

    /// The outline of a face, turned when the face is flipped so that its
    /// region is on the left in the surface's own parameters. None when the
    /// face cannot be laid out.
    pub(super) fn of(
        body: &Body,
        samples: &mut Samples,
        face: FaceId,
        tolerance: f64,
    ) -> Option<Outline> {
        let laps = laps(body, samples, face)?;
        let face = body.face(face);
        let mut outline = Outline::default();
        match body.surface(face.surface) {
            Surface::Spline(_) => return None,
            Surface::Plane(plane) => {
                for lap in laps {
                    let placed: Vec<(DVec2, usize)> = lap
                        .into_iter()
                        .map(|id| (plane.parameters(samples.point(id)), id))
                        .collect();
                    outline.close(&placed);
                }
            }
            Surface::Cylinder(cylinder) => {
                let steps = divisions_in(cylinder.radius, tolerance, samples.span);
                outline.round(cylinder, samples, &laps, steps)?;
            }
            Surface::Cone(cone) => {
                let steps = samples.steps(face.surface)?;
                let apex = face.poles.first().map(|vertex| vertex.0 as usize);
                let eps = body.scale().eps();
                outline.conical(cone, samples, &laps, steps, apex, eps)?;
            }
            Surface::Sphere(_) | Surface::Torus(_) => {
                let round = Rounded::of(body.surface(face.surface))?;
                let steps = samples.steps(face.surface)?;
                let rows = samples.rows(face.surface)?;
                outline.rounded(body, samples, face, &round, &laps, (steps, rows))?;
            }
            Surface::Elliptic(wall) => {
                let steps = divisions_in(wall.major, tolerance, samples.span);
                let raws: Vec<Vec<DVec2>> = laps
                    .iter()
                    .map(|ids| {
                        ids.iter()
                            .map(|id| wall.parameters(samples.point(*id)))
                            .collect()
                    })
                    .collect();
                outline.round_laid(&raws, &laps, steps, |id| !samples.is_vertex(id))?;
            }
        }
        Some(outline)
    }

    /// The triangles of the region, by the index of their corners: one sweep
    /// of the whole, or one of each strip of a round's face. None when a
    /// region cannot be swept.
    pub(super) fn cut(&self) -> Option<Vec<[usize; 3]>> {
        if self.strips.is_empty() {
            return sweep::triangles(&self.points, &self.segments);
        }
        let mut triangles = Vec::new();
        for strip in &self.strips {
            let mut local: Vec<usize> = strip
                .iter()
                .flat_map(|&segment| self.segments[segment])
                .collect();
            local.sort_unstable();
            local.dedup();
            let points: Vec<DVec2> = local.iter().map(|&point| self.points[point]).collect();
            let segments: Vec<[usize; 2]> = strip
                .iter()
                .map(|&segment| {
                    let [from, to] = self.segments[segment];
                    Some([
                        local.binary_search(&from).ok()?,
                        local.binary_search(&to).ok()?,
                    ])
                })
                .collect::<Option<_>>()?;
            let cut = sweep::triangles(&points, &segments)?;
            triangles.extend(
                cut.into_iter()
                    .map(|corners| corners.map(|corner| local[corner])),
            );
        }
        Some(triangles)
    }

    /// The point at `at` standing for sample `id`, made once.
    fn point(&mut self, at: DVec2, id: usize) -> usize {
        *self
            .at
            .entry([at.x.to_bits(), at.y.to_bits()])
            .or_insert_with(|| {
                self.points.push(at);
                self.samples.push(id);
                self.points.len() - 1
            })
    }

    /// A chain of points, each joined to the next.
    fn chain(&mut self, placed: &[(DVec2, usize)]) {
        let ids: Vec<usize> = placed.iter().map(|(at, id)| self.point(*at, *id)).collect();
        for pair in ids.windows(2) {
            self.segments.push([pair[0], pair[1]]);
        }
    }

    /// A loop of points, the last joined back to the first.
    fn close(&mut self, placed: &[(DVec2, usize)]) {
        if let Some(first) = placed.first() {
            let mut round = placed.to_vec();
            round.push(*first);
            self.chain(&round);
        }
    }
}

/// Whether an edge of a face is a free form, which is not sampled on the grid of
/// a round surface: a triangle of one could reach over more than a step of it.
fn is_bounded_by_a_free_form(body: &Body, face: FaceId) -> bool {
    (body.face(face).loops.iter().flatten())
        .any(|coedge| matches!(body.curve(body.edge(coedge.edge).curve), Curve::Spline(_)))
}

/// The samples of each loop of a face, in the way the loop runs, turned when
/// the face is flipped. None when a loop has fewer than two.
fn laps(body: &Body, samples: &Samples, face: FaceId) -> Option<Vec<Vec<usize>>> {
    let face = body.face(face);
    let laps: Vec<Vec<usize>> = face
        .loops
        .iter()
        .map(|lap| {
            let mut ids = Vec::new();
            for coedge in lap {
                let along = samples.edge(coedge.edge);
                let closed = body.edge(coedge.edge).ends.is_none();
                let run: Vec<usize> = if coedge.forward {
                    along.to_vec()
                } else {
                    along.iter().rev().copied().collect()
                };
                let kept = if closed { run.len() } else { run.len() - 1 };
                ids.extend(&run[..kept]);
            }
            if face.flipped {
                ids.reverse();
            }
            ids
        })
        .collect();
    (!laps.iter().any(|lap| lap.len() < 2)).then_some(laps)
}

#[cfg(test)]
mod tests;
