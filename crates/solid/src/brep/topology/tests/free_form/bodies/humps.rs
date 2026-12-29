//! A slab under a patch of two humps, kept whole or cut square.

use glam::{DVec2, DVec3};

use super::{Draft, Weighted};
use crate::brep::knots::tests::{blossom, clamped, windows};
use crate::brep::listing::Listing;
use crate::brep::surface::{SplineSurface, Surface, WrittenSurface};

/// How high the middles of the poles of the humped slab stand over its border,
/// along its length.
const HUMPS: [f64; 7] = [0.0, 0.0, 16.0, 0.0, 6.0, 2.0, 0.0];

/// The patch over the humped slab, two humps along its length.
pub(crate) fn humps() -> SplineSurface {
    let knots = clamped(2, &[0.2, 0.4, 0.6, 0.8].map(|knot| (knot, 1)));
    let poles = (windows(2, &knots).iter().zip(HUMPS))
        .flat_map(|(window, high)| {
            [0.0, high, 0.0]
                .into_iter()
                .enumerate()
                .map(move |(column, high)| {
                    DVec3::new(30.0 * blossom(1, window), 10.0 * column as f64, 10.0 + high)
                })
        })
        .collect();
    let written = WrittenSurface {
        degrees: [2, 2],
        counts: [7, 3],
        poles,
        weights: None,
        knots: [knots, clamped(2, &[])],
    };
    SplineSurface::try_from(written).expect("the humps are held")
}

/// The slab under them from `x = 30 from` to `x = 30 to`, cut square there.
pub(crate) fn humped([from, to]: [f64; 2]) -> Listing {
    let [low, high] = [from, to].map(|at| 30.0 * at);
    let ring = [[low, 0.0], [high, 0.0], [high, 20.0], [low, 20.0]].map(DVec2::from);
    let corners: Vec<DVec3> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at.extend(z)))
        .collect();
    let patch = humps();
    let mut draft = Draft::of(&corners);
    for (ends, at) in [([4, 7], from), ([5, 6], to)] {
        let high = 2.0 * (patch.point(DVec2::new(at, 0.5)).z - 10.0);
        if high > 0.0 {
            let across = Weighted::along(
                2,
                [
                    vec![(30.0 * at, 0)],
                    vec![(20.0, 1)],
                    vec![(10.0, 0), (2.0 * high, 1), (-2.0 * high, 2)],
                ],
                &[],
            );
            draft.curve(ends, across.curve(DVec3::ZERO), [0.0, 1.0]);
        }
    }
    draft.face(Surface::Spline(patch), true, &[4, 5, 6, 7]);
    draft.flat(&[3, 2, 1, 0]);
    for side in 0..4 {
        let next = (side + 1) % 4;
        draft.flat(&[side, next, next + 4, side + 4]);
    }
    draft.listing()
}
