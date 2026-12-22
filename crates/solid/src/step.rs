//! A body as the clear text of an ISO 10303-21 file under AP214, the exchange
//! other CAD programs read: one manifold solid, each face on its exact
//! surface and each edge on its exact curve, in millimetres — and such a file
//! read back into a body for each solid it holds, exactly or not at all.

mod facing;
mod geometry;
mod instances;
mod product;
mod read;
mod shell;

use crate::Body;
use crate::body::caught::quietly;
use crate::brep::{Declined, Listing, Scale};
use instances::Instances;

/// Why a body is not written: it is a drawing clipped behind a plane, or a
/// mesh an STL file held, made of facets rather than of exact surfaces; or one of
/// its curves no STEP entity holds would take a B-spline of more pieces than
/// the cap to stand within the tolerance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwritten {
    Faceted,
    Unfitted,
}

pub use Unwritten::{Faceted, Unfitted};

/// The body's exact solid in millimetres, declaring the widest the kernel
/// moves a surface by at the body's reach.
pub fn of(body: &Body, millimetres_per_unit: f64) -> Result<String, Unwritten> {
    let brep = body.brep().ok_or(Faceted)?;
    let mut instances = Instances::new(millimetres_per_unit);
    let solid = shell::written(&mut instances, &brep.listing())?;
    let context = product::context(&mut instances, Scale::HAIR * Scale::of(brep.reach()).eps());
    let representation = instances.add(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{context})"
    ));
    product::shaped_by(&mut instances, representation);
    Ok(instances.file())
}

/// Why a file is not read: it is not the clear text of an exchange file, or
/// an instance in it does not hold what its keyword takes, by the instance
/// when one is to blame; it holds no manifold solid, or several it moves by a
/// transformation, which is not read, by how many it holds; or one of its
/// solids gives a reason of its own: a face of it stands on a surface of a kind the reader does not
/// take — the first the shell lists, by its number, its name and its
/// surface's keyword; another instance the solid is made of is of a kind the
/// reader does not take where it stands, by its number and its keyword; its
/// length unit, or the plane angle unit a cone of it is written in, is none
/// the reader makes sense of, by its number; an edge it reads as the curve
/// two surfaces meet along, or a vertex of a face, stands off them further
/// than the file's uncertainty allows, by the edge's number; an end the file
/// trims an edge's curve at, or a polyline's end, misses the edge's vertex
/// there, by the edge's number; a face faces into the solid rather than out
/// of it, by the face's number; or the kernel builds no body of what it
/// holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    Malformed {
        entity: Option<usize>,
    },
    NoSolid,
    PlacedSolids {
        count: usize,
    },
    UnheldSurface {
        face: usize,
        name: String,
        keyword: String,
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
    FaceInsideOut {
        face: usize,
    },
    Declined(Declined),
}

/// Each manifold solid of the file as an exact body, in the order of their
/// numbers, its lengths read in millimetres and given back in units of
/// `millimetres_per_unit`, each face answering to its rank in the closed
/// shells of its solid, the outer one first and then each void's. One solid
/// declined declines the file.
pub fn read(text: &str, millimetres_per_unit: f64) -> Result<Vec<Body>, Unread> {
    let listings = quietly(|| read::listings(text, millimetres_per_unit))
        .unwrap_or(Err(Unread::Declined(Declined::Panicked)))?;
    (listings.into_iter())
        .map(|(listing, faces)| built(&listing, &faces))
        .collect()
}

/// The body of a solid's listing, held to the way its faces face, each face
/// named by its number in the file.
fn built(listing: &Listing, faces: &[usize]) -> Result<Body, Unread> {
    let body = Body::listed(listing).map_err(Unread::Declined)?;
    let inside_out = match body.brep() {
        Some(brep) => {
            quietly(|| facing::inside_out(brep)).ok_or(Unread::Declined(Declined::Panicked))?
        }
        None => None,
    };
    match inside_out {
        Some(rank) => Err(faces
            .get(rank)
            .map_or(Unread::Declined(Declined::Unverified), |&face| {
                Unread::FaceInsideOut { face }
            })),
        None => Ok(body),
    }
}
