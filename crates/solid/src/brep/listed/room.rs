//! Whether a slack would take two places of a body for one (#1290). A body
//! read from a file is laid at the slack its corners ask for, and there two
//! places nearer one another than the slack are one: a ledge or a wall as thin
//! as a corner is off would be lost, the body opening whole without it. So the
//! body is asked, laid at the tolerance of its reach alone, whether two of its
//! places leave each other less room than that.
//!
//! Where two boundaries pass close by one another they do so at a corner, along
//! an edge, or where one bulges: what is measured is every two corners, every
//! corner and every edge, every two edges, and every corner, edge and bulge of
//! a sphere or a torus against every face it stands over — any curve against
//! any curve or surface, wherever along it they are nearest. An edge leaving
//! the face it stands over passes over an edge of that face, which is measured
//! with it.
//!
//! Not seen:
//! - two edges, or an edge and a face, that meet at a corner: a fold or a wedge
//!   flatter than the slack along all of its length is lost;
//! - two faces nearest one another away from every edge and bulge of both, as
//!   two bores crossing a hair apart: they stay two surfaces whatever the
//!   slack, and nothing is lost of either;
//! - one edge or one face across itself, a hole narrower than the slack;
//! - a face an edge passes over within a thirty-second of its length, between
//!   two of the places it is read at;
//! - two places far apart whose surfaces are nearly one, as two pads of which
//!   one stands higher by less than the slack: they are laid on one surface;
//! - a feature thinner than the hair, twenty billionths of the reach, by
//!   design: two walls that near one another are laid as one on a part whose
//!   corners are right too. The file opens with the feature on it, or is
//!   refused for a face it turns inside out, and a step on the body takes the
//!   feature's two sides for one: a ledge is gone from what is made, by no more
//!   matter than the hair over it, a slit or a wall declines the step, and a
//!   wall between two hollows may be left with no thickness, its two faces one
//!   on the other.

use std::collections::BTreeSet;

use glam::DVec3;

use crate::brep::domain::{Domain, Location};
use crate::brep::stretch::Stretch;
use crate::brep::surface::Surface;
use crate::brep::topology::{Body, EdgeId, FaceId, VertexId};

/// An edge, the corners it ends at and the box round it.
struct Side {
    id: EdgeId,
    ends: Vec<VertexId>,
    stretch: Stretch,
    boxed: [DVec3; 2],
}

/// A face, the edges and the corners of its boundary, the poles it holds among
/// them, and the box round it.
struct Wall<'a> {
    surface: &'a Surface,
    domain: Domain<'a>,
    edges: BTreeSet<EdgeId>,
    corners: BTreeSet<VertexId>,
    bulges: Vec<DVec3>,
    boxed: [DVec3; 2],
    eps: f64,
}

impl Wall<'_> {
    fn of(body: &Body, id: FaceId) -> Wall<'_> {
        let face = body.face(id);
        let edges: BTreeSet<EdgeId> = (face.loops.iter().flatten())
            .map(|coedge| coedge.edge)
            .collect();
        let corners = (edges.iter())
            .flat_map(|&edge| body.edge(edge).ends.into_iter().flatten())
            .chain(face.poles.iter().copied())
            .collect();
        Wall {
            surface: body.surface(face.surface),
            domain: body.domain(id),
            edges,
            corners,
            bulges: body.bulges_held(id),
            boxed: body.boxed(id, 0.0),
            eps: body.scale().eps(),
        }
    }

    /// How far `point` stands off the face it stands over, and endlessly far
    /// from one it stands beside; past `near` it is read off the surface
    /// alone.
    fn under(&self, point: DVec3, near: f64) -> f64 {
        let off = self.surface.distance(point).abs();
        let beside = || {
            let foot = self.surface.parameters(point);
            self.domain.locate(foot, self.eps) == Ok(Location::Outside)
        };
        if off <= near && beside() {
            f64::INFINITY
        } else {
            off
        }
    }
}

/// The boundary of a body, and how near one another two of its places crowd.
struct Room<'a> {
    corners: Vec<(VertexId, DVec3)>,
    sides: Vec<Side>,
    walls: Vec<Wall<'a>>,
    hair: f64,
    near: f64,
}

