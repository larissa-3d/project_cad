//! A face of a ring torus bounded by the loops a cylinder bores its tube along
//! (#624) alone: a whole ring with holes in its tube, which the strips cannot
//! cut, the loops running along no line of the chart.
//!
//! It is laid out in the torus's own `(θ, φ)`: the whole window of the chart,
//! opened at an angle of the grid no hole comes within a step of and walled
//! there on lattice points of its rows, closed along the cut on lattice points
//! of its angles — the two walls, a turn apart, and the window's top and bottom
//! standing for the same points — and each hole's samples where they are read.
//! Then it is swept and refined as the central chart is
//! ([`super::central::refinement`]), each point added lifted onto the torus
//! from `(θ, φ)`, a triangle read against the torus by how far the middles of
//! its sides and its own middle stand from it — once its sides reach no further
//! on the chart than the tube's radius — and a side cut the other way where the
//! point across it stands within the circle of the triangle on the chart, its
//! lengths read about the turn and along the meridian as the torus has them
//! along the middle of its tube.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};

use super::super::sampling::{Rounded, Samples, rows};
use super::super::sweep;
use super::central::refinement::{Lifted, Measured, TIE, refined, sorted};
use super::cylinder::CLEAR;
use super::strips::Lattice;
use super::{Outline, laps};
use crate::brep::curve::{Curve, Wall};
use crate::brep::surface::Torus;
use crate::brep::topology::{Body, FaceId};

/// Samples placed on the chart, each with the point that stands for it.
type Placed = Vec<(DVec2, usize)>;

impl Outline {
    /// The face `id` of `torus` laid out in its `(θ, φ)`, cut and refined
    /// within `tolerance`: the outline, its points inside added to
    /// `samples`, and its triangles. None for a face of a torus no ring, one
    /// holding a pole, one with an edge other than a whole loop a cylinder
    /// bores the tube along or a plane cuts it along, one whose loops are
    /// neither all holes nor two ovals winding round the tube, one no grid
    /// angle stands clear of the holes at, and one the sweep or the
    /// refinement cannot cut.
    pub(super) fn tunnelled(
        body: &Body,
        samples: &mut Samples,
        id: FaceId,
        torus: &Torus,
        tolerance: f64,
    ) -> Option<(Outline, Vec<[usize; 3]>)> {
        let face = body.face(id);
        let eps = body.scale().eps();
        if !face.poles.is_empty() || torus.center.y <= torus.radius || face.loops.is_empty() {
            return None;
        }
        for coedge in face.loops.iter().flatten() {
            let edge = body.edge(coedge.edge);
            match body.curve(edge.curve) {
                Curve::Meet(meet)
                    if edge.ends.is_none()
                        && meet.own(&Wall::Torus(*torus), eps) == Some(false) => {}
                Curve::Line(_)
                | Curve::Circle(_)
                | Curve::Meet(_)
                | Curve::Conic(_)
                | Curve::Spline(_) => {
                    return None;
                }
            }
        }
        let round = Rounded::Torus(*torus);
        let grid = (samples.steps(face.surface)?, samples.rows(face.surface)?);
        let mut lattice = Lattice::new(round, grid.0, grid.1, &[], eps / torus.radius);
        let ids = laps(body, samples, id)?;
        let laps: Vec<Placed> = ids.iter().map(|lap| read(torus, samples, lap)).collect();
        let winding = laps.iter().filter(|lap| span(lap) > PI).count();
        let mut outline = Outline::default();
        match (winding, laps.len()) {
            (0, _) => outline.holed(samples, &mut lattice, &laps)?,
            (2, 2) => outline.banded(samples, (&mut lattice, torus), &ids)?,
            _ => return None,
        }
        let swept = sweep::triangles(&outline.points, &outline.segments)?;
        let places: Vec<DVec3> = (outline.samples.iter())
            .map(|&sample| samples.point(sample))
            .collect();
        let (added, triangles) = refined(
            torus,
            (&outline.points, &places),
            &outline.segments,
            swept,
            tolerance,
        )?;
        for at in added {
            outline.points.push(at);
            outline.samples.push(samples.added(torus.point(at)));
        }
        Some((outline, triangles))
    }

