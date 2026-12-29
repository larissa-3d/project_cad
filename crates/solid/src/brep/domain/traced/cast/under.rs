//! The proof that a shadow on a patch stands under its curve.

use glam::{DVec2, DVec4, Vec4Swizzles};

use crate::brep::knots::{Net, Piece};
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
    let off = |one: DVec4, other: DVec4| one.xyz() * other.w - other.xyz() * one.w;
    let furthest =
        (net.times(&foot, off).poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.length()));
    let lightest = |net: &Net<DVec4>| {
        net.poles
            .iter()
            .fold(f64::INFINITY, |least, pole| least.min(pole.w))
    };
    let weight = lightest(net) * lightest(&foot);
    (weight > 0.0).then(|| furthest / weight)
}

/// The weighted place of a piece of a patch where its two parameters are the
/// polynomials of those poles: its poles averaged round after round, as at a
/// place, each average being one of polynomials.
fn seen_through(piece: &Piece, shares: [[f64; PLACES]; 2]) -> Net<DVec4> {
    let [rows, columns] = piece.net.counts;
    let line = |poles: Vec<Net<DVec4>>, shares: &[f64; PLACES]| {
        let part = |of: &dyn Fn(f64) -> f64| Net {
            counts: [PLACES, 1],
            poles: shares.iter().map(|&share| of(share)).collect::<Vec<f64>>(),
        };
        let [before, after] = [part(&|share| 1.0 - share), part(&|share| share)];
        let mut held = poles;
        while held.len() > 1 {
            held = (held.windows(2))
                .map(|pair| {
                    let weigh = |pole: DVec4, share: f64| pole * share;
                    let mut mean = pair[0].times(&before, weigh);
                    let other = pair[1].times(&after, weigh);
                    (mean.poles.iter_mut().zip(other.poles)).for_each(|(one, two)| *one += two);
                    mean
                })
                .collect();
        }
        held.swap_remove(0)
    };
    let over = (0..rows)
        .map(|row| {
            let poles = piece.net.poles[row * columns..][..columns].iter();
            let still = poles.map(|&pole| Net {
                counts: [1, 1],
                poles: vec![pole],
            });
            line(still.collect(), &shares[1])
        })
        .collect();
    line(over, &shares[0])
}
