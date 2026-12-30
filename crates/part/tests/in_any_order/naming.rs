//! Every name an operation holds, read or said another way, in one order: what
//! lets the campaign write an operation again with the ranks its things have in
//! another part.

use larissa_part::history::{CutAsked, CutChange, FaceAnchor, MirrorAsked, PatternChange};
use larissa_part::{Formula, Operation, PointRef, VariableChange, VariableId};
use larissa_sketch::{
    ArcId, Area, ChosenAxis, CircleId, Constraint, Corner, CornerCutId, CurveId, DimensionTarget,
    Element, EllipseId, PointId, SegmentId, Support,
};
use larissa_solid::EdgeName;

/// What a name is of. The elements of a drawing come in the order
/// `Sketch::places` counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Point,
    Segment,
    Circle,
    Arc,
    Ellipse,
    Cut,
    Sketch,
    Section,
    Variable,
    Operation,
    Face,
}

pub const ELEMENTS: [Kind; 6] = [
    Kind::Point,
    Kind::Segment,
    Kind::Circle,
    Kind::Arc,
    Kind::Ellipse,
    Kind::Cut,
];

impl Kind {
    pub fn is_an_element(self) -> bool {
        ELEMENTS.contains(&self)
    }
}

/// Says each name another way, in the order they are met; nothing for one that
/// has none.
pub struct Said<'a>(pub &'a mut dyn FnMut(Kind, usize) -> Option<usize>);

/// The operation with each of its names said so. Nothing when one it cannot do
/// without has none, or when none is left of those it can do without.
pub fn renamed(operation: &Operation, said: &mut Said) -> Option<Operation> {
    let mut done = operation.clone();
    said.operation(&mut done)?;
    Some(done)
}

/// Whether an operation that names several things is done to those that are left:
/// one that lays nothing. The others wait whole.
pub fn is_done_to_the_rest(operation: &Operation) -> bool {
    matches!(
        operation,
        Operation::EraseMany { .. }
            | Operation::MoveMany { .. }
            | Operation::TurnShape { .. }
            | Operation::CutChange(CutChange::TakeOff { .. })
    )
}

