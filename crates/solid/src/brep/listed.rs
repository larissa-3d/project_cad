//! A body built from its listing, as a file describes it: no operation laid
//! it, so it is laid here the way an operation lays its result, its rings and
//! its balls first read in charts no edge of it runs along the cut or through
//! a pole of (`listed/charted.rs`), the curves of a face shared onto another's
//! wall read from that wall (`listed/rewalled.rs`) — and laid again where the
//! file writes its corners a hair off its edges (`listed/off.rs`), so long as
//! nothing of it is lost by that (`listed/room.rs`).

mod charted;
mod off;
mod rewalled;
mod room;

use super::Declined;
use super::assembly::tidied;
use super::curve::Curve;
use super::laying::Laying;
use super::listing::Listing;
use super::scale::Scale;
use super::surface::{Cylinder, Surface};
use super::topology::{Body, Coedge, CurveId, Edge, EdgeId, Face, SurfaceId, Vertex, VertexId};

/// How many times a listing is laid at most: at the tolerance of its reach,
/// at the slack that laying asks for, and again while one wall taken for
/// another leaves a corner further off than the slack. Three were the most
/// seen to be needed.
const LAYINGS: usize = 6;

/// Where along an edge, as shares of it, a face is held against a surface
/// already laid: at its ends and at both its thirds. Its ends and its middle
/// would not do: a whole circle's are the two ends of one diameter, which
/// every plane through that diameter holds, and the disc a post ends in was
/// laid on the wall leaning through it.
const PLACES: [f64; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];

/// Why a listing is laid into no body: a corner stands too far off its edges,
/// by the rank of the edge it stands furthest off, the loops of a face run round
/// it the wrong way for the side it faces, by the ranks it answers to, or the
/// kernel declines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unlaid {
    CornerOff { edge: usize },
    TurnedOver { faces: Vec<u32> },
    Declined(Declined),
}

impl From<Declined> for Unlaid {
    fn from(declined: Declined) -> Unlaid {
        Unlaid::Declined(declined)
    }
}

impl Body {
    /// The body `listing` describes, each face answering to its rank in it,
    /// each ring and ball of it read in the chart its edges leave free, laid at
    /// the tolerance of its reach; and where its corners stand off their edges
    /// or their faces by more than that, laid again from the listing at the
    /// slack they ask for, until they stand within it.
    /// Widening the scale of the body already laid would not do: a wall the
    /// file writes twice, a hair apart, is two surfaces there, and at the
    /// slack two surfaces of one body no place may lie on both of, where laid
    /// again it is one. Refused by its edge where the corners ask for more
    /// than `widest`, or for so much that two places of the body, nearer one
    /// another than twice it, would be taken for one: two that each move by a
    /// slack meet there. Declined `Unverified` where no slack is found to hold
    /// the corners.
    pub(crate) fn listed(listing: &Listing, widest: f64) -> Result<Body, Unlaid> {
        let bare = Body::bare(listing).charted();
        let plain = bare.laid(0.0)?;
        let Some(mut slack) = plain.slack_wanted() else {
            return Ok(plain);
        };
        for _ in 1..LAYINGS {
            if slack > widest || plain.crowded(2.0 * slack) {
                let edge = off::furthest(listing);
                return Err(Unlaid::CornerOff { edge });
            }
            let body = bare.laid(slack)?;
            match body.slack_wanted() {
                Some(wanted) => slack = wanted,
                None => return Ok(body),
            }
        }
        Err(Declined::Unverified.into())
    }

