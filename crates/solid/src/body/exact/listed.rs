//! A solid no step made: read whole from a file, each of its faces answering
//! to its rank there.

use std::collections::BTreeMap;

use super::Exact;
use crate::Body;
use crate::body::caught::quietly;
use crate::body::drawn::{self, Drawn};
use crate::brep::{self, Declined, Listing, Surface, Unlaid};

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

    /// Whether an exact body measures what it is drawn at: whether the volume
    /// summed over its faces is the one its triangles enclose, as near as they
    /// tell it. The two are read apart, a face's flux along its boundary in the
    /// chart of its surface and its triangles off samples laid in it, so that a
    /// chart read wrong moves one and not the other. The triangles stand within
    /// the tolerance they were cut at of the curved faces and on the flat ones,
    /// but for the hair the body is laid at, so that they enclose what it
    /// measures but for that thickness over that area.
    pub(crate) fn measures_what_it_draws(&self) -> bool {
        let Some(exact) = self.exact() else {
            return true;
        };
        let (brep, drawn) = (exact.brep(), exact.drawn());
        let flat = |id| matches!(brep.surface(brep.face(id).surface), Surface::Plane(_));
        let chords = drawn::tolerance(brep) * drawn.area(|id| !flat(id));
        let hairs = brep.scale().hair() * drawn.area(|_| true);
        let off = (brep.volume() - drawn.volume()).abs();
        off <= chords + hairs
    }
}
