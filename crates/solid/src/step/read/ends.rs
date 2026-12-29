//! Which vertices the edges of a solid end at, and which of them are one.
//!
//! OpenCascade gives a circle a vertex of its own on the line two faces touch
//! along, at the very place of the line's: the loops there step from the one to
//! the other with no edge between (#1342). Such a step does not say by itself
//! that the file is wrong as it stands: one beside an edge that parts a wall in
//! two is gone with that edge once the shell is tidied, and the body opens with
//! each vertex kept where the file puts it.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;

/// A face's loops, each use of an edge by the edge's number in the file and
/// whether it runs the file's edge's way.
pub(super) type Bounds = Vec<Vec<(usize, bool)>>;

/// An edge's two vertices, its rank and its point each, its curve and its
/// sense, as the file gives them.
#[derive(Clone)]
pub(super) struct Ends {
    pub edge: usize,
    pub start: (usize, DVec3),
    pub end: (usize, DVec3),
    pub curve: usize,
    pub same_sense: bool,
}

impl Ends {
    /// The ranks of the vertices a use of the edge leaves and reaches.
    fn run(&self, way: bool) -> [usize; 2] {
        let [start, end] = [self.start.0, self.end.0];
        if way { [start, end] } else { [end, start] }
    }
}

/// The edges' ends with one rank given to the two vertices a loop steps
/// between, from the end of an edge to the start of the next, where they stand
/// within `eps`; none where no loop takes such a step. Only a step makes two
/// vertices one: a short edge is run along rather than stepped over, and two
/// loops or two shells touching at a point each close on their own. Vertices
/// stepped between in a chain are joined through the first listed of them: it
/// is from there that the next is measured, and not from its neighbour.
pub(super) fn stepped_over(
    bounds: &[Bounds],
    ends: &BTreeMap<usize, Ends>,
    vertices: &[DVec3],
    eps: f64,
) -> Option<BTreeMap<usize, Ends>> {
    let mut one: Vec<usize> = (0..vertices.len()).collect();
    let first = |one: &[usize], mut vertex: usize| {
        while one[vertex] != vertex {
            vertex = one[vertex];
        }
        vertex
    };
    let mut stepped = false;
    for lap in bounds.iter().flatten() {
        for (&(edge, way), &(next, onward)) in lap.iter().zip(lap.iter().cycle().skip(1)) {
            let [_, left] = ends[&edge].run(way);
            let [reached, _] = ends[&next].run(onward);
            let [left, reached] = [left, reached].map(|vertex| first(&one, vertex));
            if left != reached && vertices[left].distance(vertices[reached]) <= eps {
                one[left.max(reached)] = left.min(reached);
                stepped = true;
            }
        }
    }
    stepped.then(|| {
        let mut ends = ends.clone();
        for ends in ends.values_mut() {
            ends.start.0 = first(&one, ends.start.0);
            ends.end.0 = first(&one, ends.end.0);
        }
        ends
    })
}

/// The vertices two edges or more reach, a seam — an edge one face alone
/// uses, both its ways — not counted: a closed edge keeps such a vertex, where
/// its loops go on to the edges beside it.
pub(super) fn shared(
    sides: &BTreeMap<usize, Vec<usize>>,
    ends: &BTreeMap<usize, Ends>,
) -> BTreeSet<usize> {
    let (mut reached, mut shared) = (BTreeSet::new(), BTreeSet::new());
    for (faces, ends) in sides.values().zip(ends.values()) {
        if matches!(faces[..], [one, other] if one == other) {
            continue;
        }
        for vertex in BTreeSet::from([ends.start.0, ends.end.0]) {
            if !reached.insert(vertex) {
                shared.insert(vertex);
            }
        }
    }
    shared
}
