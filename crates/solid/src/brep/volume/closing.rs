//! What closes a body's boundary where its edges do not (#1317).
//!
//! The divergence theorem, and Green's on a face, hold for a closed
//! boundary, and a body's is closed within its tolerance only: an edge may
//! end `eps` short of its vertex (decision 5), and stand `eps` off a face
//! that uses it (decision 6). What a gap leaves out of the flux is its width
//! times the distance to the origin, however small the part.
//!
//! So each face is read as the region a closed loop marks on its own
//! surface: its edges' feet there, each run on to the foot of the vertex the
//! edge ends at. That stretch adds the same 1-form the edge does, to the
//! flux and to the area alike. The flux also crosses the strip from the edge,
//! run on straight to the vertex itself, across to those feet: the faces on
//! the two sides of an edge run their strips to that one line, and every
//! edge at a vertex runs its own to that one point, so that nothing is left
//! open. No face holds a strip, so its area takes none.
//!
//! At a pole of a sphere or a torus, and at a cone's apex, the foot of the
//! vertex is the pole itself, reached along the meridian the edge arrives
//! by, where every 1-form is nought: the turn left there is what the floors
//! of `round.rs` lay, and what `cone.rs` anchors away at an apex. The strip
//! is owed there as anywhere.
//!
//! An edge that ends on its vertices and lies on its faces, to within
//! [`ROUNDINGS`] of the body's reach, is owed none of it, and is read where
//! it stands. Such an edge leaves a gap, and what a gap leaves out of a
//! plane's flux is its width times the distance of the face's loops from the
//! origin of the plane's parameters: a plane whose face stands far from it is
//! read from the face, so that the distance is the face's size (#1316).

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};

use super::round::Meridian;
use super::{Integrand, cone, gauss, panels_on};
use crate::brep::curve::Curve;
use crate::brep::domain::floor;
use crate::brep::surface::{Plane, Surface};
use crate::brep::topology::{Body, Edge, FaceId};
use crate::brep::trace::Trace;

/// How many roundings of the reach a place may stand off by and still be
/// where it is said to be: a place is read through a frame, an angle and
/// back, each within a few roundings of the furthest coordinate it is read
/// from, and a line of the reach's own length through a direction of unit
/// length to within a rounding of it. Below that, a strip is the rounding of
/// the two places it runs between and nothing else.
///
/// The reach is that of everything the body has met, not of the body as it
/// stands: a corner a tool cut carries the rounding of that tool's own
/// coordinates, however far out they ran. So on a small body that met a very
/// far tool, an edge may stand off its face by far more than its own
/// coordinates round to and still be read as lying on it. What is left out is
/// then no more than this share of the reach, some nine thousand times under
/// the tolerance, times the edge's length and its distance to the origin.
const ROUNDINGS: f64 = 512.0;

/// How many times its own size a plane's face may stand from the origin of
/// the plane's parameters and still be read from it. Within it a gap costs the
/// plane at most that many times what it costs any other face, its width times
/// the face's size times its distance from the world's origin, and a body near
/// the origin keeps its volume to the bit.
const FAR: f64 = 4.0;

/// Along how many equal parts an edge is held against its foot, at their
/// ends: one standing off a face as a sine of its turn, or as a sine of
/// twice its turn where a circle leans on a wall, may cross it at every
/// quarter of a turn, and never at every fifth.
const PLACES: u32 = 5;

/// An edge as the integral over a face reads it.
pub(super) struct Reading<'a> {
    pub surface: &'a Surface,
    pub anchor: f64,
    pub integrand: Integrand,
    pub curve: &'a Curve,
    pub from: f64,
    pub to: f64,
    pub trace: Option<Trace>,
    /// Whether the 1-form is read along the trace, in closed form: the
    /// foot of the edge is then the trace itself, and otherwise where the
    /// surface sees each point of the curve.
    pub closed: bool,
}

/// A place on the way across a strip: a point and the speed it runs at.
type Run = [DVec3; 2];

