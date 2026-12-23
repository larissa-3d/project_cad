//! Whether a whole surface passes through itself: every two of its triangles
//! near each other weighed. The one definition a drawing is cut again by
//! (`brep/tessellation.rs`) and the rules' `uncrossed` reads.

use glam::DVec3;

use super::{Facet, Lines, NEAR, Pair, Triangle, clear, measured, reach, sliver};

pub(crate) mod pairs;

use pairs::{fans, for_each_pair_near};

/// The first two of `triangles`, by their index, of which one crosses the
/// other or lies on it; none when the surface never passes through itself.
///
/// Faces may meet along the edges and corners they share, and a corner may lie
/// partway along a neighbour's edge. What they may not do is meet anywhere
/// else: a face whose inside is crossed by another face — whichever triangle
/// the crossing lands on — and two faces lying on each other over some area.
/// Nor may the surface pass through itself along a line of edges, which no two
/// faces show on their own: see [`Lines::passed`].
///
/// Within [`NEAR`] of the solid's reach counts as meeting: a crossing shorter
/// than that, or an overlap thinner, is what rounding leaves where a cut
/// passed, not a surface passing through itself.
pub(crate) fn first_crossing(triangles: &[Triangle]) -> Option<Pair> {
    let room = NEAR * reach(triangles);
    let mut faces = Vec::with_capacity(triangles.len());
    for (index, corners) in triangles.iter().enumerate() {
        if !sliver(corners, room) {
            faces.push(Face::of(index, corners));
        }
    }
    let mut found = Found::default();
    for (one, other) in fans(&mut faces, room) {
        found
            .lines
            .share_edges(faces[one].indexed(), faces[other].indexed(), room);
    }
    for_each_pair_near(&faces, room, |one, other| found.weigh(one, other, room));
    found.first(triangles, room)
}

/// Faces found crossing, and faces lying along another's edge, left for later.
#[derive(Default)]
struct Found {
    crossings: Vec<Pair>,
    lines: Lines,
}

impl Found {
    /// Weighs two faces against each other, both ways round. Faces with every
    /// corner more than `room` to one side of the other's plane cannot meet,
    /// and two abutting, as most near each other do, meet along their edge
    /// alone.
    fn weigh(&mut self, one: &Face, other: &Face, room: f64) {
        if self.lines.abut(one.indexed(), other.indexed()) {
            return;
        }
        let (over_one, over_other) = (
            one.facet.heights(&other.facet),
            other.facet.heights(&one.facet),
        );
        if clear(over_one, room) || clear(over_other, room) {
            return;
        }
        if measured(&one.facet, &other.facet, over_one, over_other, room) {
            self.crossings.push((one.index, other.index));
        }
        let over = [over_one, over_other];
        self.lines.weigh(one.indexed(), other.indexed(), over, room);
    }

    /// The first two faces, by index, found to cross.
    fn first(mut self, triangles: &[Triangle], room: f64) -> Option<Pair> {
        let ordered = |(one, other): Pair| (one.min(other), one.max(other));
        let passed = self.lines.passed(triangles, room);
        self.crossings.into_iter().chain(passed).map(ordered).min()
    }
}

/// A triangle by its index among the faces, with its box and its fans.
pub(crate) struct Face {
    pub(crate) index: usize,
    facet: Facet,
    pub(crate) bounds: [DVec3; 2],
    /// The fan round each corner this face belongs to, from one; none is nought.
    pub(crate) fans: [usize; 3],
}

impl Face {
    pub(crate) fn of(index: usize, corners: &Triangle) -> Self {
        let [a, b, c] = *corners;
        Self {
            index,
            facet: Facet::of(corners),
            bounds: [a.min(b).min(c), a.max(b).max(c)],
            fans: [0; 3],
        }
    }

    fn indexed(&self) -> (usize, &Facet) {
        (self.index, &self.facet)
    }

    pub(crate) fn span(&self, way: DVec3) -> [f64; 2] {
        let [a, b, c] = self.facet.corners.map(|corner| corner.dot(way));
        [a.min(b).min(c), a.max(b).max(c)]
    }
}
