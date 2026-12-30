//! The most a run gives its blend (#1417): the least radius of the corners the
//! matter is within, where an arc set back comes to a point, the middle of the
//! corner. The flat face has a sharp corner there, which the two sides beside
//! the arc are set back to. Or, where that is less, the height of the walls
//! ([`super::foot`], #1423).

use std::collections::BTreeMap;

use glam::DVec3;

use super::outline::{Outline, Piece};
use super::{Corner, TangentRun};
use crate::body::exact::wedge::too_short;
use crate::brep::{self, Curve, Scale};

/// Whether an arc of `radius` the matter is within, set back by `value`, is a
/// point to the kernel.
fn comes_to_a_point(radius: f64, value: f64, scale: Scale) -> bool {
    radius - value <= scale.eps()
}

impl TangentRun {
    /// For each side a blend of `value` sets back to a point, that point: one
    /// for sides that follow each other round one corner.
    pub fn points(&self, body: &brep::Body, value: f64) -> BTreeMap<usize, DVec3> {
        let point = |rank: usize, corner: &Corner| match body
            .curve(body.edge(self.sides[rank].edge).curve)
        {
            Curve::Circle(circle) => {
                let out = body.vertex(corner.vertex).point - circle.center;
                (corner.outward.dot(out) > 0.0
                    && comes_to_a_point(circle.radius, value, body.scale()))
                .then_some(circle.center)
            }
            _ => None,
        };
        let mut points: BTreeMap<usize, DVec3> = (self.corners.iter().enumerate())
            .filter_map(|(rank, corner)| Some((rank, point(rank, corner)?)))
            .collect();
        let count = self.sides.len();
        let first = (0..count).find(|rank| !points.contains_key(rank));
        for rank in first.into_iter().flat_map(|first| first + 1..first + count) {
            let before = points.get(&((rank - 1) % count)).copied();
            if let (Some(before), Some(point)) = (before, points.get_mut(&(rank % count))) {
                *point = before;
            }
        }
        points
    }
}

impl Outline {
    /// The value a blend asked for `value` is made at: the least radius of the
    /// arcs the matter is within, or how `high` the walls are where that is
    /// less, where it is asked that much, or less by no more than the kernel
    /// can set a cut back by.
    pub fn taken(&self, value: f64, high: f64, scale: Scale) -> f64 {
        let least = (self.pieces.iter())
            .filter_map(|piece| piece.round.as_ref())
            .filter(|round| round.turn > 0.0)
            .map(|round| round.radius)
            .fold(high, f64::min);
        if too_short(least - value, scale) {
            least
        } else {
            value
        }
    }

    /// Whether the outline set back by `value` keeps that far from all of the
    /// outline but where it was set back from, and leaves of every arc it
    /// shortens a point or an arc the kernel holds: the set-backs then cross
    /// nowhere, since a point of two of them would bring the end of the longer
    /// nearer the foot of the other than the value.
    ///
    /// A line that ends at a tip stops where the other one set back does, and
    /// has to be left some length: what is past there is no part of it, and what
    /// is left stands that far from the other line, the tip being round the
    /// matter.
    ///
    /// Two other pieces next to each other keep that far by themselves: they are
    /// tangent, turn a quarter at most each, and no arc the matter is within
    /// is narrower than the value, so that a disc of that radius touching one
    /// of them from the matter's side does not reach into the other. So does a
    /// piece from the whole of an arc beside it that comes to a point; two
    /// pieces either side of such an arc are read by
    /// [`Outline::parts_from`].
    pub fn has_room(&self, value: f64, scale: Scale) -> bool {
        let count = self.pieces.len();
        let point = |piece: &Piece| {
            (piece.round.as_ref()).is_some_and(|round| {
                round.turn > 0.0 && comes_to_a_point(round.radius, value, scale)
            })
        };
        let left = |piece: &Piece| {
            point(piece)
                || (piece.round.as_ref())
                    .is_none_or(|round| round.turn < 0.0 || !too_short(round.radius - value, scale))
        };
        let points: Vec<bool> = self.pieces.iter().map(point).collect();
        // How far the outline turns between a piece and the one `on` further,
        // where nothing stands between them but one corner's point.
        let turn = |rank: usize, on: usize| {
            let between = (1..on).map(|step| (rank + step) % count);
            (between.clone().all(|at| points[at])).then(|| {
                (between.filter_map(|at| self.pieces[at].round.as_ref()))
                    .map(|round| round.turn)
                    .sum::<f64>()
            })
        };
        let kept: Option<Vec<[f64; 2]>> = (self.pieces.iter())
            .map(|piece| piece.kept(value, scale))
            .collect();
        let Some(kept) = kept else {
            return false;
        };
        !points.iter().all(|point| *point)
            && self.pieces.iter().all(left)
            && (0..count).all(|rank| {
                (2..count - 1).all(|on| {
                    let far = (rank + on) % count;
                    let across = [turn(far, count - on), turn(rank, on)];
                    if across == [None; 2] {
                        return self.pieces[rank].keeps_off(
                            &self.pieces[far],
                            value,
                            kept[rank],
                            scale,
                        );
                    }
                    points[rank]
                        || points[far]
                        || self.parts_from([rank, far], across, (value, kept[rank]), scale)
                })
            })
    }

    /// Whether one piece set back by `value` leaves another as it leaves the
    /// point both are set back to, before it, after it or both, the outline
    /// turning by `across` between them there: over the shares `from` and `to`
    /// of it that stay.
    ///
    /// `s` away from the point it stands off the other by the value and
    /// `s·sin(turn)`, less no more than `s²/2ρ` for each of the two that is an
    /// arc, `ρ` what the value leaves of its radius: by half of `s·sin(turn)`
    /// at least as far as half of `ρ·sin(turn)`, and past there it is read as
    /// any two pieces are.
    fn parts_from(
        &self,
        [rank, far]: [usize; 2],
        across: [Option<f64>; 2],
        (value, [from, to]): (f64, [f64; 2]),
        scale: Scale,
    ) -> bool {
        let [piece, other] = [rank, far].map(|rank| &self.pieces[rank]);
        let length = piece.length_set_back(value);
        let least = piece.left_of(value).min(other.left_of(value));
        let near = across.map(|turn| {
            turn.map_or(Some(0.0), |turn| {
                let parted = length.min(least * turn.sin() / 2.0);
                (!too_short(parted * turn.sin() / 2.0, scale)).then_some(parted / length)
            })
        });
        let [Some(before), Some(after)] = near else {
            return false;
        };
        let [from, to] = [from.max(before), to.min(1.0 - after)];
        from >= to || piece.keeps_off(other, value, [from, to], scale)
    }
}
