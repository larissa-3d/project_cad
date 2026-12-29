//! Whether a blend of a run takes nothing off the body but the matter between
//! the run's own faces: what laying its faces without a boolean leaves unsaid.
//!
//! The matter taken off is the points less than the value deep under the flat
//! face and less than the value back from the walls, past the section laid. It
//! is one ring, and each of its points stays in it when raised to the flat
//! face or carried straight out to the walls. The body is right after the step
//! if that ring held matter alone, which it did if the body had no other
//! boundary in it than the strips of the flat face and of the walls it is
//! bounded by. So the step goes on only where:
//!
//! - the uprights all reach deeper than the value, and no other edge between
//!   two of the run's faces, but the run's own, stands in the ring: the rest of
//!   an upright a hole cuts through further down does not. Every other edge of
//!   those faces bounds another face as well. Where the value is the height of
//!   the walls the uprights go whole, and the edges of the foot, which the ring
//!   comes down to, are the blend's own;
//! - every other face stands clear of the ring. A plane or a wall upright on
//!   the flat face, or a plane level with it, that reached into the ring
//!   without an edge of its own there would run on in it, raised or carried
//!   out, until it crossed one of the strips, which no face of a body does
//!   but along an edge: its edges alone are read. Any other face, which could
//!   reach in between its edges, or have none, is read by a box round the
//!   whole of it.
//!
//! Every distance to the ring is read low, so that a doubt declines the step
//! and never lets it through.

use std::collections::BTreeSet;
use std::f64::consts::FRAC_1_SQRT_2;

use glam::DVec3;

use super::foot::Foot;
use super::outline::Outline;
use super::{Section, TangentRun};
use crate::body::exact::wedge::reading::{SAMPLES, reaching};
use crate::body::exact::wedge::too_short;
use crate::brep::{self, Curve, EdgeId, FaceId, Scale, Surface};

/// Whether nothing of `body` but the run's own faces stands in the matter a
/// blend of `value` takes off, down to the `foot` where it reaches it, nor
/// nearer it than the kernel can set a cut back by.
pub(super) fn stands_clear(
    body: &brep::Body,
    run: &TangentRun,
    outline: &Outline,
    (value, foot): (f64, Option<&Foot>),
    section: Section,
) -> bool {
    let own: BTreeSet<FaceId> = (run.sides.iter().map(|side| side.wall))
        .chain([run.top])
        .collect();
    let between: BTreeSet<EdgeId> = (run.sides.iter().map(|side| side.edge))
        .chain(run.corners.iter().map(|corner| corner.upright))
        .collect();
    let ring = Ring {
        body,
        outline,
        value,
        section,
        rim: (foot.into_iter())
            .flat_map(|foot| foot.edges.iter().map(|coedge| coedge.edge))
            .collect(),
    };
    let deep = foot.is_some()
        || run.corners.iter().all(|corner| {
            let ends = body.edge(corner.upright).ends.into_iter().flatten();
            let deepest = ends.map(|end| outline.depth(body.vertex(end).point));
            !too_short(deepest.fold(0.0, f64::max) - value, body.scale())
        });
    deep && body.edge_ids().all(|edge| {
        between.contains(&edge)
            || body.uses(edge).iter().any(|(face, _)| !own.contains(face))
            || ring.is_clear_along(edge)
    }) && (body.face_ids().filter(|face| !own.contains(face))).all(|face| ring.is_clear_of(face))
}

/// The matter a blend takes off.
struct Ring<'a> {
    body: &'a brep::Body,
    outline: &'a Outline,
    value: f64,
    section: Section,
    /// The edges of the foot the blend comes down to.
    rim: BTreeSet<EdgeId>,
}

