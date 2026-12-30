//! A closed run of tangent edges (#1403): the lines and the arcs a flat face
//! is bounded by, each running on smoothly into the next, between that face
//! and walls square to it — the top of a plate with rounded corners, the rim
//! of a pocket. A blend named by any of its edges goes round the whole of it.
//! At one corner of it at most, two lines may meet sharply round the matter
//! (#1467), the tip of a teardrop: the blend's two ends meet there on the plane
//! halving the corner.
//!
//! Cut edge by edge, or with one tool, the blend's faces would meet walls they
//! are tangent to about another axis, pairs the kernel does not hold; so they
//! are laid straight into the body, as [`laid`] lays them, once [`most`] says
//! the value the run gives, no more than its least round corner nor than the
//! height of its walls, and that it leaves itself the room or, a key taken at
//! half its width, nothing of its flat face at all ([`key`]), and [`clear`] that
//! nothing else of the body stands in the matter taken off.

mod clear;
mod foot;
mod key;
mod laid;
mod most;
mod outline;

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::FRAC_1_SQRT_2;

use glam::DVec3;

use super::chain::{TANGENT, ways};
use super::too_short;
use crate::body::caught::caught;
use crate::body::exact::{Exact, root};
use crate::brep::{self, Curve, Declined, EdgeId, EdgeName, FaceId, Surface, VertexId};
use foot::Foot;
use key::Key;
use outline::Outline;

/// What is laid across a square edge.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::body::exact) enum Section {
    /// A chamfer's flat, set back by the value on both faces.
    Flat,
    /// A fillet's round, of the value's radius.
    Round,
}

/// An edge of the run: the way the flat face's loop runs along it, whether
/// that is the edge's own, and the wall beyond it.
struct Side {
    edge: EdgeId,
    forward: bool,
    wall: FaceId,
}

/// Where the side of the same rank starts and the one before it ends: the
/// corner, the edge between their two walls, and the way both face there, or
/// halfway between the two at a tip.
struct Corner {
    vertex: VertexId,
    upright: EdgeId,
    outward: DVec3,
    /// The tangent of half of what the run turns there, nought where it is
    /// smooth: what a tip takes of each of its two lines, set back by one.
    tip: f64,
}

impl Corner {
    /// How far along `outward` the corner stands back in the flat face, set
    /// back by `value` from both its walls.
    fn set_back(&self, value: f64) -> f64 {
        value * 1.0_f64.hypot(self.tip)
    }
}

/// A run read on a body, its sides in the order the loop of the flat face
/// `top` holds them, the matter on their left seen from where `top` faces.
struct TangentRun {
    top: FaceId,
    up: DVec3,
    sides: Vec<Side>,
    corners: Vec<Corner>,
}

impl Exact {
    /// The edge a name finds, or what became of it.
    pub(super) fn found(&self, name: &EdgeName) -> Result<EdgeId, Declined> {
        (self.brep)
            .find_rooted(name, |number| root(&self.roots, number))
            .map_err(Declined::Lost)
    }

    /// The body with the whole of the closed tangent run the edges `names`
    /// find are on cut off by `section` at `value`, or at the least radius of
    /// the corners the matter is within, or the height of the walls, where that
    /// is less, every face laid answering to the one number where the steps'
    /// numbers ended, and the value taken; none where they are not on one such
    /// run, two of them find one edge, or the value is shorter than the kernel
    /// can set a cut back by, for the step to read as it reads any edges.
    /// Declined `Lost` where a name no longer finds its edge, `Distance` where
    /// the blend would stand off the edge by less than that, and `Unsupported`
    /// where at the value taken its set-backs meet, or an arc is left too short
    /// to hold, or something else of the body stands in the matter taken off.
    pub(in crate::body::exact) fn blended_round(
        &self,
        names: &[EdgeName],
        value: f64,
        section: Section,
    ) -> Result<Option<(Exact, f64)>, Declined> {
        let scale = self.brep.scale();
        if names.is_empty() || too_short(value, scale) {
            return Ok(None);
        }
        caught(|| {
            let edges = (names.iter().map(|name| self.found(name)))
                .collect::<Result<BTreeSet<_>, Declined>>()?;
            let run = (edges.first()).and_then(|&edge| TangentRun::of(&self.brep, edge));
            let whole = |run: &TangentRun| {
                edges.len() == names.len()
                    && (edges.iter()).all(|edge| run.sides.iter().any(|side| side.edge == *edge))
            };
            let Some(run) = run.filter(whole) else {
                return Ok(None);
            };
            let outline = Outline::of(&self.brep, &run);
            let foot = Foot::of(&self.brep, &run, &outline);
            let high = foot.as_ref().map_or(f64::INFINITY, |foot| foot.high);
            let value = outline.taken(value, high, scale);
            let foot = foot.filter(|foot| foot.is_reached(value, scale));
            let stands_off = match section {
                Section::Flat => value,
                Section::Round => value * (1.0 - FRAC_1_SQRT_2),
            };
            if too_short(stands_off, scale) {
                return Err(Declined::Distance);
            }
            let key = Key::of(&self.brep, &run, value);
            if !(key.is_some() || outline.has_room(value, scale))
                || !clear::stands_clear(&self.brep, &run, &outline, (value, foot.as_ref()), section)
            {
                return Err(Declined::Unsupported);
            }
            let down_to = (value, foot.as_ref());
            let brep = match key {
                Some(key) => key.laid(&self.brep, &run, down_to, section, self.next),
                None => laid::laid(&self.brep, &run, down_to, section, self.next),
            }?;
            let blended = self.patched(brep, self.next + 1)?;
            Ok(Some((blended.parted_as_one(self), value)))
        })
    }
}

