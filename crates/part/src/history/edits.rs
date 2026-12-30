//! Which sketch an operation edits, which is what files it under a step of
//! the design.

use super::{CutChange, EllipseResize, MirrorAsked, Operation, PatternChange};

/// Every operation done in a drawing, with the rank of its sketch.
macro_rules! in_a_drawing {
    ($sketch:pat) => {
        in_a_drawing!(@
            AddPoint AddSegment AddSymmetricSegment AddRectangle AddCircle AddArc
            AddEllipse MovePoint ResizeCircle ResizeArc MoveMany MoveSegment
            TurnShape MoveDimension SetDimension MergePoints Constrain EraseMany
            Trim TrimArc TrimCircle TrimEllipse Split Chamfer Fillet Mirror
            CircularPattern RectangularPattern,
            $sketch
        )
    };
    (@ $($variant:ident)*, $sketch:pat) => {
        $(Self::$variant { sketch: $sketch, .. })|*
        | Self::ResizeEllipse(EllipseResize { sketch: $sketch, .. })
        | Self::HeldMirror(MirrorAsked { sketch: $sketch, .. })
        | Self::PatternChange(PatternChange { sketch: $sketch, .. })
        | Self::CutChange(
            CutChange::Reshape { sketch: $sketch, .. }
            | CutChange::TakeOff { sketch: $sketch, .. }
            | CutChange::SwapSides { sketch: $sketch, .. }
            | CutChange::Construction { sketch: $sketch, .. },
        )
    };
}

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

    /// The same, or that of the step of matter it changes.
    pub(super) fn drawing_named(&self) -> Option<usize> {
        self.as_it_changes().drawing()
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
            in_a_drawing!(sketch) => Some(*sketch),
        }
    }

    /// The same done in that sketch, raised from it or turned from it.
    pub(super) fn in_the_sketch(mut self, rank: usize) -> Self {
        match self {
            Self::Gesture(done) => {
                let done = done.into_iter().map(|one| one.in_the_sketch(rank));
                return Self::Gesture(done.collect());
            }
            Self::EditMatter { raised_by, to } => {
                let to = Box::new(to.in_the_sketch(rank));
                return Self::EditMatter { raised_by, to };
            }
            in_a_drawing!(ref mut sketch)
            | Self::Extrude { ref mut sketch, .. }
            | Self::Revolve { ref mut sketch, .. } => *sketch = rank,
            _ => {}
        }
        self
    }
}