    /// The whole window of the chart, opened at an angle of the grid no hole
    /// comes within a step of and walled there on lattice points of its
    /// rows, closed along the cut on lattice points of its angles, each hole
    /// shifted by whole turns about the axis into the window.
    fn holed(
        &mut self,
        samples: &mut Samples,
        lattice: &mut Lattice,
        holes: &[Placed],
    ) -> Option<()> {
        let (steps, step) = (lattice.steps as i64, TAU / lattice.steps as f64);
        let top = lattice.round.cut()?;
        let bottom = top - TAU;
        let spans: Vec<[f64; 2]> = holes
            .iter()
            .map(|hole| {
                hole.iter().fold(
                    [f64::INFINITY, f64::NEG_INFINITY],
                    |[low, high], (at, _)| [low.min(at.x), high.max(at.x)],
                )
            })
            .collect();
        let opening = (0..steps).find(|&rank| {
            let angle = step * rank as f64;
            spans
                .iter()
                .all(|[low, high]| (angle - (low - step)).rem_euclid(TAU) > high - low + 2.0 * step)
        })?;
        let open = step * opening as f64;
        let levels = rows(lattice.rows, bottom, top, &[], lattice.room);
        let mut around: Placed = Vec::new();
        for rank in 0..steps {
            let sample = lattice.sample(samples, opening + rank, bottom);
            around.push((DVec2::new(open + step * rank as f64, bottom), sample));
        }
        for &phi in [bottom].iter().chain(&levels) {
            let sample = lattice.sample(samples, opening, phi);
            around.push((DVec2::new(open + TAU, phi), sample));
        }
        for rank in (1..=steps).rev() {
            let sample = lattice.sample(samples, opening + rank, top);
            around.push((DVec2::new(open + step * rank as f64, top), sample));
        }
        for &phi in [top].iter().chain(levels.iter().rev()) {
            let sample = lattice.sample(samples, opening, phi);
            around.push((DVec2::new(open, phi), sample));
        }
        self.close(&around);
        for (hole, [low, _]) in holes.iter().zip(&spans) {
            let shift = TAU * ((open - low) / TAU).ceil();
            let placed: Placed = hole
                .iter()
                .map(|&(at, sample)| (at + DVec2::X * shift, sample))
                .collect();
            self.close(&placed);
        }
        Some(())
    }

    /// The band between two ovals winding round the tube, a plane's at a
    /// slant (#624), as `Outline::wound` lays the band between two whole
    /// meridians: the oval running up the meridian is the wall on the right,
    /// since the face lies on its left, each wall from its sample on the cut
    /// at the window's bottom to the same at its top; and the band closed
    /// along the cut on lattice points of its angles. None where an oval has
    /// no sample on the cut, or the two do not stand apart there.
    fn banded(
        &mut self,
        samples: &mut Samples,
        (lattice, torus): (&mut Lattice, &Torus),
        ovals: &[Vec<usize>],
    ) -> Option<()> {
        let step = TAU / lattice.steps as f64;
        let top = lattice.round.cut()?;
        let bottom = top - TAU;
        let on_the_cut = |phi: f64| ((phi - top + PI).rem_euclid(TAU) - PI).abs() <= lattice.room;
        let mut walls: Vec<(bool, f64, Placed)> = Vec::new();
        for oval in ovals {
            let start = oval
                .iter()
                .position(|&sample| on_the_cut(torus.parameters(samples.point(sample)).y))?;
            let mut turned = oval.clone();
            turned.rotate_left(start);
            let placed = read(torus, samples, &turned);
            let first = *placed.first()?;
            let up = placed.get(1)?.0.y > first.0.y;
            let (from, to) = if up { (bottom, top) } else { (top, bottom) };
            let mut wall: Placed = placed
                .iter()
                .map(|&(at, sample)| (at - first.0 + DVec2::Y * from, sample))
                .collect();
            wall[0].0.y = from;
            wall.push((DVec2::new(0.0, to), first.1));
            walls.push((up, first.0.x, wall));
        }
        let [one, other] = &walls[..] else {
            return None;
        };
        if one.0 == other.0 {
            return None;
        }
        let (right, left) = if one.0 { (one, other) } else { (other, one) };
        let right_theta = right.1;
        let left_theta = right_theta - (right_theta - left.1).rem_euclid(TAU);
        if right_theta - left_theta <= CLEAR {
            return None;
        }
        let laid = |wall: &[(DVec2, usize)], theta: f64| {
            wall.iter()
                .map(move |&(at, sample)| (at + DVec2::X * theta, sample))
                .collect::<Vec<_>>()
        };
        let ranks = ((left_theta + CLEAR) / step).ceil() as i64
            ..=((right_theta - CLEAR) / step).floor() as i64;
        let mut around: Placed = Vec::new();
        for rank in ranks.clone() {
            let sample = lattice.sample(samples, rank, bottom);
            around.push((DVec2::new(step * rank as f64, bottom), sample));
        }
        around.extend(laid(&right.2, right_theta));
        for rank in ranks.rev() {
            let sample = lattice.sample(samples, rank, top);
            around.push((DVec2::new(step * rank as f64, top), sample));
        }
        around.extend(laid(&left.2, left_theta));
        self.close(&around);
        Some(())
    }
}