impl Body {
    /// Whether two places of the body stand nearer one another than `near`,
    /// and further than the hair the kernel lays two walls a hair apart as one
    /// within: nearer than that they touch.
    pub(super) fn crowded(&self, near: f64) -> bool {
        let sides = (self.edge_ids()).map(|id| {
            let edge = self.edge(id);
            Side {
                id,
                ends: edge.ends.into_iter().flatten().collect(),
                stretch: self.stretch(id),
                boxed: spanned(self.extremes(edge)),
            }
        });
        let room = Room {
            corners: (self.vertex_ids())
                .map(|id| (id, self.vertex(id).point))
                .collect(),
            sides: sides.collect(),
            walls: (self.face_ids()).map(|id| Wall::of(self, id)).collect(),
            hair: self.scale.hair(),
            near,
        };
        room.corners_by_corners()
            || room.corners_by_edges()
            || room.corners_by_faces()
            || room.bulges_by_faces()
            || room.edges_by_edges()
            || room.edges_by_faces()
    }
}

impl Room<'_> {
    fn close(&self, apart: f64) -> bool {
        apart > self.hair && apart <= self.near
    }

    fn within_reach(&self, [low, high]: [DVec3; 2], [least, most]: [DVec3; 2]) -> bool {
        (low - self.near).cmple(most).all() && (high + self.near).cmpge(least).all()
    }

    fn corners_by_corners(&self) -> bool {
        self.corners.iter().enumerate().any(|(rank, (_, one))| {
            (self.corners[rank + 1..].iter()).any(|(_, other)| self.close(one.distance(*other)))
        })
    }

    fn corners_by_edges(&self) -> bool {
        self.corners.iter().any(|&(corner, at)| {
            (self.sides.iter())
                .filter(|side| !side.ends.contains(&corner))
                .filter(|side| self.within_reach([at; 2], side.boxed))
                .any(|side| self.close(side.stretch.nearest(at).distance(at)))
        })
    }

    fn corners_by_faces(&self) -> bool {
        self.corners.iter().any(|&(corner, at)| {
            (self.walls.iter())
                .filter(|wall| !wall.corners.contains(&corner))
                .any(|wall| self.stands_close_over(at, wall))
        })
    }

    fn bulges_by_faces(&self) -> bool {
        self.walls.iter().enumerate().any(|(rank, bulging)| {
            (self.walls.iter().enumerate())
                .filter(|&(other, _)| other != rank)
                .filter(|(_, wall)| bulging.edges.is_disjoint(&wall.edges))
                .filter(|(_, wall)| bulging.corners.is_disjoint(&wall.corners))
                .any(|(_, wall)| {
                    (bulging.bulges.iter()).any(|&bulge| self.stands_close_over(bulge, wall))
                })
        })
    }

    fn stands_close_over(&self, at: DVec3, wall: &Wall) -> bool {
        self.within_reach([at; 2], wall.boxed) && self.close(wall.under(at, self.near))
    }

    fn edges_by_edges(&self) -> bool {
        self.sides.iter().enumerate().any(|(rank, one)| {
            (self.sides[rank + 1..].iter())
                .filter(|other| !one.ends.iter().any(|end| other.ends.contains(end)))
                .filter(|other| self.within_reach(one.boxed, other.boxed))
                .any(|other| {
                    (one.stretch.approaches(&other.stretch)).any(|apart| self.close(apart))
                })
        })
    }

    fn edges_by_faces(&self) -> bool {
        self.walls.iter().any(|wall| {
            (self.sides.iter())
                .filter(|side| self.within_reach(side.boxed, wall.boxed))
                .filter(|side| !wall.edges.contains(&side.id))
                .filter(|side| !side.ends.iter().any(|end| wall.corners.contains(end)))
                .any(|side| {
                    (side.stretch.lows(|at| wall.under(at, self.near)))
                        .any(|apart| self.close(apart))
                })
        })
    }
}

fn spanned(points: Vec<DVec3>) -> [DVec3; 2] {
    (points.into_iter()).fold(
        [DVec3::INFINITY, DVec3::NEG_INFINITY],
        |[low, high], point| [low.min(point), high.max(point)],
    )
}

#[cfg(test)]
mod tests;
