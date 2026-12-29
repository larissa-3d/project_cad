//! A long arched slab whose top is two patches' worth of one, meeting at a
//! ridge too blunt to be a crease.

use glam::{DVec2, DVec3};

use super::{Draft, Weighted};
use crate::brep::knots::tests::clamped;
use crate::brep::listing::Listing;
use crate::brep::surface::{SplineSurface, Surface, WrittenSurface};

/// How long the slab is, its ridge halfway.
pub(crate) const LONG: f64 = 1000.0;

/// How high the crest of its arch stands at both its ends.
pub(crate) const CREST: f64 = 12.5;

/// The slab, 20 wide, its top arched across from 10 at its sides to [`CREST`],
/// and climbing by `slope` from either end to the middle. The top is its first
/// face, straight along its length but for a knot there, its two parameters
/// changing places where it is read `across`.
pub(crate) fn ridged(slope: f64, across: bool, origin: DVec3) -> Listing {
    let up = slope * LONG / 2.0;
    let row = [0.0, LONG / 2.0, LONG];
    let pole = |along: usize, over: usize| {
        let high = [10.0, 15.0, 10.0][over] + if along == 1 { up } else { 0.0 };
        DVec3::new(row[along], 10.0 * over as f64, high) + origin
    };
    let [along, over] = [clamped(1, &[(0.5, 1)]), clamped(2, &[])];
    let ranks = (0..9).map(|rank| (rank / 3, rank % 3));
    let written = WrittenSurface {
        degrees: if across { [2, 1] } else { [1, 2] },
        counts: [3, 3],
        poles: ranks
            .map(|(one, two)| {
                if across {
                    pole(two, one)
                } else {
                    pole(one, two)
                }
            })
            .collect(),
        weights: None,
        knots: if across { [over, along] } else { [along, over] },
    };
    let top = SplineSurface::try_from(written).expect("the ridge is held");

    let ground = [[0.0, 0.0], [LONG, 0.0], [LONG, 20.0], [0.0, 20.0]].map(DVec2::from);
    let corners: Vec<DVec3> = (ground.map(|at| at.extend(0.0) + origin).into_iter())
        .chain([(0, 0), (1, 0), (2, 0), (2, 2), (1, 2), (0, 2)].map(|(one, two)| pole(one, two)))
        .collect();
    let mut draft = Draft::of(&corners);
    for (ends, x) in [([4, 9], 0.0), ([6, 7], LONG)] {
        let arch = [
            vec![(x, 0)],
            vec![(20.0, 1)],
            vec![(10.0, 0), (10.0, 1), (-10.0, 2)],
        ];
        draft.curve(
            ends,
            Weighted::along(2, arch, &[]).curve(origin),
            [0.0, 1.0],
        );
    }
    draft.face(Surface::Spline(top), !across, &[4, 5, 6, 7, 8, 9]);
    draft.flat(&[3, 2, 1, 0]);
    draft.flat(&[0, 1, 6, 5, 4]);
    draft.flat(&[1, 2, 7, 6]);
    draft.flat(&[2, 3, 9, 8, 7]);
    draft.flat(&[3, 0, 4, 9]);
    draft.listing()
}
