//! A profile as the drawing hands it to a kernel: closed loops of straight runs
//! and arcs, and the frame they stand in. The exact kernel (`brep`, #498)
//! raises one; the steps the drawing sampled it into are what a turn is read
//! on, and what the numbers of its faces are counted by.

use glam::{DVec2, DVec3};

/// An area of a drawing, handed both ways: as its runs, for the exact kernel,
/// and as the steps and triangles it was sampled into, which a turn is read
/// on ([`crate::turning`]) and counts its faces by.
#[derive(Clone, Debug)]
pub struct Profile<'a> {
    /// The outline and the holes as runs, or `None` when the drawing hands
    /// none: the kernel then declines the area.
    pub exact: Option<(Contour, Vec<Contour>)>,
    pub sampled: Loop<'a>,
    pub sampled_holes: Vec<Loop<'a>>,
    pub triangles: &'a [[DVec2; 3]],
}

/// One closed loop a profile was sampled into, and which of its segments came
/// from the same curve.
///
/// Segment `index` runs from `points[index]` to the point after it, and
/// `curves[index]` names the curve it was sampled from — `None` for a trait
/// drawn straight. Without it, the wall turned from a circle would be counted
/// as as many faces as the circle was sampled into.
#[derive(Clone, Copy, Debug)]
pub struct Loop<'a> {
    pub points: &'a [DVec2],
    pub curves: &'a [Option<usize>],
}

impl<'a> Loop<'a> {
    /// A loop with no curve in it: every segment is a trait drawn straight.
    pub fn straight(points: &'a [DVec2]) -> Self {
        Self {
            points,
            curves: &[],
        }
    }

    /// The curve a segment was sampled from. A loop given fewer marks than it
    /// has segments reads as drawn straight rather than refusing to count.
    pub(crate) fn curve(&self, index: usize) -> Option<usize> {
        self.curves.get(index).copied().flatten()
    }
}

/// How a stretch of a profile runs to the next corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Run {
    Straight,
    /// Along the circle about `center`, the short way round or the long way
    /// as `turn` says, in radians, signed as the turn goes.
    Round {
        center: DVec2,
        turn: f64,
    },
    /// Along the ellipse about `center` whose first semi-axis is `first`, its
    /// second reaching `second` a quarter turn counter-clockwise from it,
    /// `turn` radians of the turn round it measured from the first axis,
    /// signed as the turn goes.
    Oval {
        center: DVec2,
        first: DVec2,
        second: f64,
        turn: f64,
    },
}

/// A closed loop of a profile: `corners[i]` runs to `corners[i + 1]` as
/// `runs[i]` says.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    pub corners: Vec<DVec2>,
    pub runs: Vec<Run>,
}

impl Contour {
    pub fn straight(corners: Vec<DVec2>) -> Self {
        let runs = vec![Run::Straight; corners.len()];
        Self { corners, runs }
    }

    /// A whole circle, as two halves meeting at two corners: the drawing may
    /// hand a circle cut in arcs, and the kernel makes one wall of two arcs on
    /// one circle.
    pub fn circle(center: DVec2, radius: f64) -> Self {
        let half = std::f64::consts::PI;
        Self {
            corners: vec![center + DVec2::X * radius, center - DVec2::X * radius],
            runs: vec![
                Run::Round { center, turn: half },
                Run::Round { center, turn: half },
            ],
        }
    }

    /// An axis-aligned rectangle between two opposite corners, turning
    /// anticlockwise.
    pub fn rectangle(low: DVec2, high: DVec2) -> Self {
        Self::straight(vec![
            low,
            DVec2::new(high.x, low.y),
            high,
            DVec2::new(low.x, high.y),
        ])
    }
}

/// Where a profile stands: an origin and two axes, square and of unit length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: DVec3,
    pub u: DVec3,
    pub v: DVec3,
}

impl Frame {
    pub fn at(&self, point: DVec2) -> DVec3 {
        self.origin + self.u * point.x + self.v * point.y
    }

    pub fn normal(&self) -> DVec3 {
        self.u.cross(self.v)
    }
}
