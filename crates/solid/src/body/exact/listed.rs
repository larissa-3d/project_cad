//! A solid no step made: read whole from a file, each of its faces answering
//! to its rank there.

use std::collections::BTreeMap;

use super::Exact;
use crate::Body;
use crate::body::caught::quietly;
use crate::body::drawn::Drawn;
use crate::brep::{self, Declined, Listing, Unlaid};

impl Body {
    /// The exact solid a listing describes, its count past each of its
    /// faces, drawn as it is read: one the kernel cannot draw whole is
    /// declined, as a step's result is, and one whose corners stand off its
    /// edges by more than the `widest` slack it may be given is refused.
    pub(crate) fn listed(listing: &Listing, widest: f64) -> Result<Body, Unlaid> {
        let exact = quietly(|| {
            let brep = brep::Body::listed(listing, widest)?;
            let drawn = Drawn::of(&brep);
            if !drawn.is_whole() {
                return Err(Unlaid::Declined(Declined::Undrawn));
            }
            let exact = Exact::of(brep, listing.faces.len() as u32, 0, BTreeMap::new());
            let _ = exact.drawn.set(drawn);
            Ok(exact)
        })
        .unwrap_or(Err(Unlaid::Declined(Declined::Panicked)))?;
        Ok(Body::of_exact(exact))
    }
}
