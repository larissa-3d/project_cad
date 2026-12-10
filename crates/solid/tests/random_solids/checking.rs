//! What a solid was promised, held against what its triangles enclose, and
//! against the box its inputs span.
//!
//! The check that ran a case through the flats and held each result to its
//! inputs' own triangles went with the flats (#579): a case is held to the
//! arithmetic instead, `held_to_arithmetic`, on the exact kernel or through
//! the application's body.

use glam::DVec3;
use larissa_solid::soundness::{Flaw, Lines, NEAR, Spans, Triangle, enclosed, reach};

use super::Leaf;

/// How far a prism may land from its area times its height, as a fraction of
/// that volume: rounding, and nothing else.
const PRISM: f64 = 1e-9;

/// Whether a solid raised on its own encloses what arithmetic promised for
/// its leaf.
pub fn kept_its_promise(leaf: &Leaf, triangles: &[Triangle]) -> Result<(), Flaw> {
    let (promised, loss) = leaf.promise();
    let got = enclosed(triangles);
    let rounding = PRISM * promised.max(1.0);
    if got < promised - loss - rounding || got > promised + rounding {
        return Err(Flaw::Volume {
            promised,
            enclosed: got,
            worst: None,
        });
    }
    Ok(())
}

/// Whether a result stays inside the box its inputs span: matter found outside
/// it was promised nowhere, and no line of measure passes there to see it.
pub fn within_reach(
    (low, high): (DVec3, DVec3),
    lines: &Lines,
    promised: &[Spans],
    triangles: &[Triangle],
) -> Result<(), Flaw> {
    let room = NEAR * reach(triangles);
    let outside = triangles
        .iter()
        .flatten()
        .any(|corner| corner.cmplt(low - room).any() || corner.cmpgt(high + room).any());
    if outside {
        return Err(Flaw::Volume {
            promised: lines.volume(promised),
            enclosed: enclosed(triangles),
            worst: None,
        });
    }
    Ok(())
}
