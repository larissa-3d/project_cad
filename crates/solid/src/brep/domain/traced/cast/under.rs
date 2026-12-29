//! The proof that a shadow on a patch stands under its curve.

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

use crate::brep::knots::{Net, Piece, Pole, binomials};
use crate::brep::surface::SplineSurface;
use crate::brep::trace::PLACES;

/// A bound on how far a piece of the curve stands from the place of the patch
/// under its shadow, all along it; none where the shadow leaves the piece of the
/// patch it is read on.
pub(super) fn under(
    patch: &SplineSurface,
    eps: f64,
    net: &Net<DVec4>,
    path: &[DVec2; PLACES],
) -> Option<f64> {
    let middle = (path[PLACES / 2 - 1] + path[PLACES / 2]) / 2.0;
    let piece = patch.pieces().piece_at(middle.to_array());
    let lengths = patch.tangents(middle);
    let local = [0, 1].map(|way| {
        let [from, to] = piece.spans[way];
        let room = eps / 100.0 / lengths[way].length() / (to - from);
        let poles = path.map(|pole| (pole[way] - from) / (to - from));
        (poles
            .iter()
            .all(|&pole| pole >= -room && pole <= 1.0 + room))
        .then_some(poles)
    });
    let [Some(first), Some(second)] = local else {
        return None;
    };
    let foot = seen_through(piece, [first, second]);
    let edge = scaled(&net.poles);
    let counts = edge.len() + foot.len() - 1;
    let mut off = vec![DVec3::ZERO; counts];
    for (rank, one) in edge.iter().enumerate() {
        for (off, other) in off[rank..].iter_mut().zip(&foot) {
            *off += one.xyz() * other.w - other.xyz() * one.w;
        }
    }
    let furthest = (off.iter().zip(binomials(counts - 1))).fold(0.0, |most: f64, (off, share)| {
        most.max(off.length() / share)
    });
    let lightest = |scaled: &[DVec4]| {
        (scaled.iter().zip(binomials(scaled.len() - 1)))
            .fold(f64::INFINITY, |least, (pole, share)| {
                least.min(pole.w / share)
            })
    };
    let weight = lightest(&edge) * lightest(&foot);
    (weight > 0.0).then(|| furthest / weight)
}

/// The weighted place of a piece of a patch where its two parameters are the
/// polynomials of those poles: each line of poles where the second is, a
/// polynomial of the way along, then those where the first is. Every pole here is
/// [`scaled`], a product being then no more than one of plain polynomials.
fn seen_through(piece: &Piece, shares: [[f64; PLACES]; 2]) -> Vec<DVec4> {
    let [rows, columns] = piece.net.counts;
    let across = weighed(&shares[1], columns);
    let lines = (binomials(rows - 1).into_iter().enumerate())
        .map(|(row, ways)| {
            let mut line = vec![DVec4::ZERO; across[0].len()];
            for (pole, weight) in piece.net.poles[row * columns..].iter().zip(&across) {
                for (sum, &share) in line.iter_mut().zip(weight) {
                    *sum += *pole * (share * ways);
                }
            }
            line
        })
        .collect();
    folded(lines, &shares[0])
}

/// The sum of `lines`, each times a power of `share` and one of what it leaves
/// of one, those of a Bernstein polynomial. Taken by twos, then by fours: line
/// after line, the proof takes twice as long on a patch of the highest degree.
fn folded(mut lines: Vec<Vec<DVec4>>, share: &[f64; PLACES]) -> Vec<DVec4> {
    // Times the share and what it leaves of one, which make one: a line more, and
    // the same sum.
    while !lines.len().is_power_of_two() {
        lines.push(vec![DVec4::ZERO; lines[0].len()]);
        for rank in (1..lines.len()).rev() {
            let (before, here) = lines.split_at_mut(rank);
            (here[0].iter_mut().zip(&before[rank - 1])).for_each(|(here, before)| *here += *before);
        }
    }
    let [mut after, mut before] = [*share, share.map(|share| 1.0 - share)].map(|of| scaled(&of));
    while lines.len() > 1 {
        lines = (lines.as_chunks::<2>().0.iter())
            .map(|[one, other]| {
                let mut sum = product(one, &before);
                let other = product(other, &after);
                (sum.iter_mut().zip(other)).for_each(|(one, other)| *one += other);
                sum
            })
            .collect();
        [after, before] = [&after, &before].map(|of| product(of, of));
    }
    lines.swap_remove(0)
}

/// What each of `count` poles weighs where the parameter is the polynomial of
/// the poles `share`.
fn weighed(share: &[f64; PLACES], count: usize) -> Vec<Vec<f64>> {
    let degree = count - 1;
    let powers = |of: Vec<f64>| {
        let of = scaled(&of);
        let mut powers = vec![vec![1.0]];
        for rank in 0..degree {
            powers.push(product(&powers[rank], &of));
        }
        powers
    };
    let [after, before] = [
        powers(share.to_vec()),
        powers(share.map(|share| 1.0 - share).to_vec()),
    ];
    (binomials(degree).into_iter().enumerate())
        .map(|(rank, ways)| {
            let mut weight = product(&after[rank], &before[degree - rank]);
            weight.iter_mut().for_each(|pole| *pole *= ways);
            weight
        })
        .collect()
}

/// Poles each times how many ways there are to its rank.
fn scaled<T: Pole>(poles: &[T]) -> Vec<T> {
    (poles.iter().zip(binomials(poles.len() - 1)))
        .map(|(&pole, ways)| pole * ways)
        .collect()
}

fn product<T: Pole>(one: &[T], other: &[f64]) -> Vec<T> {
    let mut poles = vec![T::default(); one.len() + other.len() - 1];
    for (rank, &other) in other.iter().enumerate() {
        for (pole, &one) in poles[rank..].iter_mut().zip(one) {
            *pole = *pole + one * other;
        }
    }
    poles
}
