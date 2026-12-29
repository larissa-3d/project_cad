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
//!   those faces bounds another face as well;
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

use super::outline::Outline;
use super::{Section, TangentRun};
use crate::body::exact::wedge::reading::{SAMPLES, reaching};
use crate::body::exact::wedge::too_short;
use crate::brep::{self, Curve, EdgeId, FaceId, Scale, Surface};

/// Whether nothing of `body` but the run's own faces stands in the matter a
/// blend of `value` takes off, nor nearer it than the kernel can set a cut
/// back by.
pub(super) fn stands_clear(
    body: &brep::Body,
    run: &TangentRun,
    outline: &Outline,
    value: f64,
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
    };
    let deep = run.corners.iter().all(|corner| {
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
        };
        if by_its_edges {
            (held.loops.iter().flatten()).all(|coedge| self.is_clear_along(coedge.edge))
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
        let reach = match self.body.curve(self.body.edge(edge).curve) {
            Curve::Line(_) => (to - from).abs() / 2.0,
            Curve::Circle(circle) => circle.radius * (to - from).abs() / 2.0,
            Curve::Meet(_) | Curve::Conic(_) => self.chords(edge, [from, to]).sum(),
        };
        !too_short(off - reach, scale)
            || !too_short(reach, scale)
                && [[from, middle], [middle, to]]
                    .into_iter()
                    .all(|half| self.is_clear_between(edge, half))
    }

    /// The [`SAMPLES`] chords of an edge between two parameters, end to end. A
    /// point of the edge strays from the nearer end of its chord by less than
    /// the chord's length, a curve drawn round a wall turning well under a
    /// quarter from one sample to the next.
    fn chords(&self, edge: EdgeId, [from, to]: [f64; 2]) -> impl Iterator<Item = f64> {
        let at = move |step: usize| {
            let share = step as f64 / SAMPLES as f64;
            self.body.point_on(edge, from + (to - from) * share)
        };
        (0..SAMPLES).map(move |step| at(step).distance(at(step + 1)))
    }

    /// Whether the ring stands clear of the box round a face along `axis`,
    /// widened by the longest chord of the curves bounding it whose furthest
    /// point [`reaching`] reads among samples: of the ball about it, or of each
    /// half in turn, down to a sixty-fourth of the value.
    fn is_clear_of_a_box(&self, face: FaceId, axis: DVec3) -> bool {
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
            let [low, high] = [
                -reaching(self.body, face, -way),
                reaching(self.body, face, way),
            ];
            [(low + high) / 2.0, (high - low) / 2.0]
        });
        let margin = (self.body.face(face).loops.iter().flatten())
            .map(|coedge| (coedge.edge, self.body.edge(coedge.edge)))
            .filter(|(_, edge)| {
                let curve = self.body.curve(edge.curve);
                matches!(curve, Curve::Meet(_) | Curve::Conic(_))
            })
            .flat_map(|(id, edge)| self.chords(id, [edge.from, edge.to]))
            .fold(0.0, f64::max);
        let middle = (ways.iter().zip(spans)).map(|(&way, [middle, _])| way * middle);
        let halves = [0, 1, 2].map(|rank| ways[rank] * (spans[rank][1] + margin));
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
