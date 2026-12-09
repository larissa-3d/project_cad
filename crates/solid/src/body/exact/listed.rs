//! A solid no step made: read whole from a file, each of its faces answering
//! to its rank there.

use std::collections::BTreeMap;

use super::Exact;
use crate::Body;
use crate::body::caught::caught;
use crate::body::drawn::Drawn;
use crate::brep::{self, Declined, Listing};

impl Body {
    /// The exact solid a listing describes, its count past each of its
    /// faces, drawn as it is read: one the kernel cannot draw whole is
    /// declined, as a step's result is.
    pub(crate) fn listed(listing: &Listing) -> Result<Body, Declined> {
        let exact = caught(|| {
            let brep = brep::Body::listed(listing)?;
            let drawn = Drawn::of(&brep);
            if !drawn.is_whole() {
                return Err(Declined::Undrawn);
            }
            let exact = Exact::of(brep, listing.faces.len() as u32, 0, BTreeMap::new());
            let _ = exact.drawn.set(drawn);
            Ok(exact)
        })?;
        Ok(Body::of_exact(exact))
    }
}
