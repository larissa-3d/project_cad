//! The bodies of a part as the clear text of an ISO 10303-21 file under AP214,
//! the exchange other CAD programs read: a manifold solid for each, each face
//! on its exact surface and each edge on its exact curve, in millimetres — and
//! such a file read back into a body for each solid it holds, exactly or not
//! at all.

mod facing;
mod geometry;
mod instances;
mod product;
mod read;
mod shell;

use std::collections::BTreeSet;

use crate::Body;
use crate::body::caught::quietly;
use crate::brep::{self, Declined, Listing, Scale, Unlaid};
use instances::Instances;
use read::Numbers;

/// The widest slack a body read from a file is given for its corners standing
/// off its edges, in millimetres: half a hundredth, the smallest length the
/// interface shows.
const WIDEST_SLACK: f64 = 5e-3;

/// Why a body is not written: it holds no matter, and a solid of no face says
/// nothing to the program that opens it; it is a drawing clipped behind a plane,
/// or a mesh an STL file held, made of facets rather than of exact surfaces;
/// one of its curves no STEP entity holds would take a B-spline of more pieces
/// than the cap to stand within the tolerance; or one of its faces or edges is a
/// free form, which is not written yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwritten {
    Empty,
    Faceted,
    Unfitted,
    FreeForm,
}

pub use Unwritten::{Empty, Faceted, Unfitted};

/// The body's exact solid, as [`of_bodies`] writes a part of one.
pub fn of(body: &Body, millimetres_per_unit: f64) -> Result<String, Unwritten> {
    of_bodies(std::slice::from_ref(body), millimetres_per_unit)
}

/// The exact solid of each body of one part, in their order and in
/// millimetres, declaring the widest the kernel moves a surface by at the
/// furthest of their reaches, or the widest of their slacks where a body read
/// from another file stands further off its own edges: declared finer, the
/// file would be refused when read back. One body refused refuses them all.
pub fn of_bodies(bodies: &[Body], millimetres_per_unit: f64) -> Result<String, Unwritten> {
    if bodies.iter().any(Body::is_empty) {
        return Err(Empty);
    }
    let mut instances = Instances::new(millimetres_per_unit);
    let mut solids = Vec::new();
    let mut scale = Scale::of(0.0);
    for body in bodies {
        let brep = body.brep().ok_or(Faceted)?;
        let solid = shell::written(&mut instances, &brep.listing())?;
        solids.push(format!("#{solid}"));
        scale = scale.joined(Scale::of(brep.reach()).slackened(brep.scale().slack()));
    }
    let context = product::context(&mut instances, scale.hair());
    let representation = instances.add(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',({}),#{context})",
        solids.join(",")
    ));
    product::shaped_by(&mut instances, representation);
    Ok(instances.file())
}

/// Why a file is not read: it is not the clear text of an exchange file, or
/// an instance in it does not hold what its keyword takes, by the instance
/// when one is to blame; it holds no manifold solid, or it places one in a way
/// not read; or one of its solids gives a reason of its own: a closed shell of
/// it, its outer one or a void's, lists no face, by the shell's number,
/// answered before any face of the solid is read; a face of it stands on a
/// surface of a kind the reader does not take — the first the shell lists, by
/// its number, its name and its surface's keyword; a face of it lies on a
/// B-spline surface the kernel does not hold, by the same and what is wrong with
/// it; another instance the solid
/// is made of is of a kind the reader does not take where it stands, by its
/// number and its keyword; its length unit, or the plane angle unit a cone of
/// it is written in, is none the reader makes sense of, by its number; an edge
/// it reads as the curve two surfaces meet along, or a vertex of a face, stands
/// off them further than the file's uncertainty allows, or off a B-spline surface
/// further than the kernel's own tolerance, by the edge's number;
/// an end the file trims an edge's curve at, or a polyline's end, misses the
/// edge's vertex there, by the edge's number; a corner stands so far off the
/// edges that end there that no step could be taken on the solid, or so far
/// that a ledge or a wall of it no thicker than that would be lost, by the
/// number of the edge it stands furthest off, the first of them where it stands
/// as far off several; a face faces into the solid rather than out of it, by
/// the face's number; or the kernel builds no body of what it holds, or one
/// that does not measure what it is drawn at, whole or on one of its faces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    Malformed {
        entity: Option<usize>,
    },
    NoSolid,
    PlacedSolids,
    EmptyShell {
        shell: usize,
    },
    UnheldSurface {
        face: usize,
        name: String,
        keyword: String,
    },
    UnheldPatch {
        face: usize,
        name: String,
        why: PatchFlaw,
    },
    Unheld {
        entity: usize,
        keyword: String,
    },
    UnheldUnit {
        entity: usize,
    },
    EdgeOffItsFaces {
        edge: usize,
    },
    TrimOffItsVertex {
        edge: usize,
    },
    CornerOffItsEdges {
        edge: usize,
    },
    FaceInsideOut {
        face: usize,
    },
    Declined(Declined),
}

