//! When a step of matter comes to nothing, asked the same by a panel, by a
//! command and by the replay: a size too small to raise anything, and a part
//! left with the matter it had.
//!
//! A size of exactly 0.000001 mm raises nothing, on replay too, where it once
//! did: on purpose, since the panel already refused to lay one.

/// A size no further from zero than this raises nothing.
const NOTHING: f64 = 1e-6;

/// How near two volumes stand, relative to the larger, to be the same
/// matter.
const SAME_MATTER: f64 = 1e-9;

/// Whether a distance in millimetres, either way along the plane, is far
/// enough to raise anything.
pub fn raises(distance: f64) -> bool {
    distance.abs() > NOTHING
}

/// Whether a turn of that many degrees, either way round, turns anything: a
/// whole turn at most.
pub fn turns(degrees: f64) -> bool {
    raises(degrees) && degrees.abs() <= 360.0
}

/// Whether the matter is what it was, read off its volume rather than off the
/// body: the exact kernel hands back a body built anew even from a cut that
/// missed.
pub fn same_matter(before: f64, after: f64) -> bool {
    (after - before).abs() <= SAME_MATTER * before.abs().max(after.abs())
}
