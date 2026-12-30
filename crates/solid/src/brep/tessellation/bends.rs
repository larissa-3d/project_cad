//! How a free form bends (#1432): how far a triangle of it may stand off it,
//! and how long one may be.
//!
//! # What is proven
//!
//! Take a triangle whose corners stand on a patch, the triangle of parameters
//! under it, and the patch over that one seen square onto the triangle's plane.
//!
//! - **Along its normal** the patch leaves the plane by a polynomial over a
//!   positive one, nought at the three corners. It is nowhere more than
//!   `(Muu du² + 2 Muv du dv + Mvv dv²) / 8`, each `M` the most its second
//!   derivative reaches on the box of parameters round the triangle, `du` by
//!   `dv`, read off the poles of the part of each piece the box holds. Where the
//!   box holds knots the patch runs through at two speeds, the kink in the slope
//!   at each adds a quarter of itself times the side of the box. All of it is over
//!   the lightest pole of every piece the box holds ([`Bends::off`]).
//! - **Along a side**, the same bound square to the side in the plane says how
//!   far the patch over the side is seen from it.
//! - **A place of the triangle that the patch is seen at** stands no further from
//!   it than the first. One it is not seen at is left out by the image of a side,
//!   which bows past it: the border of the triangle goes round it, the border of
//!   the image does not, so the image of one side goes round it back along that
//!   side, and so passes square to the side from it, no further than the second.
//!   It is within the hypotenuse of the two, both read along that side
//!   ([`Bends::beside`]).
//!
//! No place of the triangle is therefore further from the patch than the
//! greatest of the first bound and of the hypotenuses of its three sides, however
//! it leans and however unevenly the parameters run. This costs little, and says
//! too much where the parameters run at unlike speeds or the poles weigh unlike:
//! [`cover`] then has a second bound, dearer, which knows a place slid along the
//! patch from one that has left it. Either will do. Rounding is not counted.
//!
//! # What is not
//!
//! The cell, the box of parameters bend allows, says where to sample. It is read
//! off the poles too, so that no bend is missed, but along the normal at the
//! middle of each part of a piece: it proves nothing.

mod cover;

use std::collections::BTreeMap;

use glam::{DVec2, DVec3};

use crate::brep::knots::Net;
use crate::brep::knots::bent::{self, largest, level, part, ranks, sagitta, shares};
use crate::brep::surface::SplineSurface;

/// By how many times one side of a cell may be longer than the other, across
/// space: the patch runs straight along it past that.
const STRAIGHT: f64 = 1e6;

/// How many cells a patch may ask for: some hundred thousand triangles, drawn in
/// a few seconds. One that asks for more is left undrawn, and nothing is sampled
/// for it.
const CELLS: f64 = (1 << 16) as f64;

/// How many points a patch may be refined into, whatever it asks for: a little
/// over what even triangles take where it asks for the most.
pub(super) const POINTS: f64 = 1.5 * CELLS;

/// Over the rounding of a bound read twice, as a share.
const ROUNDED: f64 = 1.0 + 1e-6;

/// What share of the tolerance a chord on the boundary may take, where the
/// patch is not told by its parameters to follow it: a triangle along it reaches
/// a little further than it, and no cut would end were none left.
const KEPT: f64 = 0.8;

pub(super) struct Bends<'a> {
    pub(super) patch: &'a SplineSurface,
    tolerance: f64,
    /// The cell of each part.
    cells: Vec<DVec2>,
    /// The cell where the patch bends most.
    pub(super) cell: DVec2,
    /// How many cells the parts ask for, all together.
    pub(super) asked: f64,
}

