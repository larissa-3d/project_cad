//! What a body is made of: arenas of vertices, edges and faces, each naming
//! the others by rank.

use std::f64::consts::PI;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::Unstable;
use super::curve::{Circle, Curve};
use super::scale::Scale;
use super::surface::Surface;

mod bulges;
mod corners;
mod numbers;
mod poles;
mod rotated;

pub(super) use numbers::ascending;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SurfaceId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CurveId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VertexId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EdgeId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FaceId(pub u32);

/// A corner, and the surfaces it was decided to lie on, sorted: what a later
/// step reads instead of measuring the distance again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vertex {
    pub point: DVec3,
    pub on: Vec<SurfaceId>,
}

/// A stretch of a curve, from parameter `from` up to parameter `to`, which is
/// the way the edge runs. A whole closed curve has no vertex, and runs over
/// one period.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub curve: CurveId,
    pub ends: Option<[VertexId; 2]>,
    pub from: f64,
    pub to: f64,
}

/// A face's use of an edge: along the edge's own way, or against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coedge {
    pub edge: EdgeId,
    pub forward: bool,
}

/// A piece of a surface, bounded by loops that keep it on their left seen from
/// outside the matter. `flipped` when the matter lies on the side the
/// surface's own normal points to — a hole's wall, the bottom of a block.
///
/// `numbers` are the names the faces it came from were given, ascending: a
/// raise names its floor nought, its top one and each wall two more than
/// the run of the profile it stands on, and a boolean keeps the names of
/// every face of its operands a face lies on.
///
/// `poles` are the vertices a face holds within it, which none of its loops
/// reaches: a whole point's tip at its cone's apex (#536), a ball's two ends
/// at its sphere's poles (#576) — two at most.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Face {
    pub surface: SurfaceId,
    pub flipped: bool,
    pub loops: Vec<Vec<Coedge>>,
    pub numbers: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poles: Vec<VertexId>,
}

/// A solid, as the surfaces and curves it stands on and the faces, edges and
/// vertices that bound it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub(crate) surfaces: Vec<Surface>,
    pub(crate) curves: Vec<Curve>,
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) edges: Vec<Edge>,
    pub(crate) faces: Vec<Face>,
    pub(crate) scale: Scale,
    /// For each surface, the scale of the operation that brought it into the
    /// body: a raised profile's own for each of its surfaces.
    pub(crate) arrivals: Vec<Scale>,
    /// Whether the operation that made the body read it unstably: its own
    /// operation's alone, never an earlier one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) unstable: Option<Unstable>,
    /// Whether an operation let two walls standing too near each other, or a
    /// hole in a pointed cone's flank, through, its own or an earlier one's:
    /// every operation on the body is kept only where its drawing holds
    /// (#706, #711, `combine/doubt.rs`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) doubt: bool,
}

impl Body {
    /// A body holding no matter: what a cut that takes everything leaves.
    pub fn empty() -> Body {
        Body {
            surfaces: Vec::new(),
            curves: Vec::new(),
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: Vec::new(),
            scale: Scale::of(0.0),
            arrivals: Vec::new(),
            unstable: None,
            doubt: false,
        }
    }

    pub fn surface(&self, id: SurfaceId) -> &Surface {
        &self.surfaces[id.0 as usize]
    }

    pub fn curve(&self, id: CurveId) -> &Curve {
        &self.curves[id.0 as usize]
    }

    pub fn vertex(&self, id: VertexId) -> &Vertex {
        &self.vertices[id.0 as usize]
    }

    pub fn edge(&self, id: EdgeId) -> &Edge {
        &self.edges[id.0 as usize]
    }

    pub fn face(&self, id: FaceId) -> &Face {
        &self.faces[id.0 as usize]
    }

