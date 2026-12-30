//! What an operation names of the part before it, by its rank: the elements of
//! a drawing here, the faces of the matter where they are looked for. One walk,
//! which says each element another way.

use larissa_sketch::{Named, Say, Support};

use super::{CutChange, MirrorAsked, Operation, PatternChange, PointRef, RevolutionAxis};

/// Where the ranks an operation names are counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum NamesIn {
    /// Among what the operations of that sketch lay.
    Drawing(usize),
    /// Among the faces the steps of matter make.
    Matter,
}

impl Operation {
    /// Where what it names by a rank is counted; nothing when it names none.
    pub(crate) fn names_in(&self) -> Option<NamesIn> {
        match self {
            Self::CreateSketch { on: Some(_), .. } | Self::Blend { .. } => Some(NamesIn::Matter),
            Self::SaveSection(asked) | Self::EditSection { to: asked, .. } => {
                asked.on.map(|_| NamesIn::Matter)
            }
            Self::EditMatter { to, .. } => to.names_in(),
            Self::Extrude { sketch, .. } | Self::Revolve { sketch, .. } => {
                Some(NamesIn::Drawing(*sketch))
            }
            _ => {
                let sketch = self.edits()?;
                let mut names_one = false;
                self.clone().renamed(&mut |_, rank| {
                    names_one = true;
                    Some(rank)
                });
                names_one.then_some(NamesIn::Drawing(sketch))
            }
        }
    }

    /// Whether it lays nothing, and is done to what is left when some of what it
    /// names is gone. What lays something waits whole.
    pub(crate) fn is_done_to_the_rest(&self) -> bool {
        match self {
            Self::Gesture(done) => done.iter().all(Self::is_done_to_the_rest),
            Self::EraseMany { .. }
            | Self::MoveMany { .. }
            | Self::TurnShape { .. }
            | Self::CutChange(CutChange::TakeOff { .. }) => true,
            _ => false,
        }
    }

    /// The same with each element it names as `say` gives it, or with those that
    /// are left where [`Self::is_done_to_the_rest`]. Nothing when one it cannot
    /// do without has no name, or none is left. The matches have no wildcard
    /// arm, so an operation added later has to say.
    pub(crate) fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Gesture(done) => {
                let mut left = Vec::with_capacity(done.len());
                for one in done {
                    let may_go = one.is_done_to_the_rest();
                    match one.renamed(say) {
                        Some(one) => left.push(one),
                        None if may_go => {}
                        None => return None,
                    }
                }
                (!left.is_empty()).then_some(Self::Gesture(left))?
            }
            Self::Variable(_)
            | Self::Import(_)
            | Self::CreateSketch { .. }
            | Self::CreateSketchOnSection { .. }
            | Self::SaveSection(_)
            | Self::EditSection { .. }
            | Self::DeleteSection { .. }
            | Self::Blend { .. } => self,
            Self::EditMatter { raised_by, to } => Self::EditMatter {
                raised_by,
                to: Box::new(to.renamed(say)?),
            },
            Self::EraseMany {
                sketch,
                elements,
                dimensions,
                constraints,
            } => {
                let elements = left_of(elements, say);
                let dimensions = left_of(dimensions, say);
                let constraints = left_of(constraints, say);
                let none = elements.is_empty() && dimensions.is_empty() && constraints.is_empty();
                (!none).then_some(Self::EraseMany {
                    sketch,
                    elements,
                    dimensions,
                    constraints,
                })?
            }
            Self::MoveMany { sketch, points, by } => Self::MoveMany {
                sketch,
                points: some_left_of(points, say)?,
                by,
            },
            Self::TurnShape {
                sketch,
                points,
                about,
                angle,
            } => Self::TurnShape {
                sketch,
                points: some_left_of(points, say)?,
                about,
                angle,
            },
            Self::CutChange(change) => Self::CutChange(match change {
                CutChange::TakeOff { sketch, cuts } => CutChange::TakeOff {
                    sketch,
                    cuts: some_left_of(cuts, say)?,
                },
                CutChange::Reshape { sketch, cut, value } => CutChange::Reshape {
                    sketch,
                    cut: cut.renamed(say)?,
                    value,
                },
                CutChange::SwapSides { sketch, cut } => CutChange::SwapSides {
                    sketch,
                    cut: cut.renamed(say)?,
                },
                CutChange::Construction {
                    sketch,
                    cut,
                    construction,
                } => CutChange::Construction {
                    sketch,
                    cut: cut.renamed(say)?,
                    construction,
                },
            }),
            Self::ResizeEllipse(mut asked) => {
                asked.ellipse = asked.ellipse.renamed(say)?;
                Self::ResizeEllipse(asked)
            }
            Self::HeldMirror(asked) => Self::HeldMirror(MirrorAsked {
                sketch: asked.sketch,
                elements: asked.elements.renamed(say)?,
                axis: asked.axis.renamed(say)?,
            }),
            Self::PatternChange(change) => Self::PatternChange(PatternChange {
                elements: change.elements.renamed(say)?,
                centre: change.centre.renamed(say)?,
                ..change
            }),
            named => return named.each_renamed(say),
        })
    }
}

