//! Blocks under one patch whose border is the straight ring round their top,
//! whatever it does inside.

use glam::DVec3;

use super::{Chart, Draft};
use crate::brep::listing::Listing;
use crate::brep::surface::{SplineSurface, Surface, WrittenSurface};
use crate::soundness::Random;

/// A term of the height over a block: its factor, and its powers of `x` and
/// `y`, each from nought to one across it.
pub(crate) type Height = Vec<(f64, usize, usize)>;

/// The product of a polynomial of `x` and one of `y`, by their factors from the
/// constant up.
pub(crate) fn product(factor: f64, along: &[f64], across: &[f64]) -> Height {
    (along.iter().enumerate())
        .flat_map(|(i, one)| {
            (across.iter().enumerate()).map(move |(j, other)| (factor * one * other, i, j))
        })
        .collect()
}

/// The polynomial nought at each of `roots`.
pub(crate) fn nought_at(roots: &[f64]) -> Vec<f64> {
    roots.iter().fold(vec![1.0], |held, root| {
        let mut next = vec![0.0; held.len() + 1];
        for (power, factor) in held.into_iter().enumerate() {
            next[power + 1] += factor;
            next[power] -= root * factor;
        }
        next
    })
}

/// A block 60 by 60 from the ground to the graph of `height`, written at
/// `degrees`, whose sides are straight: its first face, the patch.
pub(crate) fn under(height: Height, degrees: [usize; 2], chart: &Chart, origin: DVec3) -> Listing {
    let corner = |x: usize, y: usize| {
        let there = |power: usize, at: usize| power == 0 || at == 1;
        (height.iter())
            .filter(|(_, i, j)| there(*i, x) && there(*j, y))
            .map(|term| term.0)
            .sum()
    };
    let tops = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
    let terms = [
        vec![(60.0, 1, 0)],
        vec![(60.0, 0, 1)],
        height,
        vec![(1.0, 0, 0)],
    ];
    let patch = chart.polynomial(degrees, &terms, origin);
    standing(patch, !chart.across, [60.0, 60.0], tops, origin)
}

/// The block between the ground and a patch, `size` wide and as high at each
/// corner, from the origin round, as `tops` says.
fn standing(
    patch: Surface,
    outward: bool,
    size: [f64; 2],
    tops: [f64; 4],
    origin: DVec3,
) -> Listing {
    let ring = [[0.0, 0.0], [size[0], 0.0], size, [0.0, size[1]]];
    let corners: Vec<DVec3> = (ring.iter().map(|&[x, y]| DVec3::new(x, y, 0.0)))
        .chain((ring.iter().zip(tops)).map(|(&[x, y], z)| DVec3::new(x, y, z)))
        .map(|corner| corner + origin)
        .collect();
    let mut draft = Draft::of(&corners);
    draft.face(patch, outward, &[4, 5, 6, 7]);
    draft.flat(&[3, 2, 1, 0]);
    for side in 0..4 {
        let next = (side + 1) % 4;
        draft.flat(&[side, next, next + 4, side + 4]);
    }
    draft.listing()
}

/// How a patch drawn from a seed is bent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bent {
    /// Over even knots, each pole over its own place, up to 12 off the border.
    Smooth,
    /// The same, up to 50 off.
    Steep,
    /// Steep, over uneven knots, each pole moved aside too.
    Uneven,
    /// Uneven, its inner poles of weights from a third to three.
    Weighted,
}

/// A block 60 by 40 by 80 under a patch drawn from `seed`; none where the
/// kernel holds no such patch, folded or creased.
pub(crate) fn drawn(bent: Bent, seed: u64) -> Option<Listing> {
    let mut random = Random::seeded(seed);
    let high = if bent == Bent::Smooth { 12.0 } else { 50.0 };
    let degrees = [0, 1].map(|_| 2 + random.below(3));
    let aside = matches!(bent, Bent::Uneven | Bent::Weighted);
    let knots = [0, 1].map(|way| {
        let count = random.below(8);
        let mut inner: Vec<f64> = (1..=count)
            .map(|rank| {
                let even = rank as f64 / (count + 1) as f64;
                let room = 0.4 / (count + 1) as f64;
                even + if aside {
                    random.between(-room, room)
                } else {
                    0.0
                }
            })
            .collect();
        inner.sort_by(f64::total_cmp);
        let times = degrees[way] + 1;
        (std::iter::once((0.0, times)))
            .chain(inner.into_iter().map(|knot| (knot, 1)))
            .chain([(1.0, times)])
            .collect::<Vec<_>>()
    });
    // Where each pole stands for the patch to run evenly.
    let even = [0, 1].map(|way| {
        let laid: Vec<f64> = (knots[way].iter())
            .flat_map(|&(knot, times)| std::iter::repeat_n(knot, times))
            .collect();
        let degree = degrees[way];
        (0..laid.len() - degree - 1)
            .map(|rank| laid[rank + 1..=rank + degree].iter().sum::<f64>() / degree as f64)
            .collect::<Vec<_>>()
    });
    let counts = even.each_ref().map(Vec::len);
    let mut poles = Vec::new();
    let mut weights = Vec::new();
    for row in 0..counts[0] {
        for column in 0..counts[1] {
            let mut pole = DVec3::new(60.0 * even[0][row], 40.0 * even[1][column], 80.0);
            let mut weight = 1.0;
            let inside = |rank: usize, count: usize| rank > 0 && rank + 1 < count;
            if inside(row, counts[0]) && inside(column, counts[1]) {
                pole.z += random.between(-high, high);
                if aside {
                    pole.x += random.between(-10.0, 10.0) / counts[0] as f64;
                    pole.y += random.between(-7.0, 7.0) / counts[1] as f64;
                }
                if bent == Bent::Weighted {
                    weight = random.between(-1.0, 1.0).exp2().powf(1.585);
                }
            }
            poles.push(pole);
            weights.push(weight);
        }
    }
    let written = WrittenSurface {
        degrees,
        counts,
        poles,
        weights: (bent == Bent::Weighted).then_some(weights),
        knots,
    };
    let patch = Surface::Spline(SplineSurface::try_from(written).ok()?);
    let tops = [80.0; 4];
    Some(standing(patch, true, [60.0, 40.0], tops, DVec3::ZERO))
}
