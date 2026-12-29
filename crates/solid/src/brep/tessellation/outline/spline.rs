//! A face of a free form (#1432), laid out in the parameters of its patch and
//! refined there as a ring with holes in its tube is
//! ([`super::central::refinement`]).
//!
//! The parameters are read in cells ([`Bends`]), so that a side as long either
//! way leaves the patch as far. Each sample stands where its nearest place on
//! the patch is, proven to be, and to the bit on a side of the patch it stands
//! on: three samples of one straight side a rounding out of line would be a
//! triangle facing anywhere. A triangle is held to the patch from the places
//! under its corners, never from the corners themselves: what one stands off
//! the patch is the body's, and no cut would bring it nearer.

use std::cell::RefCell;
use std::collections::HashMap;

use glam::{DVec2, DVec3};

use super::super::bends::Bends;
use super::super::sampling::Samples;
use super::super::sweep;
use super::central::refinement::{Lifted, Measured, TIE, refined};
use super::{Outline, laps};
use crate::brep::surface::SplineSurface;
use crate::brep::topology::{Body, FaceId};

/// Under what cosine between a triangle and the patch it is read by the places
/// of its sides rather than along its normal, which then tells nothing: three
/// samples of one arc lie flat in its plane, across the patch.
const LEANING: f64 = 0.5;

/// By how much more than its side on the boundary a triangle may leave the
/// patch, as a share, and be held by it: over the rounding of the two bounds.
const AS_ITS_SIDE: f64 = 1e-6;

struct Chart<'a> {
    bends: Bends<'a>,
    start: DVec2,
    /// Whether the patch is laid a quarter turn round, its longer way along the
    /// chart: the sweep would cut a long strip standing across it in one fan,
    /// whose every triangle reaches over most of the patch.
    turned: bool,
    /// Whether each triangle asked about sags: the refinement asks again of
    /// every one it has each time it has cut some.
    told: RefCell<HashMap<[usize; 3], bool>>,
}

impl Outline {
    /// The face `id` of `patch` laid out, cut and refined within `tolerance`:
    /// the outline, its points inside added to `samples`, and its triangles.
    /// None where the place of a sample is not proven, or the sweep or the
    /// refinement cannot cut it.
    pub(super) fn patched(
        body: &Body,
        samples: &mut Samples,
        id: FaceId,
        patch: &SplineSurface,
        tolerance: f64,
    ) -> Option<(Outline, Vec<[usize; 3]>)> {
        let bends = Bends::of(patch, tolerance);
        let ends = patch.pieces().ends.each_ref();
        let start = DVec2::from(ends.map(|ends| ends[0]));
        let end = DVec2::from(ends.map(|ends| ends[ends.len() - 1]));
        let size = (end - start) / bends.cell;
        let chart = Chart {
            bends,
            start,
            turned: size.y > size.x,
            told: RefCell::default(),
        };
        let eps = body.scale().eps();
        let mut outline = Outline::default();
        for lap in laps(body, samples, id)? {
            let placed: Vec<(DVec2, usize)> = (lap.into_iter())
                .map(|sample| Some((chart.laid(samples.point(sample), eps)?, sample)))
                .collect::<Option<_>>()?;
            outline.close(&placed);
        }
        let swept = sweep::triangles(&outline.points, &outline.segments)?;
        let places: Vec<DVec3> = outline.points.iter().map(|&at| chart.lift(at)).collect();
        let (added, triangles) = refined(
            &chart,
            (&outline.points, &places),
            &outline.segments,
            swept,
            tolerance,
        )?;
        for at in added {
            outline.points.push(at);
            outline.samples.push(samples.added(chart.lift(at)));
        }
        Some((outline, triangles))
    }
}

