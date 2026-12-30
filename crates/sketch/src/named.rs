//! Everything a drawing names by its rank, whatever says it: a rule, a value, a
//! support, a corner, the area a step of matter stands on. One walk, which says
//! each name another way: what reads the names is a walk that says them the same.
//!
//! No match here has a wildcard arm, so a kind added later says what it names.

use crate::arc::ArcId;
use crate::axis::ChosenAxis;
use crate::constraints::{Constraint, DimensionTarget};
use crate::corner::Corner;
use crate::corner_cut::{CornerCutId, CutSide};
use crate::element::Element;
use crate::ellipse::EllipseId;
use crate::holding::Support;
use crate::naming::{Area, CurveId};
use crate::sketch::{CircleId, PointId, SegmentId};
use crate::symmetry::{CircleSymmetry, Symmetry};

/// What a rank is counted among, in the order [`Sketch::places`] counts them.
///
/// [`Sketch::places`]: crate::Sketch::places
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RankOf {
    Point,
    Segment,
    Circle,
    Arc,
    Ellipse,
    Cut,
}

/// The rank a name goes by now; nothing for what is not there.
pub type Say<'a> = dyn FnMut(RankOf, usize) -> Option<usize> + 'a;

/// Something that names elements of a drawing.
pub trait Named: Sized {
    /// The same, each of its names as `say` gives it. Nothing when one of them
    /// has none: said with the others alone, it would be something else.
    fn renamed(self, say: &mut Say) -> Option<Self>;
}

macro_rules! named_by_its_rank {
    ($($id:ident: $of:ident),*) => {
        $(impl Named for $id {
            fn renamed(self, say: &mut Say) -> Option<Self> {
                say(RankOf::$of, self.0).map($id)
            }
        })*
    };
}

named_by_its_rank!(
    PointId: Point,
    SegmentId: Segment,
    CircleId: Circle,
    ArcId: Arc,
    EllipseId: Ellipse,
    CornerCutId: Cut
);

/// Nothing named is nothing missing.
impl<T: Named> Named for Option<T> {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        match self {
            Some(one) => one.renamed(say).map(Some),
            None => Some(None),
        }
    }
}

impl<T: Named> Named for Vec<T> {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        self.into_iter().map(|one| one.renamed(say)).collect()
    }
}

impl<A: Named, B: Named> Named for (A, B) {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some((self.0.renamed(say)?, self.1.renamed(say)?))
    }
}

impl<T: Named> Named for [T; 2] {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        let [first, second] = self;
        Some([first.renamed(say)?, second.renamed(say)?])
    }
}

/// The variants that hold one name and nothing else.
macro_rules! one_name {
    ($($kind:ident: $($variant:ident)|+;)*) => {
        $(impl Named for $kind {
            fn renamed(self, say: &mut Say) -> Option<Self> {
                Some(match self {
                    $(Self::$variant(named) => Self::$variant(named.renamed(say)?),)+
                })
            }
        })*
    };
}

one_name!(
    Element: Point | Segment | Circle | Arc | Ellipse;
    CurveId: Segment | Arc | Circle | Ellipse | Corner;
    CutSide: Trait | Arc | ArcOfEllipse;
);

impl Named for ChosenAxis {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Trait(segment) => Self::Trait(segment.renamed(say)?),
            Self::Sketch(axis) => Self::Sketch(axis),
        })
    }
}

impl Named for Support {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Segment(id) => Self::Segment(id.renamed(say)?),
            Self::Middle(id) => Self::Middle(id.renamed(say)?),
            Self::Circle(id) => Self::Circle(id.renamed(say)?),
            Self::Arc(id) => Self::Arc(id.renamed(say)?),
            Self::Ellipse(id) => Self::Ellipse(id.renamed(say)?),
            Self::Axis(axis) => Self::Axis(axis),
            Self::CutPoint(id, at) => Self::CutPoint(id.renamed(say)?, at),
            Self::Cut(id) => Self::Cut(id.renamed(say)?),
        })
    }
}

