//! Whether a file moves anything it holds. Each solid is read where its own
//! representation writes it: nothing applies the transformation of an
//! assembly or of a mapped item (#1215), so a file of several solids holding
//! one that moves is declined rather than read with them where they do not
//! stand.

use glam::DVec3;

use super::Exchange;
use super::text::Value;
use crate::step::Unread;

impl Exchange {
    /// Whether an item-defined transformation or a mapped item of the file
    /// takes a placement onto one that stands elsewhere, or a representation
    /// is placed by any other operator, which is never read.
    pub(super) fn moves_something(&self) -> Result<bool, Unread> {
        for &number in self.instances.keys() {
            if let Some(related) =
                self.part(number, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION")
            {
                // The operator comes last, whether the record is one of a
                // complex instance or holds the inherited values too.
                let operator = related.reference(related.values.len().saturating_sub(1))?;
                if self.part(operator, "ITEM_DEFINED_TRANSFORMATION").is_none() {
                    return Ok(true);
                }
            }
            let (from, to) = if let Some(between) = self.part(number, "ITEM_DEFINED_TRANSFORMATION")
            {
                (between.reference(2)?, between.reference(3)?)
            } else if let Some(mapped) = self.part(number, "MAPPED_ITEM") {
                let map = self.expect(mapped.reference(1)?, "REPRESENTATION_MAP")?;
                (map.reference(0)?, mapped.reference(2)?)
            } else {
                continue;
            };
            if !self.stands_as(from, to) {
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
