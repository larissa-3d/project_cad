//! What a corner asked for is, before anything is cut: which one two sides
//! mean, whether it takes the cut, and whether a cut already stands on it to be
//! changed in place.

use glam::DVec2;

use super::{CornerCutId, CutRefused, CutShape, CutSide};
use crate::corner::Corner;
use crate::sketch::{PointId, Sketch};

impl Sketch {
    /// The corner two sides name: where they meet — or, two sides meeting at
    /// both their ends, the end nearest `near`, named by its point and the two
    /// sides, whatever else ends there.
    pub fn corner_between(
        &self,
        first: CutSide,
        second: CutSide,
        near: DVec2,
    ) -> Result<Corner, CutRefused> {
        let ends = self.corners_between(first, second);
        let away = |end: &PointId| self.point(*end).distance(near);
        match ends[..] {
            [] => Err(CutRefused::NoCorner),
            [_] => Ok(Corner::Between(first, second)),
            _ => ends
                .iter()
                .min_by(|one, other| away(one).total_cmp(&away(other)))
                .map(|end| Corner::BetweenAt(*end, first, second))
                .ok_or(CutRefused::NoCorner),
        }
    }

    /// Why a chamfer cannot take a corner because of what its sides are —
    /// nothing when it can.
    pub fn refuses_a_chamfer(&self, corner: Corner) -> Option<CutRefused> {
        let (_, first, second) = self.sides_of(corner)?;
        first.refuses_a_chamfer().or(second.refuses_a_chamfer())
    }

    /// Whether a corner is there to be cut: two sides ending at it, neither of
    /// them an axis an ellipse stands on.
    pub fn is_there_to_cut(&self, corner: Corner) -> bool {
        self.sides_of(corner).is_some_and(|(point, first, second)| {
            self.corner_to_cut(point, first, second).is_some()
        })
    }

    /// Whether two names are of one corner: the same point between the same two
    /// sides, whichever was named first and however each was named.
    pub fn is_the_same_corner(&self, one: Corner, other: Corner) -> bool {
        let (Some((point, first, second)), Some(other)) =
            (self.sides_of(one), self.sides_of(other))
        else {
            return false;
        };
        other == (point, first, second) || other == (point, second, first)
    }

    /// The cut whose group these corners are, whole and nothing more, when
    /// `shape` is of the same kind — a fillet for a fillet, a chamfer in the
    /// same mode for a chamfer, its sides named in the order it measures them.
    /// Its values then change in place, each cut keeping its sides and whether
    /// it is construction; any other gesture cuts each corner again, into a
    /// group of its own.
    pub fn whole_group_at(&self, corners: &[Corner], shape: CutShape) -> Option<CornerCutId> {
        let cuts: Vec<CornerCutId> = corners
            .iter()
            .map(|corner| {
                let (point, first, second) = self.sides_of(*corner)?;
                let cut = self.cut_standing_between(point, first, second)?;
                let in_order = self.corner_cuts()[cut.0].sides == [first, second];
                (in_order || !shape.measures_from_a_side()).then_some(cut)
            })
            .collect::<Option<_>>()?;
        let first = *cuts.first()?;
        let group = self.cuts_grouped_with(first);
        let whole = group.len() == cuts.len() && cuts.iter().all(|cut| group.contains(cut));
        let alike = self.corner_cuts()[first.0].shape.is_of_the_kind_of(shape);
        (whole && alike).then_some(first)
    }
}

impl CutShape {
    /// Whether the two take the same values: two fillets, or two chamfers in
    /// one mode.
    pub fn is_of_the_kind_of(self, other: Self) -> bool {
        match (self, other) {
            (Self::Fillet { .. }, Self::Fillet { .. }) => true,
            (Self::Chamfer(one), Self::Chamfer(other)) => {
                std::mem::discriminant(&one) == std::mem::discriminant(&other)
            }
            _ => false,
        }
    }
}
