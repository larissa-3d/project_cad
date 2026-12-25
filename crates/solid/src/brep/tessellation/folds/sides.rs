//! The sides of a face's triangles, kept up to date as they are cut the other
//! way: which triangles stand along one, without trying them all.
//!
//! A side is known by its two corners in the outline, never by their samples:
//! two corners may stand on one sample, at a seam or a pole, and the triangles
//! along the one are no neighbours of those along the other.

use std::collections::{BTreeMap, BTreeSet};

use super::Drawn;

/// Two corners of an outline, the lower first.
type Side = [usize; 2];

pub(super) struct Sides {
    /// The segments of the outline.
    bounds: BTreeSet<Side>,
    along: BTreeMap<Side, Vec<usize>>,
}

fn side([one, other]: [usize; 2]) -> Side {
    [one.min(other), one.max(other)]
}

fn of([a, b, c]: [usize; 3]) -> [Side; 3] {
    [[a, b], [b, c], [c, a]].map(side)
}

impl Sides {
    pub(super) fn of(drawn: &Drawn) -> Sides {
        let segments = drawn.outline.segments.iter();
        let mut sides = Sides {
            bounds: segments.map(|&segment| side(segment)).collect(),
            along: BTreeMap::new(),
        };
        for (at, corners) in drawn.triangles.iter().enumerate() {
            sides.add(at, *corners);
        }
        sides
    }

    /// The sides of a triangle that are no segment of the outline.
    pub(super) fn inner(&self, triangle: [usize; 3]) -> Vec<Side> {
        of(triangle)
            .into_iter()
            .filter(|side| !self.bounds.contains(side))
            .collect()
    }

    /// The first triangle along a side but for `triangle`.
    pub(super) fn beyond(&self, triangle: usize, side: Side) -> Option<usize> {
        let along = self.along.get(&side)?.iter().copied();
        along.filter(|each| *each != triangle).min()
    }

    pub(super) fn replace(&mut self, triangle: usize, was: [usize; 3], now: [usize; 3]) {
        for side in of(was) {
            if let Some(along) = self.along.get_mut(&side) {
                along.retain(|each| *each != triangle);
            }
        }
        self.add(triangle, now);
    }

    fn add(&mut self, triangle: usize, corners: [usize; 3]) {
        for side in of(corners) {
            self.along.entry(side).or_default().push(triangle);
        }
    }
}
