//! Why a corner refuses a cut, as the tool says it: the drawing says which
//! sides meet where, and which side refuses a chamfer.

use larissa_sketch::CutRefused;

/// The key of the sentence that says why a corner was refused a cut.
pub(super) fn said_of(refused: CutRefused) -> &'static str {
    match refused {
        CutRefused::ChamferOnACurve => "sketch.chamfer_needs_two_traits",
        CutRefused::NoCorner => "sketch.chamfer_needs_a_corner",
    }
}
