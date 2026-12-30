//! Which sketch an operation edits, which is what files it under a step of
//! the design.

use super::{EllipseResize, MirrorAsked, Operation};

impl Operation {
    /// Whether it raises or turns that sketch into matter.
    pub fn is_made_from(&self, sketch: usize) -> bool {
        matches!(self, Self::Extrude { sketch: from, .. } | Self::Revolve { sketch: from, .. }
            if *from == sketch)
    }

    /// The sketch it raises or turns into matter.
    pub(crate) fn raised_from(&self) -> Option<usize> {
        match self {
            Self::Extrude { sketch, .. } | Self::Revolve { sketch, .. } => Some(*sketch),
            _ => None,
        }
    }

    /// The sketch it edits, or raises or turns into matter.
    pub(crate) fn drawing(&self) -> Option<usize> {
        self.raised_from().or_else(|| self.edits())
    }

    /// What a step of matter is changed to, or itself.
    pub(crate) fn as_it_changes(&self) -> &Self {
        match self {
            Self::EditMatter { to, .. } => to,
            _ => self,
        }
    }

    /// The sketch this operation edits, when it edits one.
    ///
    /// It is what says which step the operation belongs to, and so when it is
    /// replayed: a corner of the first sketch dragged long after an extrusion
    /// was raised from it is still the first sketch's business, and is played
    /// before that extrusion.
    ///
    /// Those that open a step answer `None` — they are a step rather than
    /// something recorded under one, and `Extrude` and `Revolve` name the
    /// sketch they stand on rather than one they change. A change to the
    /// variables answers `None` too: it belongs to the part, not to a step;
    /// and so does a change to a section, which is a step of its own, and a
    /// change to a step of matter, filed under that step.
    ///
    /// The match has no wildcard arm, so an operation added later has to say
    /// where it belongs instead of quietly landing wherever the list ends.
    pub fn edits(&self) -> Option<usize> {
        match self {
            Self::CreateSketch { .. }
            | Self::Import(_)
            | Self::Extrude { .. }
            | Self::Revolve { .. }
            | Self::CreateSketchOnSection { .. }
            | Self::Variable(_)
            | Self::SaveSection(_)
            | Self::EditSection { .. }
            | Self::DeleteSection { .. }
            | Self::EditMatter { .. }
            | Self::Blend { .. } => None,
            Self::Gesture(done) => done.iter().find_map(Self::edits),
            Self::AddPoint { sketch, .. }
            | Self::AddSegment { sketch, .. }
            | Self::AddSymmetricSegment { sketch, .. }
            | Self::AddRectangle { sketch, .. }
            | Self::AddCircle { sketch, .. }
            | Self::AddArc { sketch, .. }
            | Self::AddEllipse { sketch, .. }
            | Self::MovePoint { sketch, .. }
            | Self::ResizeCircle { sketch, .. }
            | Self::ResizeArc { sketch, .. }
            | Self::ResizeEllipse(EllipseResize { sketch, .. })
            | Self::MoveMany { sketch, .. }
            | Self::MoveSegment { sketch, .. }
            | Self::TurnShape { sketch, .. }
            | Self::MoveDimension { sketch, .. }
            | Self::SetDimension { sketch, .. }
            | Self::MergePoints { sketch, .. }
            | Self::Constrain { sketch, .. }
            | Self::EraseMany { sketch, .. }
            | Self::Trim { sketch, .. }
            | Self::TrimArc { sketch, .. }
            | Self::TrimCircle { sketch, .. }
            | Self::TrimEllipse { sketch, .. }
            | Self::Split { sketch, .. }
            | Self::Chamfer { sketch, .. }
            | Self::Fillet { sketch, .. }
            | Self::Mirror { sketch, .. }
            | Self::HeldMirror(MirrorAsked { sketch, .. })
            | Self::CircularPattern { sketch, .. }
            | Self::RectangularPattern { sketch, .. } => Some(*sketch),
            Self::CutChange(change) => Some(change.sketch()),
            Self::PatternChange(change) => Some(change.sketch),
        }
    }
}