/// The samples of a loop where the torus reads them, the angle about the
/// axis and the angle along the meridian each unwrapped along the loop.
fn read(torus: &Torus, samples: &Samples, lap: &[usize]) -> Placed {
    let mut last: Option<DVec2> = None;
    lap.iter()
        .map(|&sample| {
            let raw = torus.parameters(samples.point(sample));
            let at = last.map_or(raw, |last| raw + TAU * ((last - raw) / TAU).round());
            last = Some(at);
            (at, sample)
        })
        .collect()
}

/// How far along the meridian the placed samples of a loop span.
fn span(placed: &[(DVec2, usize)]) -> f64 {
    let (low, high) = placed.iter().fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(low, high), (at, _)| (low.min(at.y), high.max(at.y)),
    );
    high - low
}

impl Lifted for Torus {
    fn radius(&self) -> f64 {
        self.radius
    }

    fn lift(&self, at: DVec2) -> DVec3 {
        self.point(at)
    }

    fn measured(&self) -> Option<&dyn Measured> {
        Some(self)
    }
}

impl Measured for Torus {
    /// Reaching further on the chart than the tube's radius along any side
    /// inside the face, the angle about the axis read at the crest: a
    /// triangle of the sweep across the window, whose corners may stand for
    /// one point; a side on the boundary, which no cut parts, is the
    /// sampling's. Facing
    /// against the torus's normal where its middle on the chart is lifted
    /// to, by more than a [`TIE`]. Or standing further from the torus, at
    /// its middle or at the middle of a side, than `tolerance` and than the
    /// chords of its sides on the boundary do.
    fn sags(
        &self,
        corners: [usize; 3],
        bounded: &[[usize; 2]],
        (points, places): (&[DVec2], &[DVec3]),
        tolerance: f64,
    ) -> bool {
        let scale = DVec2::new(self.center.y + self.radius, self.radius);
        let sides = [0, 1, 2].map(|side| sorted([corners[side], corners[(side + 1) % 3]]));
        let far = |[one, other]: &[usize; 2]| {
            ((points[*one] - points[*other]) * scale).length() > self.radius
                && !bounded.iter().any(|side| sorted(*side) == [*one, *other])
        };
        if sides.iter().any(far) {
            return true;
        }
        let [a, b, c] = corners.map(|id| places[id]);
        let middle = corners.map(|id| points[id]).iter().sum::<DVec2>() / 3.0;
        let (along, across) = (b - a, c - a);
        if bounded.is_empty()
            && along.cross(across).dot(self.normal(middle))
                < -TIE * along.length() * across.length()
        {
            return true;
        }
        let off = |ids: &[usize]| {
            let flat = ids.iter().map(|&id| places[id]).sum::<DVec3>() / ids.len() as f64;
            self.distance(flat).abs()
        };
        let allowed = bounded
            .iter()
            .map(|side| off(&sorted(*side)))
            .fold(tolerance, f64::max);
        sides
            .iter()
            .map(|side| off(side))
            .fold(off(&corners), f64::max)
            > allowed
    }

    /// `point` within the circle of the triangle on the chart, by more than
    /// a [`TIE`], the angle about the axis read at the distance from it the
    /// four points stand at on average and the angle along the meridian at
    /// the tube's radius: one measure for the two ways the side may run, so
    /// that no side is cut back the way it was.
    fn beyond(&self, corners: [usize; 3], point: usize, points: &[DVec2]) -> bool {
        let [a, b, x, y] = [corners[0], corners[1], corners[2], point].map(|id| points[id]);
        let phi = (a.y + b.y + x.y + y.y) / 4.0;
        let scale = DVec2::new(self.center.y + self.radius * phi.cos(), self.radius);
        let [a, b, x] = [a, b, x].map(|at| (at - y) * scale);
        let lift = |at: DVec2| at.length_squared();
        let circle = a.perp_dot(b) * lift(x) + b.perp_dot(x) * lift(a) + x.perp_dot(a) * lift(b);
        let size = a.length() * b.length() * x.length();
        circle > TIE * size * a.length().max(b.length()).max(x.length())
    }

    /// The area the triangle covers on the chart, at the widest the torus
    /// stands from its axis and the tube's radius.
    fn area(&self, corners: [usize; 3], points: &[DVec2]) -> f64 {
        let [a, b, c] = corners.map(|id| points[id]);
        (b - a).perp_dot(c - a).abs() / 2.0 * (self.center.y + self.radius) * self.radius
    }
}