impl TangentRun {
    /// The closed run `edge` is on, its flat face either of the edge's two;
    /// none where neither is flat with its whole loop one such run.
    fn of(body: &brep::Body, edge: EdgeId) -> Option<TangentRun> {
        let uses = body.uses(edge);
        (uses.iter()).find_map(|&(top, _)| TangentRun::round(body, top, edge))
    }

    /// The loop of `top` through `edge`, where every edge of it is a line
    /// against a flat wall or an arc against a cylinder, each wall square to
    /// `top` and the matter in the angle they make, and at every corner of it
    /// three edges end and no more: two of the loop and the one between their
    /// walls, straight, across which the walls face one way within
    /// [`TANGENT`], but at one corner at most, a tip between two lines, the
    /// matter in the angle under a half turn they make. None for any other.
    fn round(body: &brep::Body, top: FaceId, edge: EdgeId) -> Option<TangentRun> {
        let held = body.face(top);
        let Surface::Plane(plane) = body.surface(held.surface) else {
            return None;
        };
        let up = if held.flipped {
            -plane.normal
        } else {
            plane.normal
        };
        let lap = (held.loops.iter()).find(|lap| lap.iter().any(|coedge| coedge.edge == edge))?;
        let mut ending: BTreeMap<VertexId, Vec<EdgeId>> = BTreeMap::new();
        for edge in body.edge_ids() {
            for end in body.edge(edge).ends.into_iter().flatten() {
                ending.entry(end).or_default().push(edge);
            }
        }
        let mut sides = Vec::new();
        let mut facing = Vec::new();
        for coedge in lap {
            let uses = body.uses(coedge.edge);
            let [(one, _), (other, _)] = uses[..] else {
                return None;
            };
            let wall = if one == top { other } else { one };
            let ends = body.edge(coedge.edge).ends?;
            let [first, last] = if coedge.forward {
                ends
            } else {
                [ends[1], ends[0]]
            };
            let held = body.face(wall);
            let surface = body.surface(held.surface);
            if wall == top
                || !matches!(
                    (body.curve(body.edge(coedge.edge).curve), surface),
                    (Curve::Line(_), Surface::Plane(_)) | (Curve::Circle(_), Surface::Cylinder(_))
                )
            {
                return None;
            }
            let outward = [first, last].map(|end| {
                let normal = surface.normal(surface.parameters(body.vertex(end).point));
                if held.flipped { -normal } else { normal }
            });
            let square = (outward.iter().zip(ways(body, *coedge)))
                .all(|(outward, way)| outward.distance(way.cross(up)) <= TANGENT);
            if !square {
                return None;
            }
            facing.push((first, outward));
            sides.push(Side {
                edge: coedge.edge,
                forward: coedge.forward,
                wall,
            });
        }
        let corners = (0..sides.len())
            .map(|rank| {
                let before = (rank + sides.len() - 1) % sides.len();
                let (vertex, [outward, _]) = facing[rank];
                let [_, other] = facing[before].1;
                let around = [sides[before].edge, sides[rank].edge];
                let [_, _, _] = ending[&vertex][..] else {
                    return None;
                };
                let upright = *(ending[&vertex].iter()).find(|edge| !around.contains(edge))?;
                let walls: BTreeSet<FaceId> =
                    (body.uses(upright).iter()).map(|&(face, _)| face).collect();
                let straight = |edge| matches!(body.curve(body.edge(edge).curve), Curve::Line(_));
                if !straight(upright)
                    || walls != BTreeSet::from([sides[before].wall, sides[rank].wall])
                {
                    return None;
                }
                let tip = if outward.distance(other) <= TANGENT {
                    0.0
                } else if around.into_iter().all(straight) && other.cross(outward).dot(up) > 0.0 {
                    outward.distance(other) / (outward + other).length()
                } else {
                    return None;
                };
                Some(Corner {
                    vertex,
                    upright,
                    outward: (outward + other).normalize(),
                    tip,
                })
            })
            .collect::<Option<Vec<Corner>>>()?;
        let tips = corners.iter().filter(|corner| corner.tip > 0.0).count();
        (tips <= 1).then_some(TangentRun {
            top,
            up,
            sides,
            corners,
        })
    }
}