/// Each variant with what it names, then what it says besides.
macro_rules! named_by {
    ($($variant:ident { $($name:ident),+ $(; $($besides:ident),+)? })*) => {
        impl Operation {
            /// The operations that name what they do by their fields alone, and
            /// need all of it.
            fn each_renamed(self, say: &mut Say) -> Option<Self> {
                match self {
                    $(Self::$variant { sketch, $($name,)+ $($($besides,)+)? } => {
                        Some(Self::$variant {
                            sketch,
                            $($name: $name.renamed(say)?,)+
                            $($($besides,)+)?
                        })
                    })*
                    Self::Gesture(_)
                    | Self::Variable(_)
                    | Self::Import(_)
                    | Self::CreateSketch { .. }
                    | Self::CreateSketchOnSection { .. }
                    | Self::SaveSection(_)
                    | Self::EditSection { .. }
                    | Self::DeleteSection { .. }
                    | Self::Blend { .. }
                    | Self::EditMatter { .. }
                    | Self::EraseMany { .. }
                    | Self::MoveMany { .. }
                    | Self::TurnShape { .. }
                    | Self::CutChange(_)
                    | Self::ResizeEllipse(_)
                    | Self::HeldMirror(_)
                    | Self::PatternChange(_) => Some(self),
                }
            }
        }
    };
}

named_by!(
    AddPoint { on; position }
    AddSegment { start, end; construction }
    AddSymmetricSegment { middle, end; construction }
    AddRectangle { corner, opposite; construction }
    AddCircle { center, rim; radius, construction }
    AddArc { center, start, end; construction }
    AddEllipse { center, first, second, drawn; construction }
    MovePoint { point, merged_into, on; position, let_go }
    ResizeCircle { circle; reach }
    ResizeArc { arc; reach }
    MoveSegment { segment; by }
    MoveDimension { target; offset }
    SetDimension { target; value, placement }
    Extrude { areas; distance, mode }
    Revolve { areas, axis; angle, mode }
    MergePoints { kept, dropped }
    Constrain { constraint }
    Trim { segment, from, to }
    TrimArc { arc, from, to }
    TrimCircle { circle, between }
    TrimEllipse { ellipse, between }
    Split { segments, arcs; at }
    Chamfer { corners; mode, construction }
    Fillet { corners; radius, construction }
    Mirror { elements, axis }
    CircularPattern { elements, centre; degrees, count }
    RectangularPattern { elements, direction; along, across }
);

impl Named for PointRef {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Existing(point) => Self::Existing(point.renamed(say)?),
            Self::New(at) => Self::New(at),
            Self::Held { at, on } => Self::Held {
                at,
                on: Vec::<Support>::renamed(on, say)?,
            },
        })
    }
}

impl Named for RevolutionAxis {
    fn renamed(self, say: &mut Say) -> Option<Self> {
        Some(match self {
            Self::Segment(segment) => Self::Segment(segment.renamed(say)?),
            Self::Sketch(axis) => Self::Sketch(axis),
        })
    }
}

fn left_of<T: Named>(all: Vec<T>, say: &mut Say) -> Vec<T> {
    let left = all.into_iter().filter_map(|one| one.renamed(say));
    left.collect()
}

fn some_left_of<T: Named>(all: Vec<T>, say: &mut Say) -> Option<Vec<T>> {
    Some(left_of(all, say)).filter(|left| !left.is_empty())
}