    pub fn face_ids(&self) -> impl Iterator<Item = FaceId> + '_ {
        (0..self.faces.len() as u32).map(FaceId)
    }

    pub fn edge_ids(&self) -> impl Iterator<Item = EdgeId> + '_ {
        (0..self.edges.len() as u32).map(EdgeId)
    }

    pub fn vertex_ids(&self) -> impl Iterator<Item = VertexId> + '_ {
        (0..self.vertices.len() as u32).map(VertexId)
    }

    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// Whether the operation that made the body read it unstably, and how.
    pub fn unstable(&self) -> Option<Unstable> {
        self.unstable
    }

    /// The body, noted as its own operation read it.
    pub(crate) fn noted(self, unstable: Option<Unstable>) -> Body {
        Body { unstable, ..self }
    }

    /// The body laid again from `other` without an operation, noted and in
    /// doubt as that one is.
    pub(crate) fn told_as(self, other: &Body) -> Body {
        Body {
            unstable: other.unstable,
            doubt: other.doubt,
            ..self
        }
    }

    /// The body read at `scale`, every surface of it arrived there: a solid
    /// a step lays on a part, decided at the scale of what the step can
    /// leave rather than at the reach of the boxes it was cut from (#1023).
    /// Its own pairs, decided at that coarser reach, are decided again at
    /// this finer scale: the one exception to a later operation never
    /// deciding finer than an earlier one, which [`Scale`] states. It is sound
    /// only for a solid every coincidence inside which is exact up to
    /// rounding — laid on the part's own surfaces and on exact crossings of
    /// planes and lines — and every near miss a gap it was built with far
    /// above either tolerance — a prism's margin, a trim's clearance, the
    /// depth a corner's piece is sunk — as a step's tools are, whose reach
    /// stays within a few times the part's: none of its pairs then lies
    /// between the two tolerances.
    pub(crate) fn read_at(self, scale: Scale) -> Body {
        let arrivals = vec![scale; self.surfaces.len()];
        Body {
            scale,
            arrivals,
            ..self
        }
    }

    /// The scale of the operation that brought a surface into the body. A
    /// pair of its surfaces was decided when the later of the two came, at
    /// that operation's scale: a later leaf growing the reach does not decide
    /// it again.
    pub fn arrived(&self, surface: SurfaceId) -> Scale {
        self.arrivals
            .get(surface.0 as usize)
            .copied()
            .unwrap_or(self.scale)
    }

    /// The point of an edge at its parameter `t`.
    pub fn point_on(&self, edge: EdgeId, t: f64) -> DVec3 {
        self.curve(self.edge(edge).curve).point(t)
    }

    /// The parameter of a point lying on an edge, in the stretch the edge
    /// runs over: an arc may run past the end of its circle's first period,
    /// where the curve alone would give the point a turn less.
    pub fn parameter_on(&self, edge: EdgeId, point: DVec3) -> f64 {
        let stretch = self.edge(edge);
        let curve = self.curve(stretch.curve);
        let t = curve.parameter(point);
        match curve.period() {
            Some(period) => {
                let middle = (stretch.from + stretch.to) / 2.0;
                t + period * ((middle - t) / period).round()
            }
            None => t,
        }
    }

    /// The largest coordinate, in absolute value, any point of the body
    /// reaches: what its scale is taken against. A face on a sphere or a
    /// torus reaches as far as it bulges, where no edge of it need stand.
    pub fn reach(&self) -> f64 {
        (self.face_ids().flat_map(|face| self.bulges_held(face)))
            .map(|point| point.abs().max_element())
            .fold(self.reach_of_edges(), f64::max)
    }

    /// The same, of its corners and its edges alone, which no tolerance is
    /// needed to read.
    pub(super) fn reach_of_edges(&self) -> f64 {
        let corners = self.vertices.iter().map(|vertex| vertex.point);
        let arcs = self.edges.iter().flat_map(|edge| self.extremes(edge));
        (corners.chain(arcs))
            .map(|point| point.abs().max_element())
            .fold(0.0, f64::max)
    }

    /// Whether a face lies on a free form.
    pub(super) fn holds_a_patch(&self) -> bool {
        (self.surfaces.iter()).any(|surface| matches!(surface, Surface::Spline(_)))
    }

    /// How large the body itself is, as [`Scale`] reads a reach: the largest
    /// side of its box, or how far it reaches from the origin where that is
    /// less, so that it is drawn as finely wherever it stands (#1347). Never
    /// further than its scale's: what the tolerance the view draws it at is a
    /// share of. The scale of a body cut by a tool wider than itself carries
    /// the tool's reach, so that a later operation never decides finer than
    /// that cut did (#824); the tool is gone, and the part is drawn at its own
    /// size.
    pub(crate) fn reach_of_its_own(&self) -> f64 {
        let scale = self.scale.reach();
        self.bounds().map_or(scale, |(low, high)| {
            let furthest = low.abs().max(high.abs()).max_element();
            let own = Scale::of(furthest.min((high - low).max_element()));
            own.reach().min(scale)
        })
    }

    /// How far the body reaches from the origin, as [`Scale`] reads a reach,
    /// and never further than its scale's.
    pub(crate) fn reach_from_the_origin(&self) -> f64 {
        Scale::of(self.reach()).reach().min(self.scale.reach())
    }

    /// The lowest and the highest corner of the box the body fits in, read
    /// off its corners, the points where its curves turn back and where its
    /// faces on a sphere or a torus bulge.
    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        let corners = self.vertices.iter().map(|vertex| vertex.point);
        let arcs = self.edges.iter().flat_map(|edge| self.extremes(edge));
        let rounds = self.face_ids().flat_map(|face| self.bulges_held(face));
        corners
            .chain(arcs)
            .chain(rounds)
            .fold(None, |reached, point| {
                let (low, high) = reached.unwrap_or((point, point));
                Some((low.min(point), high.max(point)))
            })
    }

    /// The box round a face, from the extremes of its edges, the poles it
    /// holds within it and, on a sphere or a torus, where it bulges, grown
    /// by `eps`.
    pub(in crate::brep) fn boxed(&self, face: FaceId, eps: f64) -> [DVec3; 2] {
        let edged = self.edged(face);
        let [low, high] = self
            .bulges_past(face, edged)
            .into_iter()
            .fold(edged, |[low, high], bulge| {
                [low.min(bulge), high.max(bulge)]
            });
        [low - DVec3::splat(eps), high + DVec3::splat(eps)]
    }

    /// The points of an edge where a coordinate is largest or smallest.
    pub(super) fn extremes(&self, edge: &Edge) -> Vec<DVec3> {
        let curve = self.curve(edge.curve);
        let mut found = vec![curve.point(edge.from), curve.point(edge.to)];
        match curve {
            Curve::Line(_) => {}
            Curve::Spline(spline) => found.extend(spline.furthest(edge.from, edge.to)),
            Curve::Circle(circle) => found.extend(turning_points(circle, edge.from, edge.to)),
            Curve::Conic(conic) => found.extend(
                DVec3::AXES
                    .into_iter()
                    .flat_map(|axis| conic.turning(axis, edge.from, edge.to))
                    .map(|t| conic.point(t)),
            ),
            Curve::Meet(meet) => {
                const SAMPLES: usize = 64;
                let step = (edge.to - edge.from) / SAMPLES as f64;
                found
                    .extend((1..SAMPLES).map(|index| curve.point(edge.from + step * index as f64)));
                let turning = meet.turning(edge.from, edge.to, SAMPLES);
                found.extend(turning.into_iter().map(|t| meet.point(t)));
            }
        }
        found
    }

    /// The faces using an edge, and which way each runs along it.
    pub fn uses(&self, edge: EdgeId) -> Vec<(FaceId, bool)> {
        self.face_ids()
            .flat_map(|face| {
                self.face(face)
                    .loops
                    .iter()
                    .flatten()
                    .filter(move |coedge| coedge.edge == edge)
                    .map(move |coedge| (face, coedge.forward))
            })
            .collect()
    }
}

/// The points of a circle, between two of its parameters, where a coordinate
/// is largest or smallest.
pub(super) fn turning_points(circle: &Circle, from: f64, to: f64) -> Vec<DVec3> {
    let mut found = Vec::new();
    for axis in 0..3 {
        let phase = circle.v[axis].atan2(circle.u[axis]);
        let first = ((from - phase) / PI).ceil() as i64;
        let last = ((to - phase) / PI).floor() as i64;
        found.extend((first..=last).map(|turn| circle.point(phase + turn as f64 * PI)));
    }
    found
}

#[cfg(test)]
pub(crate) mod tests;
