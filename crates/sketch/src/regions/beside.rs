//! Which side of the curves bounding it an area lies on: what tells apart areas
//! the same curves bound, whatever the drawing did in between.

use super::Region;

impl Region {
    /// Whether the two areas, those of one drawing at two moments, lie on the
    /// same side of every curve that bounds them both. A trait an area lies on
    /// both sides of, going round its end, agrees with either.
    pub fn lies_beside_as(&self, other: &Self) -> bool {
        let (sides, others) = (&self.outline.on_the_left, &other.outline.on_the_left);
        sides.iter().all(|(curve, _)| {
            let mut there = others.iter().filter(|(bounding, _)| bounding == curve);
            let shared = there.clone().next().is_some();
            !shared || there.any(|side| sides.contains(side))
        })
    }
}
