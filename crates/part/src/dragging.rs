//! What a drag writes: which point it takes hold of, what the drop joins or is
//! held by, and nothing at all when the drawing did not take it — a step that
//! changes nothing would be what the next undo takes back.
//!
//! The same for a hand and for a command a model gives. Where the hand is, the
//! magnets and the preview are the interface's.

use glam::DVec2;
use larissa_sketch::{
    Curved, LengthOutcome, PointId, PointPull, SegmentId, SideDrag, Sketch, Turn,
};

use crate::history::{EllipseResize, Operation};
use crate::landing::held_at_drop;

/// Whether a drag can take a point anywhere. The origin and a settled point
/// stay, and so does a point held where two things cross, which reads as
/// settled: `letting_go`, which pulls a point off what holds it, is the one way
/// to move that one — without it it could only ever be freed by deleting the
/// marks that hold it.
pub fn can_take(sketch: &Sketch, point: PointId, letting_go: bool, scale: f64) -> bool {
    if sketch.is_origin(point) {
        return false;
    }
    let holds = sketch.holds_on(point);
    let settled = sketch.settled_points(scale);
    let stuck = settled.get(point.0).copied().unwrap_or(false) || holds.len() > 1;
    !stuck || (letting_go && !holds.is_empty())
}

/// One point dragged through a drawing, as the press found the two.
pub struct PointDrag<'a> {
    pub sketch: &'a Sketch,
    /// The rank of the sketch in the part.
    pub index: usize,
    pub point: PointId,
    pub pull: &'a PointPull,
    pub letting_go: bool,
    pub scale: f64,
}

/// What a drag of the point may do, read once off the drawing as the press
/// found it — the drawing the drop will be replayed on.
pub fn pull_of(sketch: &Sketch, point: PointId, letting_go: bool, scale: f64) -> PointPull {
    if !letting_go {
        return sketch.pull(point, scale);
    }
    let mut reading = sketch.clone();
    reading.let_go(point);
    reading.pull(point, scale)
}

impl PointDrag<'_> {
    /// The whole drawing settled as if the point were let go of at `landing`.
    pub fn settled(&self, landing: DVec2) -> Sketch {
        let mut settling = self.sketch.clone();
        if self.letting_go {
            settling.let_go(self.point);
        }
        settling.settle_pulled(self.pull, landing, self.scale);
        settling
    }

    /// The step a drop at `landing` writes, in the drawing it `settled`; nothing
    /// when the drawing refused it and it neither joined, held nor let go of
    /// anything.
    ///
    /// Two ends laid on top of each other are one corner, not two. The decision
    /// is taken here, at the drop, and recorded: how close is close enough is
    /// `reach`, which depends on the zoom, so re-deriving it on replay could
    /// join a different pair, or none. A point the shape could not take all the
    /// way is joined to nothing, and held by nothing: what the hand is over is
    /// not where the point is.
    ///
    /// It rides in the same step as the drag, because dropping a corner on
    /// another is one gesture and one undo has to take the whole of it back.
    ///
    /// A point dropped on a trait is held there exactly as one born on it is —
    /// but only a point nothing held already: one sliding along its own trait
    /// would otherwise catch on the first crossing it went over. Joining another
    /// point holds nothing: that is a merge, and it is the other point that
    /// stands there afterwards.
    pub fn dropped(&self, settled: &Sketch, landing: DVec2, reach: f64) -> Option<Operation> {
        let merged_into = self.pull.joins(settled, landing, reach, self.scale);
        let held = !self.letting_go && merged_into.is_none() && self.pull.arrived(settled, landing);
        let on = match held {
            true => held_at_drop(self.sketch, settled, self.point, landing),
            false => Vec::new(),
        };
        if !self.letting_go
            && merged_into.is_none()
            && on.is_empty()
            && !reshaped(self.sketch, settled)
        {
            return None;
        }
        Some(Operation::MovePoint {
            sketch: self.index,
            point: self.point,
            position: landing,
            merged_into,
            on,
            let_go: self.letting_go,
        })
    }
}

/// The step moving a selection as one block writes, or nothing for a move of
/// nothing or one the drawing refused.
pub fn group_operation(
    (index, before): (usize, &Sketch),
    settled: &Sketch,
    points: Vec<PointId>,
    by: DVec2,
) -> Option<Operation> {
    (by.length() >= 1e-9 && reshaped(before, settled)).then_some(Operation::MoveMany {
        sketch: index,
        points,
        by,
    })
}

/// Whether a settling moved anything the drawing had: a point, or the size
/// of a circle.
pub fn reshaped(before: &Sketch, after: &Sketch) -> bool {
    before.points() != after.points()
        || before
            .circles()
            .iter()
            .zip(after.circles())
            .any(|(one, other)| one.radius != other.radius)
}

/// The step a side drag writes, or nothing when the hand came back to where
/// it pressed.
pub fn side_operation(index: usize, side: SegmentId, drag: &SideDrag) -> Option<Operation> {
    match drag {
        SideDrag::Across { by } => (by.length() > 1e-9).then_some(Operation::MoveSegment {
            sketch: index,
            segment: side,
            by: *by,
        }),
        SideDrag::Along(turn) => turn_operation(index, turn),
    }
}

/// The step a turn writes, or nothing for a turn of nothing.
pub fn turn_operation(index: usize, turn: &Turn) -> Option<Operation> {
    (turn.angle.abs() > 1e-12).then(|| Operation::TurnShape {
        sketch: index,
        points: turn.points.clone(),
        about: turn.about,
        angle: turn.angle,
    })
}

/// The step a curve slid round writes: its turn and the size it was drawn
/// to, each only when the drawing took it, as one step undone whole. A size
/// given back, or the size the curve already had, is no step; nothing taken
/// is nothing written.
pub fn curve_turn_operation(
    index: usize,
    curve: Curved,
    turn: &Turn,
    turned: LengthOutcome,
    resized: Option<(f64, LengthOutcome)>,
) -> Option<Operation> {
    let mut done: Vec<Operation> = Vec::new();
    if turned == LengthOutcome::Exact {
        done.extend(turn_operation(index, turn));
    }
    if let Some((reach, LengthOutcome::Exact)) = resized {
        done.push(resize_operation(index, curve, reach));
    }
    match done.len() {
        0 | 1 => done.pop(),
        _ => Some(Operation::Gesture(done)),
    }
}

/// The step that draws `curve` to `reach`.
pub fn resize_operation(index: usize, curve: Curved, reach: f64) -> Operation {
    match curve {
        Curved::Circle(circle) => Operation::ResizeCircle {
            sketch: index,
            circle,
            reach,
        },
        Curved::Arc(arc) => Operation::ResizeArc {
            sketch: index,
            arc,
            reach,
        },
        Curved::Ellipse(ellipse) => Operation::ResizeEllipse(EllipseResize {
            sketch: index,
            ellipse,
            reach,
        }),
    }
}
