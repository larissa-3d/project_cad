//! The box the view frames and a section is laid across: around one body, or
//! around every body of a part read with several.

use glam::DVec3;
use larissa_solid::Body;

pub(crate) trait Boxed {
    /// The lowest and the highest corner of the box it all fits in, nothing
    /// when it holds no matter.
    fn box_around(&self) -> Option<(DVec3, DVec3)>;
}

impl Boxed for Body {
    fn box_around(&self) -> Option<(DVec3, DVec3)> {
        self.bounds()
    }
}

impl Boxed for [Body] {
    fn box_around(&self) -> Option<(DVec3, DVec3)> {
        self.iter()
            .filter_map(Body::bounds)
            .reduce(|(low, high), (lower, higher)| (low.min(lower), high.max(higher)))
    }
}
