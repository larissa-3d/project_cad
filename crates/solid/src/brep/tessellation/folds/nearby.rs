//! The boxes of a body's triangles nested by halves, kept up to date as
//! triangles are cut the other way: which triangles stand near one, without
//! trying them all.

use std::ops::Range;

use glam::DVec3;

use super::At;

/// The lowest and the highest corner of a box.
pub(super) type Bounds = [DVec3; 2];

/// The most triangles to a leaf.
const LEAF: usize = 8;

/// The box no other meets: that of a triangle that is not drawn.
const NOWHERE: Bounds = [DVec3::INFINITY, DVec3::NEG_INFINITY];

pub(super) struct Nearby {
    /// Every triangle, drawing by drawing, and its box: its rank here is what
    /// the rest know it by.
    ats: Vec<At>,
    boxes: Vec<Bounds>,
    /// The rank of the first triangle of each drawing.
    firsts: Vec<usize>,
    /// The ranks, those of a node in one run.
    order: Vec<usize>,
    /// The leaf each triangle is in.
    leaves: Vec<usize>,
    /// The nodes, the one holding all the others first.
    nodes: Vec<Node>,
}

struct Node {
    bounds: Bounds,
    run: Range<usize>,
    above: usize,
    halves: Option<[usize; 2]>,
}

fn around([low, high]: Bounds, [from, to]: Bounds) -> Bounds {
    [low.min(from), high.max(to)]
}

fn meet([low, high]: Bounds, [from, to]: Bounds) -> bool {
    low.cmple(to).all() && from.cmple(high).all()
}

impl Nearby {
    /// The boxes of the triangles of each drawing, none for one not drawn.
    pub(super) fn of(drawings: impl Iterator<Item = Vec<Option<Bounds>>>) -> Nearby {
        let (mut ats, mut boxes, mut firsts) = (Vec::new(), Vec::new(), Vec::new());
        for (drawing, triangles) in drawings.enumerate() {
            firsts.push(boxes.len());
            for (triangle, bounds) in triangles.into_iter().enumerate() {
                ats.push((drawing, triangle));
                boxes.push(bounds.unwrap_or(NOWHERE));
            }
        }
        let count = boxes.len();
        let mut nearby = Nearby {
            ats,
            boxes,
            firsts,
            order: (0..count).collect(),
            leaves: vec![0; count],
            nodes: Vec::new(),
        };
        nearby.split(0..count, 0);
        nearby
    }

    /// Lays the node of a run of the order, and those under it: its rank.
    fn split(&mut self, run: Range<usize>, above: usize) -> usize {
        let node = self.nodes.len();
        self.nodes.push(Node {
            bounds: self.bounds_of(&run),
            run: run.clone(),
            above,
            halves: None,
        });
        if run.len() <= LEAF {
            for rank in &self.order[run] {
                self.leaves[*rank] = node;
            }
            return node;
        }
        let boxes = &self.boxes;
        let middle = |rank: usize| {
            let [low, high] = boxes[rank];
            if low.x > high.x {
                DVec3::ZERO
            } else {
                (low + high) / 2.0
            }
        };
        let ranks = &mut self.order[run.clone()];
        let [low, high] = ranks
            .iter()
            .fold(NOWHERE, |bounds, rank| around(bounds, [middle(*rank); 2]));
        let axis = (high - low).max_position();
        let half = ranks.len() / 2;
        ranks.select_nth_unstable_by(half, |one, other| {
            middle(*one)[axis].total_cmp(&middle(*other)[axis])
        });
        let half = run.start + half;
        let halves = [run.start..half, half..run.end].map(|run| self.split(run, node));
        self.nodes[node].halves = Some(halves);
        node
    }

    fn bounds_of(&self, run: &Range<usize>) -> Bounds {
        let ranks = self.order[run.clone()].iter();
        ranks.fold(NOWHERE, |bounds, rank| around(bounds, self.boxes[*rank]))
    }

    /// Gives a triangle another box, none once it is not drawn.
    pub(super) fn moved(&mut self, (drawing, triangle): At, to: Option<Bounds>) {
        let rank = self.firsts[drawing] + triangle;
        self.boxes[rank] = to.unwrap_or(NOWHERE);
        let mut node = self.leaves[rank];
        loop {
            self.nodes[node].bounds = match self.nodes[node].halves {
                Some([one, other]) => around(self.nodes[one].bounds, self.nodes[other].bounds),
                None => self.bounds_of(&self.nodes[node].run),
            };
            if node == 0 {
                return;
            }
            node = self.nodes[node].above;
        }
    }

    /// The triangles whose box meets `bounds`, drawing by drawing, in the order
    /// they have there: the folds act on the first they find.
    pub(super) fn near(&self, bounds: Bounds) -> Vec<At> {
        let mut found: Vec<usize> = Vec::new();
        let mut pending = vec![0];
        while let Some(node) = pending.pop() {
            let node = &self.nodes[node];
            if !meet(bounds, node.bounds) {
                continue;
            }
            if let Some(halves) = node.halves {
                pending.extend(halves);
            } else {
                let ranks = self.order[node.run.clone()].iter();
                found.extend(ranks.filter(|rank| meet(bounds, self.boxes[**rank])));
            }
        }
        found.sort_unstable();
        found.into_iter().map(|rank| self.ats[rank]).collect()
    }
}