    /// The body `listing` describes, laid by nothing yet: every face on a
    /// surface of its own and every edge on its own curve, no corner said to
    /// lie on a surface.
    fn bare(listing: &Listing) -> Body {
        let mut body = Body::empty();
        body.surfaces = listing
            .faces
            .iter()
            .map(|face| face.surface.clone())
            .collect();
        body.curves = listing
            .edges
            .iter()
            .map(|edge| edge.curve.clone())
            .collect();
        body.vertices = (listing.vertices.iter())
            .map(|&point| Vertex {
                point,
                on: Vec::new(),
            })
            .collect();
        body.edges = (listing.edges.iter().enumerate())
            .map(|(rank, edge)| Edge {
                curve: CurveId(rank as u32),
                ends: edge.ends.map(|ends| ends.map(|end| VertexId(end as u32))),
                from: edge.from,
                to: edge.to,
            })
            .collect();
        body.faces = (listing.faces.iter().enumerate())
            .map(|(rank, face)| Face {
                surface: SurfaceId(rank as u32),
                flipped: !face.outward,
                loops: (face.loops.iter())
                    .map(|lap| {
                        lap.iter()
                            .map(|&(edge, forward)| Coedge {
                                edge: EdgeId(edge as u32),
                                forward,
                            })
                            .collect()
                    })
                    .collect(),
                numbers: vec![rank as u32],
                poles: Vec::new(),
            })
            .collect();
        // What a trimmed patch reaches is read inside its edges, traced within
        // the scale: that of the edges first, then that of what it was found to
        // reach, no less than what it does.
        if body.holds_a_patch() {
            body.scale = Scale::of(body.reach_of_edges());
            body.scale = Scale::of(body.reach());
        }
        body
    }

    /// The body, a bare one, laid once with `slack` for its scale's. Its
    /// surfaces are shared where a raise or a turn would share them, at the
    /// body's tolerance, the circles of a face shared onto a cylinder put
    /// round its axis and the curves two walls meet along read from the
    /// reference of the one it is laid on, and each corner lies on the
    /// surfaces of the faces round it; the sides of its edges and the poles of
    /// its faces are read again off the rest. Tidied and verified as an
    /// operation's result is: a listing that bounds no solid is declined.
    fn laid(&self, slack: f64) -> Result<Body, Declined> {
        let mut body = self.clone();
        if body.holds_a_patch() {
            body.scale = body.scale.slackened(slack);
        }
        let scale = Scale::of(body.reach()).slackened(slack);
        let mut laying = Laying::new(scale.eps());
        let mut faces = std::mem::take(&mut body.faces);
        for face in &mut faces {
            let places: Vec<_> = (face.loops.iter().flatten())
                .flat_map(|coedge| {
                    let edge = body.edge(coedge.edge);
                    PLACES.map(|share| {
                        let at = edge.from + (edge.to - edge.from) * share;
                        body.curve(edge.curve).point(at)
                    })
                })
                .collect();
            let own = body.surface(face.surface);
            face.surface = laying.surface(own.clone(), &places);
            let laid = laying.body.surface(face.surface);
            if let Surface::Cylinder(wall) = laid
                && laid != own
            {
                centre_circles(&mut body, face, wall);
            }
            body.rewalled(face, laid, scale.eps());
            for coedge in face.loops.iter().flatten() {
                for end in body.edge(coedge.edge).ends.into_iter().flatten() {
                    let on = &mut body.vertices[end.0 as usize].on;
                    if let Err(at) = on.binary_search(&face.surface) {
                        on.insert(at, face.surface);
                    }
                }
            }
        }
        body.surfaces = laying.body.surfaces;
        body.scale = scale;
        body.arrivals = vec![scale; body.surfaces.len()];
        let mut body = tidied(body, faces, &[])?;
        body.scale = body.scale.joined(Scale::of(body.reach()));
        body.arrivals = vec![body.scale; body.surfaces.len()];
        Ok(body)
    }
}

/// Puts each circle of `face` round the axis of `wall` back on that axis, as
/// an operation lays them: a face shared onto a wall a hair off its own axis
/// would keep its circles off the wall, and no angle would then open its band.
fn centre_circles(body: &mut Body, face: &Face, wall: &Cylinder) {
    for coedge in face.loops.iter().flatten() {
        let curve = body.edge(coedge.edge).curve;
        if let Curve::Circle(circle) = &mut body.curves[curve.0 as usize]
            && circle.axis.cross(wall.axis).length() <= Scale::RELATIVE
        {
            circle.center = wall.origin + wall.axis * wall.axis.dot(circle.center - wall.origin);
        }
    }
}
