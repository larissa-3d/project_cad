//! A post one wall of which waves, so that a line crosses it many times.

use glam::DVec3;

use super::{Chart, Draft, Weighted};
use crate::brep::listing::Listing;

/// How far across the post its wall waves about.
pub(crate) const MIDDLE: f64 = 30.0;

/// A wave `20` long of `pieces` parabolas, each two of which cross
/// [`MIDDLE`] where they join, `20 / pieces` apart: the first is `2 − 2t²`
/// over it, the last its like, and one between `4t (1 − t)` either way in turn,
/// the second under it.
pub(crate) fn parabolas(pieces: usize) -> Weighted {
    let last = pieces + 1;
    let poles = (0..=last)
        .map(|rank| {
            let held = rank.clamp(1, pieces);
            let side = if held % 2 == 1 { 2.0 } else { -2.0 };
            let along = match rank {
                0 => 0.0,
                _ if rank == last => 20.0,
                _ => 20.0 * (rank as f64 - 0.5) / pieces as f64,
            };
            DVec3::new(MIDDLE + side, along, 0.0).extend(1.0)
        })
        .collect();
    let inner = (1..pieces).map(|knot| (knot as f64 / pieces as f64, 1));
    Weighted {
        degree: 2,
        poles,
        knots: std::iter::once((0.0, 3))
            .chain(inner)
            .chain([(1.0, 3)])
            .collect(),
    }
}

/// One polynomial of degree nine, the ninth of Chebyshev's, which crosses
/// [`MIDDLE`] at `10 (1 − cos ((2k − 1) π / 18))` along the wall.
pub(crate) fn chebyshev() -> Weighted {
    let factors = [
        29.0, 162.0, -4320.0, 44352.0, -228096.0, 658944.0, -1118208.0, 1105920.0, -589824.0,
        131072.0,
    ];
    let across = (factors.into_iter().enumerate())
        .map(|(power, factor)| (factor, power))
        .collect();
    Weighted::along(9, [across, vec![(20.0, 1)], Vec::new()], &[])
}

/// A post 20 long and 10 high, its first face the wall `wave` sweeps, its
/// floor and its roof the next two.
pub(crate) fn combed(wave: &Weighted, chart: &Chart, origin: DVec3) -> Listing {
    let [near, far] = [wave.poles.first(), wave.poles.last()]
        .map(|pole| pole.expect("a wave has poles").truncate());
    let ring = [DVec3::ZERO, near, far, DVec3::new(0.0, far.y, 0.0)];
    let corners: Vec<DVec3> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at + DVec3::Z * z + origin))
        .collect();
    let mut draft = Draft::of(&corners);
    draft.curve([1, 2], wave.curve(origin), [0.0, 1.0]);
    draft.curve([5, 6], wave.curve(origin + DVec3::Z * 10.0), [0.0, 1.0]);
    let wall = chart.swept(wave, DVec3::Z * 10.0, origin);
    draft.face(wall, !chart.across, &[1, 2, 6, 5]);
    draft.flat(&[3, 2, 1, 0]);
    draft.flat(&[4, 5, 6, 7]);
    draft.flat(&[0, 1, 5, 4]);
    draft.flat(&[2, 3, 7, 6]);
    draft.flat(&[3, 0, 4, 7]);
    draft.listing()
}
