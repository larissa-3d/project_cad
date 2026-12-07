//! A curve and a trait brought alongside each other before a tangency lands,
//! and the radius the curve keeps while it does.

use glam::DVec2;

use super::Sketch;
use crate::constraints::Constraint;
use crate::corner_cut::CutCurve;
use crate::holding::Support;
use crate::laid_from::LaidFrom;
use crate::resizing::Curved;
use crate::sketch::{Element, PointId};

impl Sketch {
    /// A curve beside the end of a trait touches the trait's line, never the
    /// trait: holding the first clicked, nothing would bring the other along
    /// the trait, and the tangency could not land. The second one clicked is
    /// slid along the trait first, just far enough for the curve's centre to
    /// stand over it, or over the end held on the circle if one is (#1179) —
    /// that is part of coming to the first. When only the
    /// second is fixed or stands on the origin, the first is slid instead; a
    /// fillet, which cannot be slid, is then left to the solver (#1040).
    ///
    /// A line clicked after a fillet is brought the whole way, across too,
    /// until it grazes: the rule keeps no point where the two touch, and the
    /// solver left to close the gap would turn the line about its far end and
    /// carry the touch past it. A fillet clicked after the line is left to the
    /// solver: its corner and its sides belong to a shape a slide would break.
    ///
    /// A circle or an arc keeps its radius while it comes to brush the line —
    /// an arc's radius is no unknown the solver could hold: given a `leaning`,
    /// the one clicked second is brought across whole until the centre stands
    /// one radius from the line, on the side it stands on for a positive
    /// `leaning` and on the other for a negative one. A curve a trait ends on
    /// is not: moved alone, it would stretch what it is drawn with.
    pub(super) fn bring_alongside(&mut self, rule: Constraint, leaning: Option<f64>) -> bool {
        let (centre, curve, segment, from, grazing) = match rule {
            Constraint::Tangent {
                circle,
                segment,
                from,
                ..
            } => (
                self.centre_of(Curved::Circle(circle)),
                self.points_it_leans_on(Element::Circle(circle)),
                segment,
                from,
                None,
            ),
            Constraint::ArcTangent {
                arc, segment, from, ..
            } => (
                self.centre_of(Curved::Arc(arc)),
                self.points_it_leans_on(Element::Arc(arc)),
                segment,
                from,
                None,
            ),
            Constraint::EllipseTangent {
                ellipse,
                segment,
                from,
                ..
            } => (
                self.centre_of(Curved::Ellipse(ellipse)),
                self.points_it_leans_on(Element::Ellipse(ellipse)),
                segment,
                from,
                None,
            ),
            Constraint::CutTangent {
                cut,
                segment,
                from: from @ LaidFrom::Curve,
            } => {
                let Some(CutCurve::Arc(arc)) = self.drawn_cut(cut).map(|drawn| drawn.curve) else {
                    return false;
                };
                let radius = arc.centre.distance(arc.start);
                (arc.centre, Vec::new(), segment, from, Some(radius))
            }
            _ => return false,
        };
        let (start, end) = self.endpoints(segment);
        let span = end - start;
        let length_squared = span.length_squared();
        if length_squared < 1e-18 {
            return false;
        }
        let along = (centre - start).dot(span) / length_squared;
        let side = self.points_it_leans_on(Element::Segment(segment));
        let past = along
            - self
                .end_held_on(rule, &side)
                .unwrap_or(along.clamp(0.0, 1.0));
        let normal = span.perp() / length_squared.sqrt();
        let off = normal.dot(centre - start);
        let pinned = self.pinned_points();
        let fixed = |points: &[PointId]| {
            points
                .iter()
                .any(|point| pinned[point.0] || self.is_held(Element::Point(*point)))
        };
        let from = match (from, fixed(&side), fixed(&curve)) {
            (LaidFrom::Curve, true, false) => LaidFrom::Trait,
            (LaidFrom::Trait, false, true) => LaidFrom::Curve,
            _ => from,
        };
        let stuck = match from {
            LaidFrom::Trait => fixed(&curve) || self.ends_a_trait(&curve),
            _ => fixed(&side),
        };
        let brought = leaning
            .filter(|_| !stuck && side.iter().all(|point| !curve.contains(point)))
            .zip(self.tangent_radius(rule));
        let across = match (grazing, brought) {
            (Some(radius), _) => normal * (off - radius * off.signum()),
            (None, Some((leaning, radius))) => normal * (off - radius * leaning * off.signum()),
            (None, None) => DVec2::ZERO,
        };
        if past == 0.0 && brought.is_none() {
            return false;
        }
        let (moving, shift) = match from {
            LaidFrom::Trait => (curve, -span * past - across),
            LaidFrom::Curve => (side, span * past + across),
            LaidFrom::Nowhere | LaidFrom::Point => return false,
        };
        for point in moving {
            self.move_point(point, self.point(point) + shift);
        }
        brought.is_some()
    }

    /// How far along the trait its end held on the circle `rule` touches
    /// stands, if one is: the only place a tangency can brush it.
    fn end_held_on(&self, rule: Constraint, ends: &[PointId]) -> Option<f64> {
        let Constraint::Tangent { circle, .. } = rule else {
            return None;
        };
        ends.iter()
            .zip([0.0, 1.0])
            .find(|(end, _)| self.holds_on(**end).contains(&Support::Circle(circle)))
            .map(|(_, along)| along)
    }

    fn ends_a_trait(&self, points: &[PointId]) -> bool {
        self.live_segments()
            .any(|(_, line)| points.contains(&line.start) || points.contains(&line.end))
    }

    /// The radius a tangency keeps while it lands: none for one laid from
    /// nowhere, as the circle tool lays its own, which shares the gap with it.
    pub(super) fn kept_radius(&self, rule: Constraint) -> Option<f64> {
        rule.laid_from()?;
        self.tangent_radius(rule)
    }

    /// Whether the arc a tangency touches runs more than half way round: a
    /// landing that changes it has turned the arc over, its centre gone across
    /// the line between its ends.
    pub(super) fn arc_past_half(&self, rule: Constraint) -> Option<bool> {
        match rule {
            Constraint::ArcTangent { arc, .. } => Some(self.arc_sweep(arc) > std::f64::consts::PI),
            _ => None,
        }
    }

    fn tangent_radius(&self, rule: Constraint) -> Option<f64> {
        match rule {
            Constraint::Tangent { circle, .. } => Some(self.circle(circle).radius),
            Constraint::ArcTangent { arc, .. } => Some(self.arc_radius(arc)),
            _ => None,
        }
    }
}
