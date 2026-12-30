//! A solid no step made: read whole from a file, each of its faces answering
//! to its rank there.

use std::collections::BTreeMap;

use glam::DVec3;

use super::Exact;
use crate::Body;
use crate::body::caught::quietly;
use crate::body::drawn::{self, Drawn};
use crate::brep::{self, Declined, Listing, Surface, Unlaid};

/// How far what a face counts for in the volume stands from what its triangles
/// enclose, and how far they may leave it: over its area, and along its rim.
#[derive(Clone, Copy, Default)]
struct Gap {
    off: f64,
    over_its_area: f64,
    along_its_rim: f64,
}

impl Gap {
    fn and(self, other: Gap) -> Gap {
        Gap {
            off: self.off + other.off,
            over_its_area: self.over_its_area + other.over_its_area,
            along_its_rim: self.along_its_rim + other.along_its_rim,
        }
    }

    fn is_told(&self) -> bool {
        self.off.abs() <= self.over_its_area + self.along_its_rim
    }
}

impl Body {
    /// The exact solid a listing describes, its count past each of its
    /// faces, drawn as it is read: one the kernel cannot draw whole is
    /// declined, as a step's result is, and one whose corners stand off its
    /// edges by more than the `widest` slack it may be given is refused, as is
    /// one with a face turned over in its loops, before it is drawn: what
    /// comes of drawing it names no face. One with a figure not told is declined
    /// first, since nothing says which of its faces is wrong, if any.
    pub(crate) fn listed(listing: &Listing, widest: f64) -> Result<Body, Unlaid> {
        let exact = quietly(|| {
            let brep = brep::Body::listed(listing, widest)?;
            if brep.untold() {
                return Err(Unlaid::Declined(Declined::Unproven));
            }
            if let Some(face) = brep.turned_over() {
                let faces = brep.face(face).numbers.clone();
                return Err(Unlaid::TurnedOver { faces });
            }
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

    /// Whether an exact body measures what it is drawn at, as near as its
    /// triangles tell it: whether what each of its faces counts for in the
    /// volume, seen from the middle of the body, is what the triangles cut
    /// from it enclose with that point, and what they all count for together
    /// what all the triangles enclose. The two are read apart, a face's flux
    /// along its boundary in the chart of its surface and its triangles off
    /// samples laid in it, so that a chart read wrong moves one and not the
    /// other. The triangles stand within the view's share of how far the body
    /// stands from the origin, or nearer, of a curved face and on a flat one,
    /// their boundary as near a bent edge and on a straight one, but for the
    /// hair the body is laid at: a face's enclose what it counts for but for
    /// that thickness over its area and along its rim, and all of them, each
    /// rim that of two faces, but for the thickness over the areas alone. A
    /// face too thin to be drawn has no triangles to give an area: it is given
    /// the same thickness over its exact one, many times the matter it can
    /// hold. Faces folded onto each other, some of their triangles left out,
    /// are held together.
    pub(crate) fn measures_what_it_draws(&self) -> bool {
        let Some(exact) = self.exact() else {
            return true;
        };
        let (brep, drawn) = (exact.brep(), exact.drawn());
        let mut gaps = gaps(brep, drawn);
        let whole = (gaps.iter().copied()).fold(Gap::default(), Gap::and);
        if !(Gap {
            along_its_rim: 0.0,
            ..whole
        })
        .is_told()
        {
            return false;
        }
        if gaps.iter().all(Gap::is_told) {
            return true;
        }
        let Some(cutting) = drawn.cutting else {
            return false;
        };
        let mut together: Vec<usize> = (0..gaps.len()).collect();
        for faces in brep.folded(cutting) {
            let [kept, joined] = faces.map(|face| together[face.0 as usize]);
            if kept != joined {
                gaps[kept] = gaps[kept].and(std::mem::take(&mut gaps[joined]));
                for label in together.iter_mut().filter(|label| **label == joined) {
                    *label = kept;
                }
            }
        }
        gaps.iter().all(Gap::is_told)
    }
}

/// The gap of each face of `brep`, by its rank.
fn gaps(brep: &brep::Body, drawn: &Drawn) -> Vec<Gap> {
    // Not `drawn::tolerance`: far away a round wall's volume is off by more (#1353).
    let chord = drawn::DRAWN * brep.reach_from_the_origin();
    let hair = brep.scale().hair();
    let middle = (brep.bounds()).map_or(DVec3::ZERO, |(low, high)| (low + high) / 2.0);
    let shares = brep.shares(middle);
    let enclosed = drawn.shares(middle, shares.len());
    (brep.face_ids().zip(shares).zip(enclosed))
        .map(|((id, share), [volume, area])| {
            let flat = matches!(brep.surface(brep.face(id).surface), Surface::Plane(_));
            let area = if area > 0.0 { area } else { brep.area(id) };
            Gap {
                off: share.volume - volume,
                over_its_area: if flat { hair } else { chord + hair } * area,
                along_its_rim: chord * share.bent_rim + hair * share.rim,
            }
        })
        .collect()
}
