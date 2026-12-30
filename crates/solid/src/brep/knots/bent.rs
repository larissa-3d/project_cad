//! The second derivatives of a free-form surface, piece by piece, and how much
//! each part of it bends (#1432): what a drawing cuts it by, found once for all
//! the drawings of a patch.

use glam::{DVec2, DVec3, DVec4};

use super::{Net, Piece, Pieces, placed};

#[derive(Debug)]
pub struct Bent {
    /// The second derivatives of each piece `[uu, uv, vv]`, weighted.
    pub held: Vec<[Net<DVec4>; 3]>,
    /// Where the parts of the pieces start each way, and where the last one ends:
    /// each piece is as many as it has poles.
    pub parts: [Vec<f64>; 2],
    /// No less than each part bends `[uu, uv, vv]` along its normal at its
    /// middle, over all of it, so that no place that bends is read as flat; and
    /// how fast its middle runs each way.
    pub each: Vec<(DVec3, DVec2)>,
}

impl Bent {
    pub fn of(pieces: &Pieces) -> Bent {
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
        let whole: Vec<(DVec3, DVec2)> = (pieces.held.iter().zip(&held))
            .map(|(piece, held)| bent(pieces, piece, held, piece.spans))
            .collect();
        let wide = pieces.ends[1].len() - 1;
        let mut each = Vec::new();
        for (row, rows) in parts[0].windows(2).enumerate() {
            for (column, columns) in parts[1].windows(2).enumerate() {
                let rank = row / counts[0] * wide + column / counts[1];
                let piece = &pieces.held[rank];
                let size = DVec2::from(piece.spans.map(|[from, to]| to - from));
                // Most pieces of a large patch may well be flat, and are read once.
                each.push(if sagitta(whole[rank].0, size) <= pieces.hair() {
                    whole[rank]
                } else {
                    let spans = [[rows[0], rows[1]], [columns[0], columns[1]]];
                    bent(pieces, piece, &held[rank], spans)
                });
            }
        }
        Bent { held, parts, each }
    }
}

/// The most a polynomial nought at the corners of a triangle in a box of `size`
/// comes to, whose second derivatives come to `[uu, uv, vv]`.
pub fn sagitta(bend: DVec3, size: DVec2) -> f64 {
    (bend.x * size.x * size.x + 2.0 * bend.y * size.x * size.y + bend.z * size.y * size.y) / 8.0
}

fn bent(
    pieces: &Pieces,
    piece: &Piece,
    held: &[Net<DVec4>; 3],
    spans: [[f64; 2]; 2],
) -> (DVec3, DVec2) {
    let [middle, first, second] = pieces.at(placed(spans, [0.5; 2]));
    let read = level(first.cross(second).normalize(), middle - pieces.origin);
    let within = shares(piece, spans.map(|span| span[0]), spans.map(|span| span[1]));
    let bend = (held.each_ref()).map(|net| largest(&part(net, within), read) / lightest(piece));
    (
        DVec3::from(bend),
        DVec2::new(first.length(), second.length()),
    )
}

/// What a weighted pole is read by to tell how far it stands along `way` past
/// `from`, its weight with it.
pub fn level(way: DVec3, from: DVec3) -> DVec4 {
    way.extend(-way.dot(from))
}

pub fn largest(net: &Net<DVec4>, read: DVec4) -> f64 {
    (net.poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.dot(read).abs()))
}

pub fn lightest(piece: &Piece) -> f64 {
    (piece.net.poles.iter()).fold(f64::INFINITY, |least, pole| least.min(pole.w))
}

/// The row, the column and the rank of each piece or part between `ends` a box of
/// the parameters holds some of.
pub fn ranks(ends: &[Vec<f64>; 2], [low, high]: [DVec2; 2]) -> Vec<[usize; 3]> {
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
pub fn part(net: &Net<DVec4>, within: [[f64; 2]; 2]) -> Net<DVec4> {
    let mut net = net.clone();
    for (way, [from, to]) in within.into_iter().enumerate() {
        if net.counts[way] > 1 {
            if to < 1.0 {
                net.keep(way, to, false);
            }
            if from > 0.0 {
                net.keep(way, if to > 0.0 { from / to } else { 0.0 }, true);
            }
        }
    }
    net
}

/// Which shares of a piece stand between two places of the parameters.
pub fn shares(piece: &Piece, low: [f64; 2], high: [f64; 2]) -> [[f64; 2]; 2] {
    [0, 1].map(|way| {
        let [from, to] = piece.spans[way];
        [low[way], high[way]].map(|at| ((at - from) / (to - from)).clamp(0.0, 1.0))
    })
}
