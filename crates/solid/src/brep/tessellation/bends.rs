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
//!   box holds a knot the patch runs through at two speeds, a kink in the slope
//!   adds a quarter of itself times the side of the box ([`Bends::off`]).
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
//! it leans and however unevenly the parameters run. Rounding is not counted.
//!
//! # What is not
//!
//! The cell, the box of parameters bend allows, says where to sample. It is read
//! off the poles too, so that no bend is missed, but along the normal at the
//! middle of each part of a piece: it proves nothing.

use glam::{DVec2, DVec3, DVec4};

use crate::brep::knots::{Net, Piece, placed};
use crate::brep::surface::SplineSurface;

/// By how many times one side of a cell may be longer than the other, across
/// space: the patch runs straight along it past that.
const STRAIGHT: f64 = 1e6;

/// How many cells a patch may ask for: some million triangles. One that asks for
/// more is left undrawn, and nothing is sampled for it.
const CELLS: f64 = (1 << 18) as f64;

pub(super) struct Bends<'a> {
    pub(super) patch: &'a SplineSurface,
    tolerance: f64,
    /// The second derivatives of each piece `[uu, uv, vv]`, weighted.
    held: Vec<[Net<DVec4>; 3]>,
    /// Where the parts of the pieces start each way, and where the last one ends:
    /// each piece is as many as it has poles.
    parts: [Vec<f64>; 2],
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
        let held: Vec<[Net<DVec4>; 3]> = (pieces.held.iter().enumerate())
            .map(|(rank, piece)| {
                let run = |way: usize, along: usize| {
                    let [from, to] = piece.spans[along];
                    pieces.runs[way][rank]
                        .run(along)
                        .map(|pole| pole / (to - from))
                };
                [run(0, 0), run(0, 1), run(1, 1)]
            })
            .collect();
        let range = DVec2::from(
            pieces
                .ends
                .each_ref()
                .map(|ends| ends[ends.len() - 1] - ends[0]),
        );
        let counts = pieces.held[0].net.counts;
        let parts = [0, 1].map(|way| {
            let ends = &pieces.ends[way];
            let inside = |span: &[f64]| {
                let [from, to] = [span[0], span[1]];
                let part = |rank| from + (to - from) * rank as f64 / counts[way] as f64;
                (0..counts[way]).map(part).collect::<Vec<f64>>()
            };
            let mut parts: Vec<f64> = ends.windows(2).flat_map(inside).collect();
            parts.push(ends[ends.len() - 1]);
            parts
        });
        let (mut cells, mut asked) = (Vec::new(), 0.0);
        let (mut most, mut speeds) = (DVec3::ZERO, DVec2::ZERO);
        for rows in parts[0].windows(2) {
            for columns in parts[1].windows(2) {
                let spans = [[rows[0], rows[1]], [columns[0], columns[1]]];
                let bend = bent(patch, &held, spans);
                let middle = DVec2::from(placed(spans, [0.5; 2]));
                let speed = DVec2::from(patch.tangents(middle).map(DVec3::length));
                let size = DVec2::from(spans.map(|[from, to]| to - from));
                let cell = cell(bend, speed, range, tolerance);
                asked += (size / cell).element_product();
                most = most.max(bend);
                speeds += speed * (size / range).element_product();
                cells.push(cell);
            }
        }
        let cell = cell(most, speeds, range, tolerance);
        (asked <= CELLS).then_some(Bends {
            patch,
            tolerance,
            held,
            parts,
            cells,
            cell,
            asked,
        })
    }

    /// Whether an edge beside the patch may run straight between two places of
    /// its parameters: it is no longer than a cell, and the patch is proven to
    /// come within the tolerance of all of it.
    pub(super) fn holds(&self, from: DVec2, to: DVec2) -> bool {
        self.cells(from, to) <= 1.0 && {
            let along = self.patch.point(to) - self.patch.point(from);
            let across = along.try_normalize().unwrap_or(DVec3::X);
            let (one, _) = across.any_orthonormal_pair();
            self.beside([from, to], one, across.cross(one)) <= self.tolerance
        }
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
        let ranks = ranks(&self.parts, [from.min(to), from.max(to)]);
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
        let mut bend = [[0.0f64; 3]; N];
        let mut kink = [[0.0f64; 2]; N];
        for [row, column, rank] in ranks(&pieces.ends, [low, high]) {
            let piece = &pieces.held[rank];
            let weight = lightest(piece);
            let within = shares(piece, low.to_array(), high.to_array());
            for (rank, net) in self.held[rank].iter().enumerate() {
                let net = part(net, within);
                for (bend, &read) in bend.iter_mut().zip(&reads) {
                    bend[rank] = bend[rank].max(largest(&net, read) / weight);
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
                    for (kink, &read) in kink.iter_mut().zip(&reads) {
                        kink[way] = kink[way].max(largest(&turned, read) / weight);
                    }
                }
            }
        }
        let size = high - low;
        std::array::from_fn(|way| {
            let ([first, across, second], kink) = (bend[way], kink[way]);
            (first * size.x * size.x + 2.0 * across * size.x * size.y + second * size.y * size.y)
                / 8.0
                + (kink[0] * size.x + kink[1] * size.y) / 4.0
        })
    }
}