/// What keeps the B-spline surface a face lies on from being held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchFlaw {
    Closed,
    Creased,
    Folded,
    Pointed,
    /// Reading it asks for more work than a surface is given.
    Costly,
}

/// Each instance of each manifold solid of the file as an exact body where the
/// file places it, the solids in the order of their numbers, its lengths read in millimetres and given back in units of
/// `millimetres_per_unit`, each face answering to its rank in the closed
/// shells of its solid, the outer one first and then each void's. One solid
/// declined declines the file. A solid is built with every vertex where the file
/// puts it, and again with those its loops step between made one only where the
/// first is declined `Unverified`, as a loop that does not close is; declined
/// both ways, it is for the first reason.
pub fn read(text: &str, millimetres_per_unit: f64) -> Result<Vec<Body>, Unread> {
    let listings = quietly(|| read::listings(text, millimetres_per_unit))
        .unwrap_or(Err(Unread::Declined(Declined::Panicked)))?;
    (listings.into_iter())
        .map(|(listing, numbers)| {
            let built = |listing| built(listing, &numbers, WIDEST_SLACK / millimetres_per_unit);
            built(&listing).or_else(|unread| match &numbers.stepped {
                Some(stepped) if unread == Unread::Declined(Declined::Unverified) => {
                    built(stepped).map_err(|_| unread)
                }
                _ => Err(unread),
            })
        })
        .collect()
}

/// The body of a solid's listing, given no slack past `widest`, rid of every
/// edge listed along a curve that only stands in for the file's, and held to the
/// way its faces face and to the volume it is drawn at, each face apart too, each
/// face and each edge named by its number in the file. A face turned over in its
/// loops that such a curve still bounds is not said to be: the curve may be what
/// turns it over.
fn built(listing: &Listing, numbers: &Numbers, widest: f64) -> Result<Body, Unread> {
    let inside_out = |faces: &[u32]| {
        (faces.first())
            .and_then(|&rank| numbers.faces.get(rank as usize))
            .map_or(Unread::Declined(Declined::Unverified), |&face| {
                Unread::FaceInsideOut { face }
            })
    };
    let body = Body::listed(listing, widest).map_err(|unlaid| match unlaid {
        Unlaid::CornerOff { edge } => (numbers.edges.get(edge))
            .map_or(Unread::Declined(Declined::Unverified), |&edge| {
                Unread::CornerOffItsEdges { edge }
            }),
        Unlaid::TurnedOver { faces } => {
            let within = |face: &usize| faces.contains(&(*face as u32));
            (numbers.unless_gone.iter())
                .find(|([one, other], _)| within(one) != within(other))
                .map_or_else(|| inside_out(&faces), |(_, unread)| unread.clone())
        }
        Unlaid::Declined(declined) => Unread::Declined(declined),
    })?;
    if let Some((_, unread)) = (numbers.unless_gone.iter())
        .find(|(beside, _)| !body.brep().is_some_and(|brep| gone_between(brep, *beside)))
    {
        return Err(unread.clone());
    }
    let (facing_in, measured) = quietly(|| {
        let facing_in = (body.brep())
            .and_then(|brep| facing::covered(brep, listing).or_else(|| facing::inside_out(brep)));
        (facing_in, body.measures_what_it_draws())
    })
    .ok_or(Unread::Declined(Declined::Panicked))?;
    match facing_in {
        Some(faces) => Err(inside_out(faces)),
        None if !measured => Err(Unread::Declined(Declined::Unverified)),
        None => Ok(body),
    }
}

/// Whether the edges between two faces, by their ranks in the listing, are
/// gone from the body: the two are one face, no edge of which it uses twice.
fn gone_between(body: &brep::Body, beside: [usize; 2]) -> bool {
    (body.face_ids().map(|face| body.face(face))).any(|face| {
        let mut used = BTreeSet::new();
        (beside.iter()).all(|&rank| face.numbers.contains(&(rank as u32)))
            && (face.loops.iter().flatten()).all(|coedge| used.insert(coedge.edge))
    })
}

#[cfg(test)]
mod tests;