impl Chart<'_> {
    /// Where the chart holds `point`: on the side of the patch where it stands
    /// within `eps` of it.
    fn laid(&self, point: DVec3, eps: f64) -> Option<DVec2> {
        let patch = self.bends.patch;
        let mut at = patch.nearest(point, f64::INFINITY).ok()??.at;
        let runs = patch.tangents(at);
        for (way, ends) in patch.pieces().ends.iter().enumerate() {
            for end in [ends[0], ends[ends.len() - 1]] {
                if (at[way] - end).abs() * runs[way].length() <= eps {
                    at[way] = end;
                }
            }
        }
        let at = (at - self.start) / self.bends.cell;
        Some(if self.turned { -at.perp() } else { at })
    }

    /// The parameters of the patch a point of the chart stands for.
    fn read(&self, at: DVec2) -> DVec2 {
        let at = if self.turned { at.perp() } else { at };
        self.start + at * self.bends.cell
    }

    /// Whether a triangle faces the inside of the patch where none of its sides
    /// is on the boundary, or leaves the patch by more than the tolerance and
    /// than each of those that are.
    fn leaves(
        &self,
        corners: [usize; 3],
        bounded: &[[usize; 2]],
        (points, places): (&[DVec2], &[DVec3]),
        tolerance: f64,
    ) -> bool {
        let [a, b, c] = corners.map(|id| places[id]);
        let middle = corners.map(|id| points[id]).iter().sum::<DVec2>() / 3.0;
        let normal = self.bends.patch.normal(self.read(middle));
        let (along, across) = (b - a, c - a);
        let square = along.cross(across);
        if bounded.is_empty() && square.dot(normal) < -TIE * along.length() * across.length() {
            return true;
        }
        let facing = (square.try_normalize()).filter(|square| square.dot(normal) >= LEANING);
        let off = |ids: &[usize]| {
            if let Some(facing) = facing {
                let read = || ids.iter().map(|&id| self.read(points[id]));
                let low = read().fold(DVec2::INFINITY, DVec2::min);
                let high = read().fold(DVec2::NEG_INFINITY, DVec2::max);
                return self.bends.off(facing, a, [low, high]);
            }
            let over = ids.len() as f64;
            let flat = ids.iter().map(|&id| places[id]).sum::<DVec3>() / over;
            flat.distance(self.lift(ids.iter().map(|&id| points[id]).sum::<DVec2>() / over))
        };
        let [first, second, third] = corners;
        let sides = [[first, second], [second, third], [third, first]];
        let off_all = match facing {
            Some(_) => off(&corners),
            None => (sides.iter()).fold(off(&corners), |most, side| most.max(off(side))),
        };
        off_all > tolerance
            && (bounded.iter()).all(|side| off_all > off(side) * (1.0 + AS_ITS_SIDE))
    }
}

impl Lifted for Chart<'_> {
    /// A patch has none, and nothing reads it: its triangles are measured.
    fn radius(&self) -> f64 {
        f64::INFINITY
    }

    /// One cell.
    fn even(&self, _: f64) -> f64 {
        1.0
    }

    fn lift(&self, at: DVec2) -> DVec3 {
        self.bends.patch.point(self.read(at))
    }

    fn measured(&self) -> Option<&dyn Measured> {
        Some(self)
    }
}

impl Measured for Chart<'_> {
    fn sags(
        &self,
        corners: [usize; 3],
        bounded: &[[usize; 2]],
        read: (&[DVec2], &[DVec3]),
        tolerance: f64,
    ) -> bool {
        *(self.told.borrow_mut().entry(corners))
            .or_insert_with(|| self.leaves(corners, bounded, read, tolerance))
    }

    /// `point` within the circle of the triangle on the chart, by more than a
    /// [`TIE`].
    fn beyond(&self, corners: [usize; 3], point: usize, points: &[DVec2]) -> bool {
        let [a, b, x] = corners.map(|id| points[id] - points[point]);
        let lift = |at: DVec2| at.length_squared();
        let circle = a.perp_dot(b) * lift(x) + b.perp_dot(x) * lift(a) + x.perp_dot(a) * lift(b);
        let size = a.length() * b.length() * x.length();
        circle > TIE * size * a.length().max(b.length()).max(x.length())
    }

    fn area(&self, corners: [usize; 3], points: &[DVec2]) -> f64 {
        let [a, b, c] = corners.map(|id| points[id]);
        (b - a).perp_dot(c - a).abs() / 2.0
    }

    /// In cells: the longest way across space may be one the patch runs
    /// straight along.
    fn length(&self, [one, other]: [usize; 2], (points, _): (&[DVec2], &[DVec3])) -> f64 {
        points[one].distance(points[other])
    }
}
