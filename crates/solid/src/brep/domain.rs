//! A face's domain in its surface's parameters: its edges seen there as
//! traces, and where a point of the surface stands against it.

mod crossing;
mod distance;
pub(super) mod floor;
mod inside;
mod traced;

use std::cell::OnceCell;

use glam::{DVec2, DVec3};

use super::Declined;
use super::surface::Surface;
use super::topology::{Body, EdgeId, Face, FaceId, SurfaceId};
use super::trace::Trace;
use distance::Unrolling;
pub(super) use traced::traced;

/// Where a point of a surface stands against a face lying on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Inside,
    Outside,
    /// Within the tolerance asked of the face's boundary, measured on the
    /// surface.
    Boundary,
}

/// A face's domain kept from one place asked of it to the next, each located
/// as [`Body::locate`] says: its loops are traced when a first one is asked,
/// and closed and cut into stretches when a first one stands off its
/// boundary.
pub(in crate::brep) struct Domain<'a> {
    body: &'a Body,
    face: FaceId,
    bounded: OnceCell<Result<Bounded, Declined>>,
    closed: OnceCell<(Vec<Vec<Trace>>, Vec<crossing::Lap>)>,
}

/// What a face's boundary is read off: its loops and its poles.
struct Bounded {
    loops: Vec<Vec<Trace>>,
    poles: Vec<DVec3>,
}

impl Domain<'_> {
    fn bounded(&self) -> Result<&Bounded, Declined> {
        self.bounded
            .get_or_init(|| {
                Ok(Bounded {
                    loops: self.body.traces(self.face)?,
                    poles: self.body.poles_held(self.face),
                })
            })
            .as_ref()
            .map_err(|declined| *declined)
    }

    /// The face's loops, as [`Body::traces`] gives them.
    pub(in crate::brep) fn loops(&self) -> Result<&[Vec<Trace>], Declined> {
        Ok(&self.bounded()?.loops)
    }

    /// Where `at` stands against the face, within `eps` of its boundary.
    pub(in crate::brep) fn locate(&self, at: DVec2, eps: f64) -> Result<Location, Declined> {
        let Bounded { loops, poles } = self.bounded()?;
        let unrolling = self.body.unrolled_at(self.face);
        let surface = self.body.surface(self.body.face(self.face).surface);
        let place = surface.point(at);
        let near = loops.iter().flatten().any(|trace| {
            !self.body.far_from(trace, place, eps)
                && distance::distance(trace, at, &unrolling) <= eps
        }) || poles.iter().any(|pole| pole.distance(place) <= eps);
        if near {
            return Ok(Location::Boundary);
        }
        let (closed, laps) = self.closed.get_or_init(|| {
            let closed = self.body.closed(self.face, loops.clone());
            let laps = crossing::laps(&closed, unrolling.periodic());
            (closed, laps)
        });
        let above = crossing::crossed(closed, laps, at.x, unrolling.periodic())
            .into_iter()
            .filter(|height| *height >= at.y)
            .count();
        Ok(if above % 2 == 1 {
            Location::Inside
        } else {
            Location::Outside
        })
    }
}

impl Body {
    /// An edge seen in the parameters of a surface it lies on, run the
    /// edge's own way.
    pub fn trace(&self, edge: EdgeId, surface: SurfaceId) -> Result<Trace, Declined> {
        let stretch = self.edge(edge);
        traced(
            self.curve(stretch.curve),
            self.surface(surface),
            stretch.from,
            stretch.to,
            self.scale.eps(),
        )
    }

    /// A face's loops seen in its surface's parameters, each trace run the
    /// way its loop runs. On a cylinder a trace may start a whole turn away
    /// from where the one before it ended.
    pub fn traces(&self, face: FaceId) -> Result<Vec<Vec<Trace>>, Declined> {
        self.traces_of(self.face(face))
    }

    /// The same, of a face not yet in the body.
    pub(in crate::brep) fn traces_of(&self, face: &Face) -> Result<Vec<Vec<Trace>>, Declined> {
        face.loops
            .iter()
            .map(|lap| {
                lap.iter()
                    .map(|coedge| {
                        let trace = self.trace(coedge.edge, face.surface)?;
                        Ok(if coedge.forward {
                            trace
                        } else {
                            trace.reversed()
                        })
                    })
                    .collect()
            })
            .collect()
    }

    /// A face's loops as [`Body::traces`] gives them, closed along the floors
    /// of its surface where they reach a pole or go round one ([`floor`]): a
    /// domain to count parity in, never to measure a boundary on.
    pub(in crate::brep) fn closed_traces(&self, face: FaceId) -> Result<Vec<Vec<Trace>>, Declined> {
        Ok(self.closed(face, self.traces(face)?))
    }