impl Said<'_> {
    fn rank(&mut self, kind: Kind, rank: &mut usize) -> Option<()> {
        *rank = (self.0)(kind, *rank)?;
        Some(())
    }

    fn sketch(&mut self, sketch: &mut usize) -> Option<()> {
        self.rank(Kind::Sketch, sketch)
    }

    fn point(&mut self, PointId(rank): &mut PointId) -> Option<()> {
        self.rank(Kind::Point, rank)
    }

    fn segment(&mut self, SegmentId(rank): &mut SegmentId) -> Option<()> {
        self.rank(Kind::Segment, rank)
    }

    fn circle(&mut self, CircleId(rank): &mut CircleId) -> Option<()> {
        self.rank(Kind::Circle, rank)
    }

    fn arc(&mut self, ArcId(rank): &mut ArcId) -> Option<()> {
        self.rank(Kind::Arc, rank)
    }

    fn ellipse(&mut self, EllipseId(rank): &mut EllipseId) -> Option<()> {
        self.rank(Kind::Ellipse, rank)
    }

    fn cut(&mut self, CornerCutId(rank): &mut CornerCutId) -> Option<()> {
        self.rank(Kind::Cut, rank)
    }

    fn support(&mut self, support: &mut Support) -> Option<()> {
        match support {
            Support::Segment(one) | Support::Middle(one) => self.segment(one),
            Support::Circle(one) => self.circle(one),
            Support::Arc(one) => self.arc(one),
            Support::Ellipse(one) => self.ellipse(one),
            Support::Axis(_) => Some(()),
            other => panic!("the campaign lays nothing on {other:?}"),
        }
    }

    fn place(&mut self, place: &mut PointRef) -> Option<()> {
        match place {
            PointRef::Existing(point) => self.point(point),
            PointRef::New(_) => Some(()),
            PointRef::Held { on, .. } => on.iter_mut().try_for_each(|one| self.support(one)),
        }
    }

    fn places<'p>(&mut self, places: impl IntoIterator<Item = &'p mut PointRef>) -> Option<()> {
        places.into_iter().try_for_each(|place| self.place(place))
    }

    fn element(&mut self, element: &mut Element) -> Option<()> {
        match element {
            Element::Point(one) => self.point(one),
            Element::Segment(one) => self.segment(one),
            Element::Circle(one) => self.circle(one),
            Element::Arc(one) => self.arc(one),
            Element::Ellipse(one) => self.ellipse(one),
        }
    }

    fn elements(&mut self, elements: &mut [Element]) -> Option<()> {
        elements.iter_mut().try_for_each(|one| self.element(one))
    }

    /// Those that have a name, every one asked for.
    fn left<T>(&mut self, all: &mut Vec<T>, mut say: impl FnMut(&mut Self, &mut T) -> Option<()>) {
        all.retain_mut(|one| say(self, one).is_some());
    }

    fn axis(&mut self, axis: &mut ChosenAxis) -> Option<()> {
        match axis {
            ChosenAxis::Trait(segment) => self.segment(segment),
            ChosenAxis::Sketch(_) => Some(()),
        }
    }

    fn corners(&mut self, corners: &mut [Corner]) -> Option<()> {
        corners.iter_mut().try_for_each(|corner| match corner {
            Corner::At(point) => self.point(point),
            other => panic!("the campaign names no corner by {other:?}"),
        })
    }

    fn target(&mut self, target: &mut DimensionTarget) -> Option<()> {
        match target {
            DimensionTarget::Length(one) => self.segment(one),
            DimensionTarget::Distance { from, to } => {
                self.point(from)?;
                self.point(to)
            }
            DimensionTarget::Radius(one) | DimensionTarget::Diameter(one) => self.circle(one),
            DimensionTarget::ArcRadius(one) => self.arc(one),
            other => panic!("the campaign sizes no {other:?}"),
        }
    }

    fn rule(&mut self, rule: &mut Constraint) -> Option<()> {
        match rule {
            Constraint::Perpendicular { first, second }
            | Constraint::Parallel { first, second }
            | Constraint::Equal { first, second } => {
                self.segment(first)?;
                self.segment(second)
            }
            Constraint::EqualRadius { first, second } => {
                self.circle(first)?;
                self.circle(second)
            }
            other => panic!("the campaign lays no {other:?}"),
        }
    }

    fn formula(&mut self, formula: &mut Formula) -> Option<()> {
        match formula {
            Formula::Number(_) => Some(()),
            Formula::Variable(VariableId(rank)) => {
                *rank = (self.0)(Kind::Variable, *rank)?;
                Some(())
            }
            Formula::Negative(inside) => self.formula(inside),
            Formula::Combined(_, left, right) => {
                self.formula(left)?;
                self.formula(right)
            }
        }
    }

    fn areas(&mut self, areas: &mut [Area]) -> Option<()> {
        let curves = areas.iter_mut().flat_map(|area| &mut area.bounds).flatten();
        for curve in curves {
            match curve {
                CurveId::Segment(one) => self.segment(one),
                CurveId::Arc(one) => self.arc(one),
                CurveId::Circle(one) => self.circle(one),
                CurveId::Ellipse(one) => self.ellipse(one),
                CurveId::Corner(one) => self.cut(one),
            }?;
        }
        Some(())
    }

    /// A side is every number of its face, each step that had it as its own
    /// having given one: it is the same side for as long as one is left. What
    /// meets the edge at its ends may go without the edge.
    fn edges(&mut self, edges: &mut [EdgeName]) -> Option<()> {
        for edge in edges {
            for side in &mut edge.between {
                self.side(side)?;
            }
            // Kept as the kernel writes them, ascending.
            edge.between.sort();
            for end in &mut edge.ends {
                self.left(end, Self::side);
                end.sort();
            }
        }
        Some(())
    }

    fn side(&mut self, side: &mut Vec<u32>) -> Option<()> {
        self.left(side, |said, face| {
            *face = (said.0)(Kind::Face, *face as usize)? as u32;
            Some(())
        });
        side.sort_unstable();
        (!side.is_empty()).then_some(())
    }

    fn operation(&mut self, operation: &mut Operation) -> Option<()> {
        match operation {
            Operation::Gesture(done) => {
                done.iter_mut().try_for_each(|one| self.operation(one))?;
            }
            Operation::Variable(change) => match change {
                VariableChange::Added { formula, .. } => self.formula(formula)?,
                VariableChange::Edited {
                    variable, formula, ..
                } => {
                    self.rank(Kind::Variable, &mut variable.0)?;
                    self.formula(formula)?;
                }
                VariableChange::Erased { variable } => {
                    self.rank(Kind::Variable, &mut variable.0)?;
                }
            },
            Operation::CreateSketch { on, .. } => {
                if let Some(FaceAnchor { face, .. }) = on {
                    self.rank(Kind::Face, face)?;
                }
            }
            Operation::CreateSketchOnSection { section, .. }
            | Operation::EditSection { section, .. }
            | Operation::DeleteSection { section } => self.rank(Kind::Section, section)?,
            Operation::SaveSection(_) => {}
            Operation::AddPoint { sketch, on, .. } => {
                self.sketch(sketch)?;
                on.iter_mut().try_for_each(|one| self.support(one))?;
            }
            Operation::AddSegment {
                sketch, start, end, ..
            } => {
                self.sketch(sketch)?;
                self.places([start, end])?;
            }
            Operation::AddRectangle {
                sketch,
                corner,
                opposite,
                ..
            } => {
                self.sketch(sketch)?;
                self.places([corner, opposite])?;
            }
            Operation::AddCircle {
                sketch,
                center,
                rim,
                ..
            } => {
                self.sketch(sketch)?;
                self.places([center].into_iter().chain(rim))?;
            }
            Operation::AddArc {
                sketch,
                center,
                start,
                end,
                ..
            } => {
                self.sketch(sketch)?;
                self.places([center, start, end])?;
            }
            Operation::AddEllipse {
                sketch,
                center,
                first,
                second,
                ..
            } => {
                self.sketch(sketch)?;
                self.places([center].into_iter().chain(first).chain(second))?;
            }
            Operation::MovePoint { sketch, point, .. } => {
                self.sketch(sketch)?;
                self.point(point)?;
            }
            Operation::ResizeCircle { sketch, circle, .. } => {
                self.sketch(sketch)?;
                self.circle(circle)?;
            }
            Operation::ResizeArc { sketch, arc, .. } => {
                self.sketch(sketch)?;
                self.arc(arc)?;
            }
            Operation::ResizeEllipse(asked) => {
                self.sketch(&mut asked.sketch)?;
                self.ellipse(&mut asked.ellipse)?;
            }
            Operation::MoveMany { sketch, points, .. }
            | Operation::TurnShape { sketch, points, .. } => {
                self.sketch(sketch)?;
                self.left(points, Self::point);
                (!points.is_empty()).then_some(())?;
            }
            Operation::MoveSegment {
                sketch, segment, ..
            } => {
                self.sketch(sketch)?;
                self.segment(segment)?;
            }
            Operation::SetDimension {
                sketch,
                target,
                value,
                ..
            } => {
                self.sketch(sketch)?;
                self.target(target)?;
                self.formula(value)?;
            }
            Operation::Constrain { sketch, constraint } => {
                self.sketch(sketch)?;
                self.rule(constraint)?;
            }
            Operation::EraseMany {
                sketch,
                elements,
                dimensions,
                constraints,
            } => {
                self.sketch(sketch)?;
                self.left(elements, Self::element);
                self.left(dimensions, Self::target);
                self.left(constraints, Self::rule);
                let some = !elements.is_empty() || !dimensions.is_empty();
                (some || !constraints.is_empty()).then_some(())?;
            }
            Operation::Trim {
                sketch,
                segment,
                from,
                to,
            } => {
                self.sketch(sketch)?;
                self.segment(segment)?;
                self.point(from)?;
                self.point(to)?;
            }
            Operation::TrimArc {
                sketch,
                arc,
                from,
                to,
            } => {
                self.sketch(sketch)?;
                self.arc(arc)?;
                self.point(from)?;
                self.point(to)?;
            }
            Operation::TrimCircle {
                sketch,
                circle,
                between,
            } => {
                self.sketch(sketch)?;
                self.circle(circle)?;
                if let Some((from, to)) = between {
                    self.point(from)?;
                    self.point(to)?;
                }
            }
            Operation::TrimEllipse {
                sketch,
                ellipse,
                between,
            } => {
                self.sketch(sketch)?;
                self.ellipse(ellipse)?;
                if let Some((from, to)) = between {
                    self.point(from)?;
                    self.point(to)?;
                }
            }
            Operation::Split {
                sketch, segments, ..
            } => {
                self.sketch(sketch)?;
                segments.iter_mut().try_for_each(|one| self.segment(one))?;
            }
            Operation::Chamfer {
                sketch, corners, ..
            }
            | Operation::Fillet {
                sketch, corners, ..
            } => {
                self.sketch(sketch)?;
                self.corners(corners)?;
            }
            Operation::Mirror {
                sketch,
                elements,
                axis,
            }
            | Operation::HeldMirror(MirrorAsked {
                sketch,
                elements,
                axis,
            }) => {
                self.sketch(sketch)?;
                self.elements(elements)?;
                self.axis(axis)?;
            }
            Operation::CircularPattern {
                sketch,
                elements,
                centre,
                degrees,
                count,
            } => {
                self.sketch(sketch)?;
                self.elements(elements)?;
                self.point(centre)?;
                self.formula(degrees)?;
                self.formula(count)?;
            }
            Operation::PatternChange(PatternChange {
                laid_by,
                sketch,
                elements,
                centre,
                degrees,
                count,
            }) => {
                self.sketch(sketch)?;
                *laid_by = (self.0)(Kind::Operation, *laid_by as usize)? as u32;
                self.elements(elements)?;
                self.point(centre)?;
                self.formula(degrees)?;
                self.formula(count)?;
            }
            Operation::RectangularPattern {
                sketch,
                elements,
                direction,
                along,
                across,
            } => {
                self.sketch(sketch)?;
                self.elements(elements)?;
                self.axis(direction)?;
                for repeats in [along, across] {
                    self.formula(&mut repeats.step)?;
                    self.formula(&mut repeats.count)?;
                }
            }
            Operation::Extrude {
                sketch,
                areas,
                distance,
                ..
            } => {
                self.sketch(sketch)?;
                self.areas(areas)?;
                self.formula(distance)?;
            }
            Operation::Blend { edges, size, .. } => {
                self.edges(edges)?;
                self.formula(size)?;
            }
            Operation::CutChange(change) => match change {
                CutChange::Reshape { sketch, cut, value } => {
                    self.sketch(sketch)?;
                    self.cut(cut)?;
                    if let CutAsked::Fillet(radius) = value {
                        self.formula(radius)?;
                    }
                }
                CutChange::TakeOff { sketch, cuts } => {
                    self.sketch(sketch)?;
                    self.left(cuts, Self::cut);
                    (!cuts.is_empty()).then_some(())?;
                }
                other => panic!("the campaign asks for no {other:?}"),
            },
            Operation::EditMatter { raised_by, to } => {
                *raised_by = (self.0)(Kind::Operation, *raised_by as usize)? as u32;
                self.operation(to)?;
            }
            other => panic!("the campaign records no {other:?}"),
        }
        Some(())
    }
}
