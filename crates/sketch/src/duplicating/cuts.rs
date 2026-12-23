//! The corner cuts of what is copied, cut the same way on the copy.

use std::collections::BTreeMap;

use super::Pairing;
use crate::corner_cut::{CornerCut, CornerCutId, CutSide};
use crate::sketch::{PointId, Sketch};

impl Sketch {
    /// Cuts every corner whose two sides were copied the same way on the copy,
    /// at the copy of its point, each group laid together staying one group
    /// of its own. Each cut comes back beside the one it copies, its sides
    /// named in the same order.
    ///
    /// Over a copy standing already, a cut standing at the corner is given the
    /// original's values in its own place, one taken off by hand stays off —
    /// even once the original's corner is cut again, which gives it another
    /// rank — and one whose original is no longer cut is taken off.
    pub(super) fn cut_the_copies(
        &mut self,
        standing: &Pairing,
        sides: &[(CutSide, CutSide)],
        points: &[(PointId, PointId)],
    ) -> Vec<(CornerCutId, CornerCutId)> {
        let copy_of = |side: CutSide| {
            sides
                .iter()
                .find(|(was, _)| *was == side)
                .map(|(_, now)| *now)
        };
        let point_of = |point: PointId| {
            points
                .iter()
                .find(|(was, _)| *was == point)
                .map(|(_, now)| *now)
        };
        let originals: BTreeMap<_, _> = self.live_corner_cuts().collect();
        let fresh = self.fresh_cut_group();
        let mut groups: Vec<(usize, usize)> = Vec::new();
        let mut cut = Vec::new();
        for (original_id, original) in &originals {
            let (original_id, original) = (*original_id, *original);
            let (Some(corner), Some(first), Some(second)) = (
                point_of(original.corner),
                copy_of(original.sides[0]),
                copy_of(original.sides[1]),
            ) else {
                continue;
            };
            let paired = standing
                .cuts
                .iter()
                .find(|(was, _)| {
                    let was = self.corner_cuts()[was.0];
                    let swapped = [original.sides[1], original.sides[0]];
                    was.corner == original.corner
                        && (was.sides == original.sides || was.sides == swapped)
                })
                .map(|(_, copy)| *copy);
            let over = paired
                .filter(|copy| !self.is_erased_cut(*copy))
                .or_else(|| self.cut_standing_between(corner, first, second));
            if let (Some(taken_off), None) = (paired, over) {
                cut.push((original_id, taken_off));
                continue;
            }
            let group = match groups.iter().find(|(was, _)| *was == original.group) {
                Some((_, now)) => *now,
                None => {
                    let now = over
                        .map(|over| self.corner_cuts()[over.0].group)
                        .filter(|group| groups.iter().all(|(_, taken)| taken != group))
                        .unwrap_or(fresh + groups.len());
                    groups.push((original.group, now));
                    now
                }
            };
            let copy = CornerCut {
                corner,
                sides: [first, second],
                group,
                ..original
            };
            let (shape, construction) = (copy.shape, copy.construction);
            let laid = match over {
                Some(over) => {
                    self.cut_again_in_place(over, copy);
                    Ok(over)
                }
                None => self.cut_corner_at(corner, first, second, shape, construction, group),
            };
            if let Ok(id) = laid {
                cut.push((original_id, id));
            }
        }
        for (original, copy) in standing.cuts.iter().copied() {
            if cut.iter().any(|(_, kept)| *kept == copy) {
                continue;
            }
            // A side trimmed by hand is no copy any more, and the cut went to
            // the piece left at the corner.
            if originals.contains_key(&original) && !self.is_erased_cut(copy) {
                cut.push((original, copy));
            } else {
                self.take_cut_off(copy);
            }
        }
        cut
    }

    /// Gives a cut everything another says, in its own rank: what hangs on it
    /// follows its side, and what the new shape does not offer is let go.
    fn cut_again_in_place(&mut self, id: CornerCutId, again: CornerCut) {
        let swapped = self.corner_cuts[id.0].sides[0] != again.sides[0];
        self.corner_cuts[id.0] = again;
        if swapped {
            self.follow_the_sides_swapped(id);
        }
        self.keep_what_the_shape_offers(id);
        self.write_cuts_as(&[id], [None, None]);
    }
}
