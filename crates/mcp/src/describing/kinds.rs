//! What each operation of the history is called when the part is described.

use larissa_part::Operation;
use larissa_part::history::BlendShape;

/// The kind of a step. One folded from several goes by the first that is not
/// an erasing, as the history the user reads names it.
pub(super) fn of(operation: &Operation) -> &'static str {
    match operation {
        Operation::Gesture(done) => done
            .iter()
            .find(|part| !matches!(part, Operation::EraseMany { .. }))
            .or(done.first())
            .map_or("nothing", of),
        Operation::Variable(_) => "variable",
        Operation::Import(_) => "import",
        Operation::CreateSketch { .. } | Operation::CreateSketchOnSection { .. } => "sketch",
        Operation::AddPoint { .. } => "point",
        Operation::AddSegment { .. } => "line",
        Operation::AddSymmetricSegment { .. } => "symmetric_line",
        Operation::AddRectangle { .. } => "rectangle",
        Operation::AddCircle { .. } => "circle",
        Operation::AddArc { .. } => "arc",
        Operation::AddEllipse { .. } => "ellipse",
        Operation::MovePoint { .. }
        | Operation::MoveMany { .. }
        | Operation::MoveSegment { .. } => "move",
        Operation::TurnShape { .. } => "turn",
        Operation::ResizeCircle { .. }
        | Operation::ResizeArc { .. }
        | Operation::ResizeEllipse(_) => "resize",
        Operation::MoveDimension { .. } => "move_dimension",
        Operation::SetDimension { .. } => "dimension",
        Operation::MergePoints { .. } => "merge_points",
        Operation::Constrain { .. } => "rule",
        Operation::EraseMany { .. } => "erase",
        Operation::Trim { .. }
        | Operation::TrimArc { .. }
        | Operation::TrimCircle { .. }
        | Operation::TrimEllipse { .. } => "trim",
        Operation::Split { .. } => "split",
        Operation::Chamfer { .. } => "corner_chamfer",
        Operation::Fillet { .. } => "corner_fillet",
        Operation::CutChange(_) => "corner_cut_change",
        Operation::Mirror { .. } | Operation::HeldMirror(_) => "mirror",
        Operation::CircularPattern { .. } => "circular_pattern",
        Operation::RectangularPattern { .. } => "rectangular_pattern",
        Operation::PatternChange(_) => "pattern_change",
        Operation::Extrude { .. } => "extrude",
        Operation::Revolve { .. } => "revolve",
        Operation::Blend { shape, .. } => match shape {
            BlendShape::Fillet => "fillet",
            BlendShape::Chamfer => "chamfer",
        },
        Operation::EditMatter { .. } => "matter_change",
        Operation::SaveSection(_) => "section",
        Operation::EditSection { .. } => "section_change",
        Operation::DeleteSection { .. } => "section_deletion",
    }
}