impl Bends<'_> {
    /// None where the patch asks for more than [`CELLS`].
    pub(super) fn of(patch: &SplineSurface, tolerance: f64) -> Option<Bends<'_>> {
        let pieces = patch.pieces();
        let range = DVec2::from(
            pieces
                .ends
                .each_ref()
                .map(|ends| ends[ends.len() - 1] - ends[0]),
        );
        let bent = patch.bent();
        let (mut cells, mut asked) = (Vec::new(), 0.0);
        let (mut most, mut speeds) = (DVec3::ZERO, DVec2::ZERO);
        let sizes = (bent.parts[0].windows(2)).flat_map(|rows| {
            (bent.parts[1].windows(2))
                .map(move |columns| DVec2::new(rows[1] - rows[0], columns[1] - columns[0]))
        });
        for (size, &(bend, speed)) in sizes.zip(&bent.each) {
            let cell = cell(bend, speed, range, tolerance);
            asked += (size / cell).element_product();
            most = most.max(bend);
            speeds += speed * (size / range).element_product();
            cells.push(cell);
        }
        let cell = cell(most, speeds, range, tolerance);
        (asked <= CELLS).then_some(Bends {
            patch,
            tolerance,
            cells,
            cell,
            asked,
        })
    }

    /// Whether an edge beside the patch may run straight between two places of
    /// its parameters: it is no longer than a cell, and the patch is proven to
    /// come within the tolerance of all of it.
    pub(super) fn holds(&self, from: DVec2, to: DVec2) -> bool {
        self.cells(from, to) <= 1.0
            && (self.follows([from, to]) || {
                let [start, end] = [from, to].map(|at| self.patch.point(at));
                self.covers([start, end, end], [from, to, to], KEPT * self.tolerance)
            })
    }

    /// Whether the image of the straight line between two places of the
    /// parameters is proven to stay within the tolerance of the chord.
    pub(super) fn follows(&self, [from, to]: [DVec2; 2]) -> bool {
        let along = self.patch.point(to) - self.patch.point(from);
        let across = along.try_normalize().unwrap_or(DVec3::X);
        let (one, _) = across.any_orthonormal_pair();
        self.beside([from, to], one, across.cross(one)) <= self.tolerance * ROUNDED
    }

    /// No less than how far the patch stands from any place of the straight side
    /// between two places of its parameters, or from any it leaves out of a
    /// triangle by that side, read along two ways square to it and to each other.
    pub(super) fn beside(&self, [from, to]: [DVec2; 2], one: DVec3, other: DVec3) -> f64 {
        let corner = self.patch.point(from);
        let within = [from.min(to), from.max(to)];
        let [one, other] = self.off([one, other], corner, within);
        one.hypot(other)
    }

    /// How many cells long the line between two places of the parameters is,
    /// by the smallest of those it may run through.
    fn cells(&self, from: DVec2, to: DVec2) -> f64 {
        let ranks = ranks(&self.patch.bent().parts, [from.min(to), from.max(to)]);
        (ranks.into_iter()).fold(0.0, |most: f64, [_, _, rank]| {
            most.max(((to - from) / self.cells[rank]).length())
        })
    }

    /// No less than how far the patch stands, along each of `ways`, from a plane
    /// square to it through `corner`: over a triangle whose corners stand in it,
    /// at parameters `low` to `high` hold, or a side whose ends do.
    pub(super) fn off<const N: usize>(
        &self,
        ways: [DVec3; N],
        corner: DVec3,
        [low, high]: [DVec2; 2],
    ) -> [f64; N] {
        let pieces = self.patch.pieces();
        let reads = ways.map(|way| level(way, corner - pieces.origin));
        let columns = pieces.ends[1].len() - 1;
        let mut lightest = f64::INFINITY;
        let mut bend = [DVec3::ZERO; N];
        // Along each seam the box holds, by its way and rank: they add up.
        let mut kinks: BTreeMap<[usize; 2], [f64; N]> = BTreeMap::new();
        for [row, column, rank] in ranks(&pieces.ends, [low, high]) {
            let piece = &pieces.held[rank];
            lightest = lightest.min(bent::lightest(piece));
            let within = shares(piece, low.to_array(), high.to_array());
            for (of, net) in self.patch.bent().held[rank].iter().enumerate() {
                let net = part(net, within);
                for (bend, &read) in bend.iter_mut().zip(&reads) {
                    bend[of] = bend[of].max(largest(&net, read));
                }
            }
            for (way, (at, past)) in [(row, columns), (column, 1)].into_iter().enumerate() {
                if at + 2 < pieces.ends[way].len() && pieces.ends[way][at + 1] < high[way] {
                    let before = pieces.runs[way][rank].side(way, true);
                    let after = pieces.runs[way][rank + past].side(way, false);
                    let turned = Net {
                        counts: before.counts,
                        poles: (before.poles.iter().zip(&after.poles))
                            .map(|(&before, &after)| after - before)
                            .collect(),
                    };
                    let kink = kinks.entry([way, at]).or_insert([0.0; N]);
                    for (kink, &read) in kink.iter_mut().zip(&reads) {
                        *kink = kink.max(largest(&turned, read));
                    }
                }
            }
        }
        let size = high - low;
        std::array::from_fn(|of| {
            let kinked: f64 = (kinks.iter())
                .map(|(&[way, _], kink)| kink[of] * size[way])
                .sum();
            (sagitta(bend[of], size) + kinked / 4.0) / lightest
        })
    }
}

/// The box, no wider than `range`, a patch bending by `[uu, uv, vv]` stays
/// within the tolerance of a triangle over: of the greatest area, but no longer
/// one way, across space, than it takes to come near it. Where a patch is twisted
/// and bends neither way every box of one area does as well, down to a thread.
fn cell(bend: DVec3, speed: DVec2, range: DVec2, tolerance: f64) -> DVec2 {
    let [first, across, second] =
        (bend / DVec3::new(speed.x * speed.x, speed.x * speed.y, speed.y * speed.y)).to_array();
    // How much longer the box is the second way than the first. What is
    // straight one way gains nothing past twice what outweighs the twist.
    let best = (first / second).sqrt();
    let most = STRAIGHT.min(2.0 * first / across).max(1.0);
    let least = (1.0 / STRAIGHT).max(across / (2.0 * second)).min(1.0);
    let longer = if best.is_nan() {
        1.0
    } else {
        best.clamp(least, most)
    };
    let bent = first + 2.0 * across * longer + second * longer * longer;
    let side = (8.0 * tolerance / bent).sqrt();
    let cell = DVec2::new(side, side * longer) / speed;
    // The side of the box the other one leaves, cut short by the patch's own.
    let left = |side: f64, own: f64, other: f64| {
        let left = (8.0 * tolerance - own * side * side).max(0.0);
        let mixed = bend.y * side;
        left / (mixed + (mixed * mixed + other * left).sqrt())
    };
    if cell.x > range.x {
        let other = left(range.x, bend.x, bend.z).max(cell.y);
        DVec2::new(range.x, range.y.min(other))
    } else if cell.y > range.y {
        let other = left(range.y, bend.z, bend.x).max(cell.x);
        DVec2::new(range.x.min(other), range.y)
    } else {
        cell
    }
}
