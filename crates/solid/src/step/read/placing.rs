//! Where a file places what it holds. A solid stands where its representation
//! writes it, then is taken up by each item-defined transformation placing
//! that representation, or one sharing its coordinates, in another: from the
//! frame it names among the first's items onto the one among the second's. A
//! placement by any other operator, between frames the two do not hold, or of
//! one representation several times over is not read. Nothing applies a mapped
//! item either, so a file of several solids mapping one elsewhere is declined
//! rather than read with them where they do not stand.

use std::collections::BTreeSet;

use glam::{DAffine3, DMat3, DVec3};

use super::Exchange;
use super::text::Value;
use crate::step::Unread;

/// A representation placed in another by the operator of their relationship.
struct Placement {
    child: usize,
    parent: usize,
    operator: usize,
}

impl Exchange {
    /// The motion from the coordinates of `representation` to where the file
    /// places them: none where a placement on the way up is not read, or comes
    /// back on itself.
    pub(super) fn placed_from(
        &mut self,
        mut representation: usize,
    ) -> Result<Option<DAffine3>, Unread> {
        let placements = self.placements()?;
        let mut placed = DAffine3::IDENTITY;
        let mut met = BTreeSet::new();
        while !met.contains(&representation) {
            let shared = self.sharing(representation);
            let above: Vec<&Placement> = (placements.iter())
                .filter(|placement| shared.contains(&placement.child))
                .collect();
            met.extend(shared);
            let [placement] = above[..] else {
                return Ok(above.is_empty().then_some(placed));
            };
            let Some(motion) = self.motion(placement)? else {
                break;
            };
            placed = motion * placed;
            representation = placement.parent;
        }
        Ok(None)
    }

    /// `representation` and every one sharing its coordinates: those a
    /// relationship with no transformation links to it, however far.
    fn sharing(&self, representation: usize) -> BTreeSet<usize> {
        let mut shared = BTreeSet::from([representation]);
        loop {
            let before = shared.len();
            for records in self.instances.values() {
                if let [record] = records.as_slice()
                    && matches!(
                        record.keyword.as_str(),
                        "SHAPE_REPRESENTATION_RELATIONSHIP" | "REPRESENTATION_RELATIONSHIP"
                    )
                    && let [_, _, Value::Reference(one), Value::Reference(other)] =
                        record.values.as_slice()
                    && (shared.contains(one) || shared.contains(other))
                {
                    shared.extend([one, other]);
                }
            }
            if shared.len() == before {
                return shared;
            }
        }
    }

    /// Each relationship of the file that carries a transformation, its first
    /// representation placed in its second.
    fn placements(&self) -> Result<Vec<Placement>, Unread> {
        let mut placements = Vec::new();
        for &number in self.instances.keys() {
            let Some(related) =
                self.part(number, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION")
            else {
                continue;
            };
            // The operator comes last, and the two representations are in the
            // record itself where the instance is not a complex one.
            let operator = related.reference(related.values.len().saturating_sub(1))?;
            let between = (self.part(number, "REPRESENTATION_RELATIONSHIP")).unwrap_or(related);
            placements.push(Placement {
                child: between.reference(2)?,
                parent: between.reference(3)?,
                operator,
            });
        }
        Ok(placements)
    }

    /// The motion taking the child's frame onto the parent's, each read in the
    /// units of the representation holding it, whichever of the two the
    /// operator names first: none for an operator not read.
    fn motion(&mut self, placement: &Placement) -> Result<Option<DAffine3>, Unread> {
        let Some(operator) = self.part(placement.operator, "ITEM_DEFINED_TRANSFORMATION") else {
            return Ok(None);
        };
        let (first, second) = (operator.reference(2)?, operator.reference(3)?);
        for (own, target) in [(first, second), (second, first)] {
            if let (Some(from), Some(onto)) = (
                self.frame(placement.child, own)?,
                self.frame(placement.parent, target)?,
            ) {
                return Ok(Some(onto * from.inverse()));
            }
        }
        Ok(None)
    }

    /// The frame of the placement `item` of `representation`, in its units:
    /// none where it holds no such item, or one that is no placement read.
    fn frame(&mut self, representation: usize, item: usize) -> Result<Option<DAffine3>, Unread> {
        let representation = self.entity(representation)?;
        if !representation.references(1)?.contains(&item) {
            return Ok(None);
        }
        let context = representation.reference(2)?;
        self.read_in(context)?;
        Ok(self.seat(item).map(|[origin, axis, across]| {
            let turned = DMat3::from_cols(across, axis.cross(across), axis);
            DAffine3::from_mat3_translation(turned, origin)
        }))
    }

    /// Whether a mapped item of the file takes a placement onto one that
    /// stands elsewhere.
    pub(super) fn maps_something(&self) -> Result<bool, Unread> {
        for &number in self.instances.keys() {
            let Some(mapped) = self.part(number, "MAPPED_ITEM") else {
                continue;
            };
            let map = self.expect(mapped.reference(1)?, "REPRESENTATION_MAP")?;
            if !self.stands_as(map.reference(0)?, mapped.reference(2)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether two items are one, or two placements standing alike. An item
    /// that does not read as a placement stands as no other.
    fn stands_as(&self, from: usize, to: usize) -> bool {
        from == to
            || matches!((self.seat(from), self.seat(to)), (Some(from), Some(to)) if from == to)
    }

    /// The origin of a placement, its axis, and its reference direction made
    /// square to the axis, a direction left unset being the standard's own.
    fn seat(&self, number: usize) -> Option<[DVec3; 3]> {
        let placement = self.expect(number, "AXIS2_PLACEMENT_3D").ok()?;
        let along = |rank: usize, unset: DVec3| match placement.value(rank) {
            Ok(Value::Unset) => Some(unset),
            _ => self.direction(placement.reference(rank).ok()?).ok(),
        };
        let origin = self.point(placement.reference(1).ok()?).ok()?;
        let axis = along(2, DVec3::Z)?;
        let reference = along(3, DVec3::X)?;
        let across = (reference - axis * axis.dot(reference)).try_normalize()?;
        Some([origin, axis, across])
    }
}