impl Body {
    /// The surface a face is read on: its own, but for a plane whose face
    /// stands [`FAR`] times its own size from the point of the plane nearest
    /// the world's origin, the origin of its parameters, which is then read
    /// from the face's first place. A plane's flux is its offset times the area
    /// its loops sweep from that origin, so that a loop left open by a gap, as
    /// one is where the gap stands within the rounding of the reach, sweeps the
    /// triangle of the gap and that origin: its width times the distance of the
    /// face from it, and not times the face's own size (#1316).
    pub(super) fn read_on(&self, face: FaceId) -> Surface {
        let lying = self.face(face);
        let surface = *self.surface(lying.surface);
        let Surface::Plane(plane) = surface else {
            return surface;
        };
        let places: Vec<DVec3> = lying
            .loops
            .iter()
            .flatten()
            .flat_map(|coedge| {
                let edge = self.edge(coedge.edge);
                let curve = self.curve(edge.curve);
                [edge.from, (edge.from + edge.to) / 2.0, edge.to].map(|at| curve.point(at))
            })
            .collect();
        let Some(&first) = places.first() else {
            return surface;
        };
        let size = places
            .iter()
            .map(|place| place.distance(first))
            .fold(0.0, f64::max);
        let from_foot = plane.parameters(first);
        if from_foot.length() <= FAR * size {
            return surface;
        }
        Surface::Plane(Plane {
            origin: plane.point(from_foot),
            ..plane
        })
    }

    /// How far off a place may stand and still be where it is said to be.
    pub(super) fn told(&self) -> f64 {
        ROUNDINGS * f64::EPSILON * self.scale.reach()
    }

    /// What running an edge on to its vertices adds to the integral over a
    /// face, run the edge's own way: nothing at an end that stands on its
    /// vertex, where the edge `fits` the face.
    pub(super) fn closing(&self, edge: &Edge, reading: &Reading, fits: bool) -> f64 {
        let Some([start, end]) = edge.ends else {
            return 0.0;
        };
        let run_on = |along: f64, vertex| {
            let vertex = self.vertex(vertex).point;
            let end = reading.curve.point(reading.at(along));
            if fits && end.distance(vertex) <= self.told() {
                0.0
            } else {
                reading.run_on(along, end, vertex, self.scale.eps())
            }
        };
        run_on(1.0, end) - run_on(0.0, start)
    }
}

