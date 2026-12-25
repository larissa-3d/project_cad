//! A vertex the file puts within its declared uncertainty of a conic, laid
//! back onto it. Another program writes a vertex where its own arithmetic
//! left it, a hair off the circle or the conic an edge of it runs along,
//! which the kernel holds exactly: laid back, the vertex is where that edge
//! ends. A vertex on two conics, one the laying back would take off another
//! of its edges or faces, and one on no conic at all — through which only
//! lines and meets run — is left where the file puts it.

use glam::DVec3;

use crate::brep::{Curve, Surface};

/// An edge as the laying back reads it: its curve, its two vertices by rank,
/// one twice for an edge back to its start, and the surfaces of the faces on
/// either side of it.
pub(super) struct Run {
    pub curve: Curve,
    pub ends: [usize; 2],
    pub on: Vec<Surface>,
}

/// Each vertex the runs of one conic end at, and those of no other, laid
/// onto that conic's point nearest it where that moves it no further than
/// `uncertainty` and leaves it within `allowance` of every curve and every
/// surface round it.
pub(super) fn laid_back(vertices: &mut [DVec3], runs: &[Run], uncertainty: f64, allowance: f64) {
    let mut at: Vec<Vec<&Run>> = vertices.iter().map(|_| Vec::new()).collect();
    for run in runs {
        let [start, end] = run.ends;
        at[start].push(run);
        if end != start {
            at[end].push(run);
        }
    }
    for (point, round) in vertices.iter_mut().zip(at) {
        let mut conics = (round.iter())
            .map(|run| &run.curve)
            .filter(|curve| matches!(curve, Curve::Circle(_) | Curve::Conic(_)));
        let Some(conic) = conics.next() else {
            continue;
        };
        if conics.any(|other| other != conic) {
            continue;
        }
        let laid = conic.point(conic.parameter(*point));
        let near = |curve: &Curve| curve.point(curve.parameter(laid)).distance(laid) <= allowance;
        let held = round.iter().all(|run| {
            near(&run.curve)
                && (run.on.iter()).all(|surface| surface.distance(laid).abs() <= allowance)
        });
        if laid.distance(*point) <= uncertainty && held {
            *point = laid;
        }
    }
}
