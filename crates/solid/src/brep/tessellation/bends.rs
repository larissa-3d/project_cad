//! How a free form bends (#1432): what a triangle of it is held to, and how
//! long one may be.
//!
//! A triangle whose corners stand on a patch leaves it, along its own normal,
//! by a polynomial over a positive one that is nought at the three corners.
//! Such a polynomial is nowhere more than `(Muu du² + 2 Muv du dv + Mvv dv²)/8`
//! over the triangle, each `M` the most its second derivative reaches on the
//! box of parameters round it, `du` by `dv`: read off the poles of the part of
//! each piece the box holds, so proven. Where the box holds a knot the patch
//! runs through at two speeds, a kink in the slope adds a quarter of itself
//! times the side of the box.
//!
//! The cell is the box of greatest area that bend allows. It is read at places
//! of each piece, and only says where to sample: nothing is proven by it.

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

use crate::brep::knots::{Net, Piece, Pieces, placed};
use crate::brep::surface::SplineSurface;

pub(super) struct Bends<'a> {
    pub(super) patch: &'a SplineSurface,
    /// The second derivatives of each piece `[uu, uv, vv]`, weighted.
    held: Vec<[Net<DVec4>; 3]>,
    /// The cell of each piece.
    cells: Vec<DVec2>,
    /// The cell where the patch bends most.
    pub(super) cell: DVec2,
}

impl Bends<'_> {
    pub(super) fn of(patch: &SplineSurface, tolerance: f64) -> Bends<'_> {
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
        let bent: Vec<DVec3> = (pieces.held.iter().zip(&held))
            .map(|(piece, bends)| most_bent(patch, piece, bends))
            .collect();
        let most = bent.iter().fold(DVec3::ZERO, |most, bend| most.max(*bend));
        Bends {
            patch,
            held,
            cells: (bent.iter())
                .map(|&bend| cell(bend, range, tolerance))
                .collect(),
            cell: cell(most, range, tolerance),
        }
    }

    /// How many cells long the line between two places of the parameters is,
    /// by the smallest of those it may run through.
    pub(super) fn cells(&self, from: DVec2, to: DVec2) -> f64 {
        let ranks = ranks(self.patch.pieces(), [from.min(to), from.max(to)]);
        (ranks.into_iter()).fold(0.0, |most: f64, [_, _, rank]| {
            most.max(((to - from) / self.cells[rank]).length())
        })
    }

    /// No less than how far the patch stands, along `normal`, from a triangle
    /// square to it through `corner`, its corners on the patch at parameters
    /// `low` to `high` holds.
    pub(super) fn off(&self, normal: DVec3, corner: DVec3, [low, high]: [DVec2; 2]) -> f64 {
        let pieces = self.patch.pieces();
        let read = normal.extend(-normal.dot(corner - pieces.origin));
        let largest = |net: &Net<DVec4>, weight: f64| {
            (net.poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.dot(read).abs())) / weight
        };
        let columns = pieces.ends[1].len() - 1;
        let mut bend = [0.0f64; 3];
        let mut kink = [0.0f64; 2];
        for [row, column, rank] in ranks(pieces, [low, high]) {
            let piece = &pieces.held[rank];
            let weight =
                (piece.net.poles.iter()).fold(f64::INFINITY, |least, pole| least.min(pole.w));
            let within = [0, 1].map(|way| {
                let [from, to] = piece.spans[way];
                [low[way], high[way]].map(|at| ((at - from) / (to - from)).clamp(0.0, 1.0))
            });
            for (most, net) in bend.iter_mut().zip(&self.held[rank]) {
                *most = most.max(largest(&part(net, within), weight));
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
                    kink[way] = kink[way].max(largest(&turned, weight));
                }
            }
        }
        let size = high - low;
        (bend[0] * size.x * size.x + 2.0 * bend[1] * size.x * size.y + bend[2] * size.y * size.y)
            / 8.0
            + (kink[0] * size.x + kink[1] * size.y) / 4.0
    }
}

/// The row, the column and the rank of each piece a box of the parameters
/// holds some of.
fn ranks(pieces: &Pieces, [low, high]: [DVec2; 2]) -> Vec<[usize; 3]> {
    let [rows, columns] = [0, 1].map(|way| {
        let ends = &pieces.ends[way];
        let last = ends.len() - 1;
        let from = ends.partition_point(|&end| end <= low[way]).clamp(1, last);
        let to = ends
            .partition_point(|&end| end < high[way])
            .clamp(from, last);
        from - 1..to
    });
    let wide = pieces.ends[1].len() - 1;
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

/// The most a piece bends along its normal at places spread over it.
fn most_bent(patch: &SplineSurface, piece: &Piece, bends: &[Net<DVec4>; 3]) -> DVec3 {
    let mut most = DVec3::ZERO;
    for one in 0..=4 {
        for other in 0..=4 {
            let share = [one, other].map(|part| f64::from(part) / 4.0);
            let normal = patch.normal(DVec2::from(placed(piece.spans, share)));
            let place = piece.net.at(share);
            let level = normal.dot(place.xyz()) / place.w;
            let bend = bends
                .each_ref()
                .map(|net| (net.at(share).dot(normal.extend(-level)) / place.w).abs());
            most = most.max(DVec3::from(bend));
        }
    }
    most
}

/// The widest box, no wider than `range`, a patch bending by `[uu, uv, vv]`
/// stays within the tolerance of a triangle over.
fn cell(bend: DVec3, range: DVec2, tolerance: f64) -> DVec2 {
    let [first, across, second] = bend.to_array();
    let turned = first < second;
    let [most, least] = if turned {
        [second, first]
    } else {
        [first, second]
    };
    let [narrow, wide] = if turned {
        [range.y, range.x]
    } else {
        [range.x, range.y]
    };
    // The side of the box the other one leaves.
    let beside = |side: f64, own: f64, other: f64| {
        let left = (8.0 * tolerance - own * side * side).max(0.0);
        let mixed = across * side;
        left / (mixed + (mixed * mixed + other * left).sqrt())
    };
    let share = if most > 0.0 {
        (least / most).sqrt()
    } else {
        0.0
    };
    let long = wide.min((4.0 * tolerance / (least + across * share)).sqrt());
    let short = narrow.min(beside(long, least, most));
    let long = long.max(wide.min(beside(short, most, least)));
    if turned {
        DVec2::new(long, short)
    } else {
        DVec2::new(short, long)
    }
}