/// What a weighted pole is read by to tell how far it stands along `way` past
/// `from`, its weight with it.
fn level(way: DVec3, from: DVec3) -> DVec4 {
    way.extend(-way.dot(from))
}

fn largest(net: &Net<DVec4>, read: DVec4) -> f64 {
    (net.poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.dot(read).abs()))
}

fn lightest(piece: &Piece) -> f64 {
    (piece.net.poles.iter()).fold(f64::INFINITY, |least, pole| least.min(pole.w))
}

/// The row, the column and the rank of each piece or part between `ends` a box of
/// the parameters holds some of.
fn ranks(ends: &[Vec<f64>; 2], [low, high]: [DVec2; 2]) -> Vec<[usize; 3]> {
    let [rows, columns] = [0, 1].map(|way| {
        let ends = &ends[way];
        let last = ends.len() - 1;
        let from = ends.partition_point(|&end| end <= low[way]).clamp(1, last);
        let to = ends
            .partition_point(|&end| end < high[way])
            .clamp(from, last);
        from - 1..to
    });
    let wide = ends[1].len() - 1;
    rows.flat_map(|row| (columns.clone()).map(move |column| [row, column, row * wide + column]))
        .collect()
}

/// The part of a net between two shares of the way each way.
fn part(net: &Net<DVec4>, within: [[f64; 2]; 2]) -> Net<DVec4> {
    let mut net = net.clone();
    for (way, [from, to]) in within.into_iter().enumerate() {
        if net.counts[way] > 1 {
            if to < 1.0 {
                [net, _] = net.parted(way, to);
            }
            if from > 0.0 {
                [_, net] = net.parted(way, if to > 0.0 { from / to } else { 0.0 });
            }
        }
    }
    net
}

/// No less than a patch bends over a part of it along the normal at the middle: over
/// all of the part, so that no place of it that bends is read as flat.
fn bent(patch: &SplineSurface, held: &[[Net<DVec4>; 3]], spans: [[f64; 2]; 2]) -> DVec3 {
    let pieces = patch.pieces();
    let middle = DVec2::from(placed(spans, [0.5; 2]));
    let rank = ranks(&pieces.ends, [middle; 2])[0][2];
    let piece = &pieces.held[rank];
    let read = level(patch.normal(middle), patch.point(middle) - pieces.origin);
    let within = shares(piece, spans.map(|span| span[0]), spans.map(|span| span[1]));
    DVec3::from(
        (held[rank].each_ref()).map(|net| largest(&part(net, within), read) / lightest(piece)),
    )
}

/// Which shares of a piece stand between two places of the parameters.
fn shares(piece: &Piece, low: [f64; 2], high: [f64; 2]) -> [[f64; 2]; 2] {
    [0, 1].map(|way| {
        let [from, to] = piece.spans[way];
        [low[way], high[way]].map(|at| ((at - from) / (to - from)).clamp(0.0, 1.0))
    })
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
