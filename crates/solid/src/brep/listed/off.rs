//! How far a body laid from its listing stands off itself (#1290). A corner
//! is written where its program put it: a ten-millionth off the edges that
//! end there, or off a face round it, where no place is on all of them — two
//! rounds side by side whose centres are a hair apart, a round a hair too
//! wide for the flanks it runs into. A step finds the end of an edge by the
//! corner standing there, and a corner further off than the tolerance is the
//! end of none: the edge's stretch is lost, the face it bounds with it, and
//! the step is refused wherever it is laid.

use crate::brep::listing::Listing;
use crate::brep::scale::Scale;
use crate::brep::topology::Body;

/// How many stretches of an edge its curve is held to its faces between.
const STRETCHES: u32 = 16;

/// How many times its gap to a surface a corner is allowed for: what a step
/// holds it to is not the surface but where another edge crosses it, further
/// off the more that edge leans, by the gap over the sine of their angle.
/// Twice covers an edge leaning by thirty degrees, and two walls either side
/// of the corner they share. An edge grazing its surface nearer than that is
/// promised nothing.
const LEANING: f64 = 2.0;

/// What the slack is past what was measured, for the rounding of a later
/// step's own measure of it.
const SPARE: f64 = 1.01;

/// The furthest an edge is trimmed from the corner it ends at, hence that
/// corner from the edge's curve; and the furthest a corner stands off a
/// surface it lies on, or an edge off a face it bounds.
struct Off {
    ends: f64,
    faces: f64,
}

impl Off {
    fn of(body: &Body) -> Off {
        let ends = (body.edges.iter())
            .filter_map(|edge| edge.ends.map(|ends| (edge, ends)))
            .flat_map(|(edge, ends)| {
                let trimmed = [edge.from, edge.to].map(|at| body.curve(edge.curve).point(at));
                let [start, end] = ends.map(|end| body.vertex(end).point);
                [trimmed[0].distance(start), trimmed[1].distance(end)]
            });
        let corners = body.vertices.iter().flat_map(|vertex| {
            (vertex.on.iter()).map(|&on| body.surface(on).distance(vertex.point).abs())
        });
        let edges = body.faces.iter().flat_map(|face| {
            let surface = body.surface(face.surface);
            face.loops.iter().flatten().flat_map(move |coedge| {
                let edge = body.edge(coedge.edge);
                (0..=STRETCHES).map(move |rank| {
                    let share = f64::from(rank) / f64::from(STRETCHES);
                    let at = edge.from + (edge.to - edge.from) * share;
                    surface.distance(body.point_on(coedge.edge, at)).abs()
                })
            })
        });
        Off {
            ends: ends.fold(0.0, f64::max),
            faces: corners.chain(edges).fold(0.0, f64::max),
        }
    }
}

impl Body {
    /// The slack to lay the body again at for every corner of it to stand
    /// where its edges end and on its faces; none where they do at its own
    /// tolerance. A body with no slack is held to the gaps as they are, so
    /// that one whose corners lie within the tolerance of its reach is left
    /// as it was laid, whatever its edges lean by.
    pub(super) fn slack_wanted(&self) -> Option<f64> {
        let Off { ends, faces } = Off::of(self);
        let needed = ends.max(LEANING * faces);
        let held = if self.scale.slack() == 0.0 {
            ends.max(faces)
        } else {
            needed
        };
        (held > self.scale.eps()).then_some(SPARE * needed)
    }
}

/// The edge of a listing, by its rank, that stands furthest off the corners it
/// ends at and the faces it bounds there: the first listed of those standing as
/// far, within the tolerance of its reach.
pub(super) fn furthest(listing: &Listing) -> usize {
    let mut off = vec![0.0_f64; listing.edges.len()];
    for (rank, edge) in listing.edges.iter().enumerate() {
        for (at, end) in ([edge.from, edge.to].into_iter()).zip(edge.ends.into_iter().flatten()) {
            off[rank] = off[rank].max(edge.curve.point(at).distance(listing.vertices[end]));
        }
    }
    for face in &listing.faces {
        for &(rank, _) in face.loops.iter().flatten() {
            let edge = &listing.edges[rank];
            let along = [edge.from, edge.to].map(|at| edge.curve.point(at));
            let ends = edge
                .ends
                .into_iter()
                .flatten()
                .map(|end| listing.vertices[end]);
            off[rank] = (along.into_iter().chain(ends))
                .map(|point| face.surface.distance(point).abs())
                .fold(off[rank], f64::max);
        }
    }
    let reach = (listing.vertices.iter())
        .map(|point| point.abs().max_element())
        .fold(0.0, f64::max);
    let most = off.iter().copied().fold(0.0, f64::max) - Scale::of(reach).eps();
    off.iter().position(|&off| off >= most).unwrap_or(0)
}

#[cfg(test)]
mod tests;