    fn closed(&self, face: FaceId, loops: Vec<Vec<Trace>>) -> Vec<Vec<Trace>> {
        let surface = self.surface(self.face(face).surface);
        match surface {
            Surface::Cone(cone) => floor::closed(cone, loops, self.scale.eps()),
            Surface::Sphere(_) | Surface::Torus(_) => floor::closed_round(
                &floor::poles_of(surface, self.scale.eps()),
                loops,
                self.face(face).flipped,
                floor::seam(surface),
            ),
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Elliptic(_)
            | Surface::Spline(_) => loops,
        }
    }

    /// Where `at`, in the parameters of the face's surface, stands against
    /// the face: on its boundary within `eps` of it — of its edges, or of a
    /// pole it holds within it, a vertex of it — and otherwise inside or
    /// outside as the number of loops a ray up the second parameter crosses
    /// is odd or even, its domain closed along the floors, the one the ray
    /// starts on counted: a point on the cut of a ring's chart is read at
    /// the window's top, inside the face.
    pub fn locate(&self, face: FaceId, at: DVec2, eps: f64) -> Result<Location, Declined> {
        self.domain(face).locate(at, eps)
    }

    /// The face's domain, for several places to be located in it one after
    /// the other.
    pub(in crate::brep) fn domain(&self, face: FaceId) -> Domain<'_> {
        Domain {
            body: self,
            face,
            bounded: OnceCell::new(),
            closed: OnceCell::new(),
        }
    }

    /// Where each of `points` stands against the face, as [`Body::locate`]
    /// reads it; declined where the face cannot be traced, no point asked.
    pub(in crate::brep) fn locate_each(
        &self,
        face: FaceId,
        points: &[DVec2],
        eps: f64,
    ) -> Result<Vec<Location>, Declined> {
        let domain = self.domain(face);
        domain.bounded()?;
        points.iter().map(|&at| domain.locate(at, eps)).collect()
    }

    /// A point of the face's surface, in its parameters, strictly inside the
    /// face and well away from its boundary, its apex included; none for a
    /// face with no inside.
    pub fn point_inside(&self, face: FaceId) -> Result<Option<DVec2>, Declined> {
        Ok(inside::point_inside(
            &self.closed_traces(face)?,
            &self.unrolled_at(face),
            [0.5, 0.5],
            0.0,
        ))
    }

    /// Another such point, `shares` of the way across a strip of the face and
    /// up a chord of it rather than halfway. A strip narrower than the body's
    /// tolerance is passed over: every share of the way across it is one place.
    pub(crate) fn point_inside_at(
        &self,
        face: FaceId,
        shares: [f64; 2],
    ) -> Result<Option<DVec2>, Declined> {
        Ok(inside::point_inside(
            &self.closed_traces(face)?,
            &self.unrolled_at(face),
            shares,
            self.scale.eps(),
        ))
    }

    /// Whether `place` stands further than `eps` from the curve two cylinders
    /// meet along, the conic, or the curve cast, that a trace follows, told from the box
    /// round it before the distance is sought along it: on a surface a
    /// distance is never shorter than straight across, and the box holds
    /// every point of the curve. Other traces are measured at once.
    fn far_from(&self, trace: &Trace, place: DVec3, eps: f64) -> bool {
        let [low, high] = match *trace {
            Trace::Graph { meet, from, to, .. } => meet.bounds(from, to),
            Trace::Conic {
                conic, from, to, ..
            } => conic.bounds(from, to),
            Trace::Cast(ref cast) => return cast.is_far(place, eps + self.scale.eps()),
            Trace::Segment { .. } | Trace::Round { .. } | Trace::Tilted { .. } => return false,
        };
        let room = eps + self.scale.eps();
        place.cmplt(low - room).any() || place.cmpgt(high + room).any()
    }

    /// How a face's parameters unroll into lengths.
    fn unrolled_at(&self, face: FaceId) -> Unrolling<'_> {
        match self.surface(self.face(face).surface) {
            Surface::Cylinder(cylinder) => Unrolling::Round(cylinder.radius),
            Surface::Cone(cone) => Unrolling::Cone(cone),
            Surface::Elliptic(wall) => Unrolling::Elliptic(wall),
            Surface::Sphere(sphere) => Unrolling::Sphere(sphere),
            Surface::Torus(torus) => Unrolling::Torus(torus),
            Surface::Spline(patch) => Unrolling::Patch(patch),
            Surface::Plane(_) => Unrolling::Flat,
        }
    }
}

#[cfg(test)]
mod tests;