impl Ring<'_> {
    /// No more than how far a point stands from the ring, less than nought
    /// within it: the most of what it stands past each of its bounds, none of
    /// which grows faster than the point moves.
    fn off(&self, point: DVec3) -> f64 {
        let (depth, back) = (self.outline.depth(point), self.outline.back(point));
        let [under, behind] = [depth, back].map(|off| self.value - off);
        let past_the_section = match self.section {
            Section::Flat => (depth + back - self.value) * FRAC_1_SQRT_2,
            Section::Round => self.value - under.max(0.0).hypot(behind.max(0.0)),
        };
        [-depth, -back, -under, -behind, past_the_section]
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max)
    }

    fn is_clear_of(&self, face: FaceId) -> bool {
        let held = self.body.face(face);
        let up = self.outline.up;
        let upright = |axis: DVec3| axis.cross(up).length() <= Scale::RELATIVE;
        let (axis, by_its_edges) = match self.body.surface(held.surface) {
            Surface::Plane(plane) => {
                let normal = plane.normal;
                let square = normal.dot(up).abs() <= Scale::RELATIVE;
                (normal, square || upright(normal))
            }
            Surface::Cylinder(wall) => (wall.axis, upright(wall.axis)),
            Surface::Elliptic(wall) => (wall.axis, upright(wall.axis)),
            Surface::Cone(cone) => (cone.axis, false),
            Surface::Sphere(sphere) => (sphere.axis, false),
            Surface::Torus(torus) => (torus.axis, false),
            Surface::Spline(_) => return false,
        };
        if by_its_edges {
            (held.loops.iter().flatten())
                .all(|coedge| self.rim.contains(&coedge.edge) || self.is_clear_along(coedge.edge))
        } else {
            self.is_clear_of_a_box(face, axis)
        }
    }

    fn is_clear_along(&self, edge: EdgeId) -> bool {
        let stretch = self.body.edge(edge);
        self.is_clear_between(edge, [stretch.from, stretch.to])
    }

    /// Whether the ring stands clear of an edge between two parameters: of a
    /// ball about its middle holding it, or of each half in turn.
    fn is_clear_between(&self, edge: EdgeId, [from, to]: [f64; 2]) -> bool {
        let middle = (from + to) / 2.0;
        let scale = self.body.scale();
        let off = self.off(self.body.point_on(edge, middle));
        if too_short(off, scale) {
            return false;
        }
        let stray = self.stray(edge, [from, to]);
        stray.is_some_and(|stray| !too_short(off - stray, scale))
            || self.may_be_halved(stray, [from, middle, to])
                && [[from, middle], [middle, to]]
                    .into_iter()
                    .all(|half| self.is_clear_between(edge, half))
    }

    fn may_be_halved(&self, stray: Option<f64>, [from, middle, to]: [f64; 3]) -> bool {
        middle != from
            && middle != to
            && stray.is_none_or(|stray| !too_short(stray, self.body.scale()))
    }

    /// No less than how far an edge stands from its point halfway between two
    /// parameters, anywhere between them; none where nothing bounds it, which
    /// a shorter stretch may be.
    fn stray(&self, edge: EdgeId, [from, to]: [f64; 2]) -> Option<f64> {
        let half = (to - from).abs() / 2.0;
        match self.body.curve(self.body.edge(edge).curve) {
            Curve::Line(_) => Some(half),
            Curve::Circle(circle) => Some(circle.radius * half),
            Curve::Meet(meet) => meet.stray(from, to, self.body.scale().eps()),
            Curve::Conic(conic) => {
                let middle = conic.point((from + to) / 2.0);
                let [low, high] = conic.bounds(from.min(to), from.max(to));
                Some((middle - low).max(high - middle).length())
            }
            Curve::Spline(_) => None,
        }
    }

    /// Balls no wider than `fine` that hold an edge between two parameters
    /// between them, added to `balls`; false where there are none.
    fn held(
        &self,
        edge: EdgeId,
        [from, to]: [f64; 2],
        fine: f64,
        balls: &mut Vec<(DVec3, f64)>,
    ) -> bool {
        let middle = (from + to) / 2.0;
        let stray = self.stray(edge, [from, to]);
        if let Some(stray) = stray.filter(|stray| *stray <= fine) {
            balls.push((self.body.point_on(edge, middle), stray));
            return true;
        }
        self.may_be_halved(stray, [from, middle, to])
            && [[from, middle], [middle, to]]
                .into_iter()
                .all(|half| self.held(edge, half, fine, balls))
    }

    /// Whether the ring stands clear of the box round a face along `axis`,
    /// drawn round the balls holding each curve [`reaching`] reads among
    /// samples: of the ball about it, or of each half in turn, down to a
    /// sixty-fourth of the value.
    fn is_clear_of_a_box(&self, face: FaceId, axis: DVec3) -> bool {
        let mut balls = Vec::new();
        for coedge in self.body.face(face).loops.iter().flatten() {
            let edge = self.body.edge(coedge.edge);
            if let Curve::Meet(_) | Curve::Conic(_) = self.body.curve(edge.curve) {
                let at = |step: usize| {
                    let share = step as f64 / SAMPLES as f64;
                    self.body
                        .point_on(coedge.edge, edge.from + (edge.to - edge.from) * share)
                };
                let long: f64 = (0..SAMPLES)
                    .map(|step| at(step).distance(at(step + 1)))
                    .sum();
                let fine = long / SAMPLES as f64;
                if !self.held(coedge.edge, [edge.from, edge.to], fine, &mut balls) {
                    return false;
                }
            }
        }
        // Along an axis all but upright, the cross is mostly rounding, and the
        // ways it gives would stand askew.
        let level = axis.cross(self.outline.up);
        let across = if level.length() > 1e-3 {
            level.normalize()
        } else {
            axis.any_orthonormal_vector()
        };
        let ways = [axis, across, axis.cross(across)];
        let spans = ways.map(|way| {
            let [low, high] = [-way, way].map(|way| {
                (balls.iter().map(|(at, stray)| way.dot(*at) + stray))
                    .fold(reaching(self.body, face, way), f64::max)
            });
            [(high - low) / 2.0, (high + low) / 2.0]
        });
        let middle = (ways.iter().zip(spans)).map(|(&way, [middle, _])| way * middle);
        let halves = [0, 1, 2].map(|rank| ways[rank] * spans[rank][1]);
        self.is_clear_within(middle.sum(), halves)
    }

    fn is_clear_within(&self, middle: DVec3, halves: [DVec3; 3]) -> bool {
        let off = self.off(middle);
        let reach = (halves.iter().map(|half| half.length_squared()))
            .sum::<f64>()
            .sqrt();
        if !too_short(off - reach, self.body.scale()) {
            return true;
        }
        let longest = (0..3)
            .max_by(|&one, &other| halves[one].length().total_cmp(&halves[other].length()))
            .unwrap_or(0);
        if off <= 0.0 || halves[longest].length() <= self.value / 64.0 {
            return false;
        }
        let mut smaller = halves;
        smaller[longest] /= 2.0;
        [-1.0, 1.0]
            .into_iter()
            .all(|side| self.is_clear_within(middle + smaller[longest] * side, smaller))
    }
}
