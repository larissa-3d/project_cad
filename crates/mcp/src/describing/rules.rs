//! Rules and dimensions, each as a kind and the names of what it holds.

use larissa_sketch::{ChosenAxis, Constraint, DimensionTarget, Element, SketchAxis};

use crate::names::{of_axis, of_cut, of_cut_point, of_element};

fn names(elements: impl IntoIterator<Item = Element>) -> Vec<String> {
    elements.into_iter().map(of_element).collect()
}

pub(super) fn axis(axis: ChosenAxis) -> String {
    match axis {
        ChosenAxis::Trait(id) => of_element(Element::Segment(id)),
        ChosenAxis::Sketch(axis) => of_axis(axis),
    }
}

fn with_axis(mut of: Vec<String>, along: SketchAxis) -> Vec<String> {
    of.push(of_axis(along));
    of
}

pub(crate) fn rule(constraint: Constraint) -> (&'static str, Vec<String>) {
    use Element::{Arc, Circle, Ellipse, Point, Segment};
    match constraint {
        Constraint::Perpendicular { first, second } => {
            ("perpendicular", names([Segment(first), Segment(second)]))
        }
        Constraint::Parallel { first, second } => {
            ("parallel", names([Segment(first), Segment(second)]))
        }
        Constraint::Equal { first, second } => ("equal", names([Segment(first), Segment(second)])),
        Constraint::EqualRadius { first, second } => {
            ("equal_radius", names([Circle(first), Circle(second)]))
        }
        Constraint::EqualRadiusArc { first, second } => {
            ("equal_radius", names([Arc(first), Arc(second)]))
        }
        Constraint::EqualRadiusArcCircle { arc, circle } => {
            ("equal_radius", names([Arc(arc), Circle(circle)]))
        }
        Constraint::OnSegment { point, segment, .. } => {
            ("on_line", names([Point(point), Segment(segment)]))
        }
        Constraint::Collinear { first, second } => {
            ("collinear", names([Segment(first), Segment(second)]))
        }
        Constraint::Tangent {
            circle, segment, ..
        } => ("tangent", names([Circle(circle), Segment(segment)])),
        Constraint::ArcTangent { arc, segment, .. } => {
            ("tangent", names([Arc(arc), Segment(segment)]))
        }
        Constraint::OnCircle { point, circle, .. } => {
            ("on_curve", names([Point(point), Circle(circle)]))
        }
        Constraint::OnArc { point, arc, .. } => ("on_curve", names([Point(point), Arc(arc)])),
        Constraint::EllipseTangent {
            ellipse, segment, ..
        } => ("tangent", names([Ellipse(ellipse), Segment(segment)])),
        Constraint::OnEllipse { point, ellipse, .. } => {
            ("on_curve", names([Point(point), Ellipse(ellipse)]))
        }
        Constraint::AtCutPoint { point, cut, at } => (
            "at_cut",
            vec![of_element(Point(point)), of_cut_point(cut, at)],
        ),
        Constraint::OnCut { point, cut } => {
            ("on_curve", vec![of_element(Point(point)), of_cut(cut)])
        }
        Constraint::CutTangent { cut, segment, .. } => {
            ("tangent", vec![of_cut(cut), of_element(Segment(segment))])
        }
        Constraint::OnAxis { point, axis } => ("on_axis", with_axis(names([Point(point)]), axis)),
        Constraint::Midpoint { point, segment } => {
            ("midpoint", names([Point(point), Segment(segment)]))
        }
        Constraint::AxisCollinear { segment, axis } => {
            ("on_axis", with_axis(names([Segment(segment)]), axis))
        }
        Constraint::AxisParallel { segment, axis } => (
            "parallel_to_axis",
            with_axis(names([Segment(segment)]), axis),
        ),
        Constraint::AxisPerpendicular { segment, axis } => (
            "perpendicular_to_axis",
            with_axis(names([Segment(segment)]), axis),
        ),
        Constraint::Fixed { element } => ("fixed", names([element])),
        Constraint::Symmetric(symmetry) => {
            let mut of = names([Point(symmetry.point), Point(symmetry.twin)]);
            of.push(axis(symmetry.axis));
            ("symmetric", of)
        }
        Constraint::SymmetricCircles(symmetry) => {
            let mut of = names([Circle(symmetry.circle), Circle(symmetry.twin)]);
            of.push(axis(symmetry.axis));
            ("symmetric", of)
        }
    }
}

pub(crate) fn target(target: DimensionTarget) -> (&'static str, Vec<String>) {
    use Element::{Arc, Circle, Point, Segment};
    match target {
        DimensionTarget::Length(segment) => ("length", names([Segment(segment)])),
        DimensionTarget::Distance { from, to } => ("distance", names([Point(from), Point(to)])),
        DimensionTarget::Angle { first, second, .. }
        | DimensionTarget::AngleBetween { first, second, .. } => {
            ("angle", names([Segment(first), Segment(second)]))
        }
        DimensionTarget::AxisAngle { segment, axis, .. } => {
            let mut of = names([Segment(segment)]);
            of.push(of_axis(axis));
            ("angle", of)
        }
        DimensionTarget::PointToSegment { point, segment } => {
            ("distance", names([Point(point), Segment(segment)]))
        }
        DimensionTarget::Projected { from, to, axis } => (
            "projected_distance",
            with_axis(names([Point(from), Point(to)]), axis),
        ),
        DimensionTarget::Radius(circle) => ("radius", names([Circle(circle)])),
        DimensionTarget::Diameter(circle) => ("diameter", names([Circle(circle)])),
        DimensionTarget::ArcRadius(arc) => ("radius", names([Arc(arc)])),
        DimensionTarget::ArcSweep(arc) => ("sweep", names([Arc(arc)])),
    }
}
