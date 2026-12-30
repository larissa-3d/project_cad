//! How many places a drawing has taken, kind by kind.

use crate::arc::ArcId;
use crate::corner_cut::CornerCutId;
use crate::ellipse::EllipseId;
use crate::named::RankOf;
use crate::sketch::{CircleId, PointId, SegmentId, Sketch};

impl Sketch {
    /// How many points, traits, circles, arcs, ellipses and cuts were ever laid,
    /// the erased ones included: the rank the next of each is given.
    pub fn places(&self) -> [usize; 6] {
        [
            self.points().len(),
            self.segments().len(),
            self.circles().len(),
            self.arcs().len(),
            self.ellipses().len(),
            self.corner_cuts().len(),
        ]
    }

    /// Whether what was laid at that place was erased since.
    pub fn is_erased(&self, kind: RankOf, rank: usize) -> bool {
        match kind {
            RankOf::Point => self.is_erased_point(PointId(rank)),
            RankOf::Segment => self.is_erased_segment(SegmentId(rank)),
            RankOf::Circle => self.is_erased_circle(CircleId(rank)),
            RankOf::Arc => self.is_erased_arc(ArcId(rank)),
            RankOf::Ellipse => self.is_erased_ellipse(EllipseId(rank)),
            RankOf::Cut => self.is_erased_cut(CornerCutId(rank)),
        }
    }
}