impl Reading<'_> {
    fn at(&self, along: f64) -> f64 {
        self.from + (self.to - self.from) * along
    }

    fn foot_trace(&self) -> Option<&Trace> {
        self.trace.as_ref().filter(|_| self.closed)
    }

    /// The parameters of the foot of the edge's point `along` it.
    fn seen(&self, along: f64) -> DVec2 {
        match self.foot_trace() {
            Some(trace) => trace.place(along),
            None => self.surface.parameters(self.curve.point(self.at(along))),
        }
    }

    /// Whether the edge lies on the face, no further off its foot than
    /// `told`: a line, which parts from a plane or a ruling evenly and bends
    /// away from a round one way only, is held at its ends and halfway.
    pub(super) fn fits(&self, told: f64) -> bool {
        let parts = match self.curve {
            Curve::Line(_) => 2,
            _ => PLACES,
        };
        (0..=parts).all(|place| {
            let along = f64::from(place) / f64::from(parts);
            let foot = self.surface.point(self.seen(along));
            foot.distance(self.curve.point(self.at(along))) <= told
        })
    }

    /// What an edge standing off the face adds, a closed form apart: the
    /// 1-form along its foot, which alone runs on the surface, and the strip
    /// across to it, which an area is owed none of.
    pub(super) fn standing_off(&self) -> f64 {
        if self.closed && self.integrand == Integrand::Area {
            return 0.0;
        }
        gauss(self.panels(), |t| {
            let edge = [self.curve.point(t), self.curve.derivative(t)];
            let foot = self.foot(t, edge);
            let own = if self.closed {
                0.0
            } else {
                self.integrand
                    .density(self.surface, self.anchor, foot[0], foot[1])
            };
            own + self.strip(edge, foot)
        })
    }

    /// What the strip from an `edge` across to its `foot` adds: its flux, and
    /// nothing to an area, no face holding it.
    fn strip(&self, edge: Run, foot: Run) -> f64 {
        match self.integrand {
            Integrand::Flux => across(edge, foot),
            Integrand::Area => 0.0,
        }
    }

    /// The foot of the edge at the parameter `t`, where it runs as `edge`.
    fn foot(&self, t: f64, [point, speed]: Run) -> Run {
        let (at, pace) = match self.foot_trace() {
            Some(trace) => {
                let span = self.to - self.from;
                let [at, pace, _] = trace.at((t - self.from) / span);
                (at, pace / span)
            }
            None => (
                self.surface.parameters(point),
                self.surface.pace(point, speed),
            ),
        };
        let [round, up] = self.surface.tangents(at);
        [self.surface.point(at), round * pace.x + up * pace.y]
    }

    /// One panel along a line whose foot is a line or a sliver of an arc,
    /// one a quarter turn along a circle whose foot is one, and what the
    /// 1-form itself is read over along any other.
    fn panels(&self) -> Vec<[f64; 2]> {
        let equal = match (self.curve, self.closed) {
            (Curve::Line(_), true) => 1,
            (Curve::Circle(_), true) => {
                ((self.to - self.from).abs() / FRAC_PI_2).ceil().max(1.0) as u32
            }
            _ => return panels_on(self.curve, self.from, self.to, self.surface),
        };
        (0..equal)
            .map(|panel| [panel, panel + 1].map(|end| self.at(f64::from(end) / f64::from(equal))))
            .collect()
    }

    /// What running the edge on to `vertex` from `end`, its point `along` it,
    /// adds.
    fn run_on(&self, along: f64, end: DVec3, vertex: DVec3, eps: f64) -> f64 {
        let seen = self.seen(along);
        let from = match self.surface {
            Surface::Torus(torus) => DVec2::new(seen.x, torus.windowed(seen.y)),
            _ => seen,
        };
        let reached = self.trace.map_or(seen, |trace| trace.place(along));
        let pace = self.landing(from, reached, vertex, eps) - from;
        gauss(vec![[0.0, 1.0]], |share| {
            let at = from + pace * share;
            let [round, up] = self.surface.tangents(at);
            let foot = [self.surface.point(at), round * pace.x + up * pace.y];
            let edge = [end.lerp(vertex, share), vertex - end];
            self.form(at, pace, foot) + self.strip(edge, foot)
        })
    }

    /// Where the edge is run on to on the face from the parameters `from`:
    /// the foot of `vertex`, the pole or the apex it stands at where it
    /// stands at one.
    fn landing(&self, from: DVec2, reached: DVec2, vertex: DVec3, eps: f64) -> DVec2 {
        if let Surface::Cone(cone) = self.surface
            && cone.apex().distance(vertex) <= eps
        {
            return DVec2::new(from.x, cone.apex_at());
        }
        let pole = floor::poles_of(self.surface, eps)
            .into_iter()
            .find(|pole| pole.reached(reached));
        if let Some(pole) = pole {
            return DVec2::new(from.x, pole.at);
        }
        let foot = self.surface.parameters(vertex);
        let near = |angle: f64, near: f64| angle + TAU * ((near - angle) / TAU).round();
        match self.surface {
            Surface::Plane(_) => foot,
            Surface::Cylinder(_) | Surface::Cone(_) | Surface::Elliptic(_) | Surface::Sphere(_) => {
                DVec2::new(near(foot.x, from.x), foot.y)
            }
            Surface::Torus(_) => DVec2::new(near(foot.x, from.x), near(foot.y, from.y)),
        }
    }

    /// The 1-form along a run of the face's own parameters: off a plane it
    /// reads the turn about the axis alone, given to it as it is where a
    /// place would not give it back, on a cone a hair from its apex and on a
    /// sphere from its pole; and on a torus the angle along the meridian too,
    /// which would jump by a turn where the run crosses the cut of the chart
    /// at a corner on it.
    fn form(&self, at: DVec2, pace: DVec2, [point, speed]: Run) -> f64 {
        match (self.surface, self.integrand) {
            (Surface::Plane(_), _) => {
                self.integrand
                    .density(self.surface, self.anchor, point, speed)
            }
            (Surface::Cylinder(_) | Surface::Elliptic(_), _) => {
                let round = self.surface.tangents(at)[0] * pace.x;
                self.integrand
                    .density(self.surface, self.anchor, point, round)
            }
            (Surface::Cone(wall), Integrand::Flux) => cone::turned(wall, self.anchor, at, pace.x),
            (Surface::Cone(wall), Integrand::Area) => {
                -cone::swept(wall, self.anchor, at.y) * pace.x
            }
            (Surface::Sphere(_) | Surface::Torus(_), _) => {
                Meridian::of(self.surface).map_or(0.0, |round| {
                    round
                        .integrating(self.integrand)
                        .turned(self.anchor, at, pace.x)
                })
            }
        }
    }
}

/// The flux of the position, per unit of the parameter both run by, through
/// the ruled strip from an `edge` to its `foot`, the face on the edge's left.
fn across([edge, edge_speed]: Run, [foot, foot_speed]: Run) -> f64 {
    edge.dot((edge_speed + foot_speed).cross(foot - edge)) / 2.0
}