impl Named for Corner {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::At(point) => Self::At(point.renamed(say)?),
            Self::Between(first, second) => {
                Self::Between(first.renamed(say)?, second.renamed(say)?)
            }
            Self::BetweenAt(point, first, second) => Self::BetweenAt(
                point.renamed(say)?,
                first.renamed(say)?,
                second.renamed(say)?,
            ),
        })
    }
}

impl Named for Area {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(Self {
            bounds: self.bounds.renamed(say)?,
            inside: self.inside,
        })
    }
}

impl Named for DimensionTarget {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Length(segment) => Self::Length(segment.renamed(say)?),
            Self::Distance { from, to } => Self::Distance {
                from: from.renamed(say)?,
                to: to.renamed(say)?,
            },
            Self::Angle {
                first,
                first_along,
                second,
                second_along,
            } => Self::Angle {
                first: first.renamed(say)?,
                first_along,
                second: second.renamed(say)?,
                second_along,
            },
            Self::AngleBetween {
                first,
                first_toward,
                second,
                second_toward,
            } => Self::AngleBetween {
                first: first.renamed(say)?,
                first_toward,
                second: second.renamed(say)?,
                second_toward,
            },
            Self::AxisAngle {
                segment,
                segment_toward,
                axis,
                axis_toward,
            } => Self::AxisAngle {
                segment: segment.renamed(say)?,
                segment_toward,
                axis,
                axis_toward,
            },
            Self::PointToSegment { point, segment } => Self::PointToSegment {
                point: point.renamed(say)?,
                segment: segment.renamed(say)?,
            },
            Self::Projected { from, to, axis } => Self::Projected {
                from: from.renamed(say)?,
                to: to.renamed(say)?,
                axis,
            },
            Self::Radius(circle) => Self::Radius(circle.renamed(say)?),
            Self::Diameter(circle) => Self::Diameter(circle.renamed(say)?),
            Self::ArcRadius(arc) => Self::ArcRadius(arc.renamed(say)?),
            Self::ArcSweep(arc) => Self::ArcSweep(arc.renamed(say)?),
        })
    }
}

/// Each variant with its names, then what it holds besides.
macro_rules! rules {
    ($($variant:ident { $($name:ident),+ $(; $($besides:ident),+)? })*) => {
        impl Named for Constraint {
            fn renamed(self, say: &mut Say) -> Option<Self> {
                Some(match self {
                    $(Self::$variant { $($name,)+ $($($besides,)+)? } => Self::$variant {
                        $($name: $name.renamed(say)?,)+
                        $($($besides,)+)?
                    },)*
                    Self::Symmetric(pair) => Self::Symmetric(Symmetry {
                        point: pair.point.renamed(say)?,
                        twin: pair.twin.renamed(say)?,
                        axis: pair.axis.renamed(say)?,
                    }),
                    Self::SymmetricCircles(pair) => Self::SymmetricCircles(CircleSymmetry {
                        circle: pair.circle.renamed(say)?,
                        twin: pair.twin.renamed(say)?,
                        axis: pair.axis.renamed(say)?,
                    }),
                })
            }
        }
    };
}

rules!(
    Perpendicular { first, second }
    Parallel { first, second }
    Equal { first, second }
    Collinear { first, second }
    EqualRadius { first, second }
    EqualRadiusArc { first, second }
    EqualRadiusArcCircle { arc, circle }
    OnSegment { point, segment; from }
    Midpoint { point, segment }
    Tangent { circle, segment, at; from }
    ArcTangent { arc, segment, at; from }
    EllipseTangent { ellipse, segment, at; from }
    OnCircle { point, circle; from }
    OnArc { point, arc; from }
    OnEllipse { point, ellipse; from }
    AtCutPoint { point, cut; at }
    OnCut { point, cut }
    CutTangent { cut, segment; from }
    OnAxis { point; axis }
    AxisCollinear { segment; axis }
    AxisParallel { segment; axis }
    AxisPerpendicular { segment; axis }
    Fixed { element }
);
