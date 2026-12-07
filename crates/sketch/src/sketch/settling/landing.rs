//! A rule laid, or an angle typed, between two things: the one clicked first
//! stays where it is, and the second comes to it.

use glam::DVec2;

use super::turned_whole::Turned;
use super::{Kept, Landing, LengthOutcome, Sketch};
use crate::constraints::{Constraint, DimensionTarget};
use crate::corner_cut::CutCurve;
use crate::laid_from::LaidFrom;
use crate::resizing::Curved;
use crate::sketch::{Element, PointId};

impl Sketch {
    /// Lays a rule down and settles the drawing into it, the thing it was laid
    /// from held where it is. A tangency keeps the curve's size whichever was
    /// clicked first: the trait or the centre moves instead, and the rule is
    /// refused when neither can (#1160). One the trait cannot stay for lands
    /// as if the curve had been clicked first, and is kept as it was clicked.
    /// An arc's size is held by the solver only when neither way lands
    /// without (#1167).
    pub fn lay_rule(&mut self, rule: Constraint, millimeters_per_unit: f64) -> LengthOutcome {
        if self.on_its_own_centre(rule, |a, b| a == b) {
            return LengthOutcome::BestEffort;
        }
        self.hold_the_size(rule);
        let drawn = self.clone();
        let mut landed = self.lay_rule_either_way(rule, millimeters_per_unit);
        if landed == LengthOutcome::BestEffort {
            let refused = std::mem::replace(self, drawn);
            if self.hold_the_arc_size(rule) {
                landed = self.lay_rule_either_way(rule, millimeters_per_unit);
            }
            if landed == LengthOutcome::BestEffort {
                *self = refused;
            }
        }
        self.let_go_of_the_sizes();
        landed
    }

    fn lay_rule_either_way(
        &mut self,
        rule: Constraint,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let drawn = self.clone();
        let landed = self.lay_rule_sized(rule, rule, millimeters_per_unit);
        let Some(curve_first) = rule.laid_from_the_curve() else {
            return landed;
        };
        if landed != LengthOutcome::BestEffort {
            return landed;
        }
        let refused = std::mem::replace(self, drawn);
        let landed = self.lay_rule_sized(rule, curve_first, millimeters_per_unit);
        if landed == LengthOutcome::BestEffort {
            *self = refused;
        }
        landed
    }

    /// Lays `rule`, landing it as `landing` says — the same rule, or the same
    /// clicked the other way round.
    fn lay_rule_sized(
        &mut self,
        rule: Constraint,
        landing: Constraint,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let drawn = self.clone();
        let size = drawn.kept_radius(rule);
        let scale = drawn.drawing_size();
        let mut refused = None;
        for leaning in [None, Some(1.0), Some(-1.0)] {
            let (landed, pushed) =
                self.lay_rule_leaning(rule, landing, leaning, millimeters_per_unit);
            if leaning.is_some() && !pushed {
                break;
            }
            let kept = size
                .zip(self.kept_radius(rule))
                .is_none_or(|(was, now)| (was - now).abs() < scale * crate::precision::SOLVED);
            if landed != LengthOutcome::BestEffort && kept {
                return landed;
            }
            let tried = std::mem::replace(self, drawn.clone());
            refused.get_or_insert(tried);
        }
        if let Some(refused) = refused {
            *self = refused;
        }
        LengthOutcome::BestEffort
    }

    /// The same, the thing clicked second brought across to brush the other
    /// towards `leaning`, if given; and whether it was.
    fn lay_rule_leaning(
        &mut self,
        rule: Constraint,
        landing: Constraint,
        leaning: Option<f64>,
        millimeters_per_unit: f64,
    ) -> (LengthOutcome, bool) {
        let scale = self.drawing_size();
        let small_already = crate::precision::collapsed_reaches(self, scale);
        let mut brought = false;
        if !self.carries(rule) && self.holds_up(rule) {
            brought = self.bring_alongside(landing, leaning);
            self.turn_onto_the_axis(landing);
        }
        self.add_constraint(rule);
        let from = landing.laid_from();
        let landed = match self.meet_in_order(landing, millimeters_per_unit) {
            Some(landed) => landed,
            None if self.kept_radius(landing).is_some() => {
                self.land_held(from, Landing::Rule(landing), millimeters_per_unit)
            }
            None => self.land(from, Landing::Rule(landing), millimeters_per_unit),
        };
        // A rule may place a point before any solve, onto a curve's own centre.
        match crate::precision::has_shrunk_a_curve(&small_already, self, scale) {
            true => (LengthOutcome::BestEffort, brought),
            false => (landed, brought),
        }
    }

    /// Every point held on two things or more.
    pub(super) fn held_twice(&self) -> Vec<PointId> {
        self.live_points()
            .map(|(point, _)| point)
            .filter(|point| self.holds_on(*point).len() > 1)
            .collect()
    }

    /// Whether a point held on two things gives on both while a rule lands.
    pub(crate) fn is_loosened(&self, point: PointId) -> bool {
        self.held.loosened.contains(&point)
    }

    /// A curve beside the end of a trait touches the trait's line, never the
    /// trait: holding the first clicked, nothing would bring the other along
    /// the trait, and the tangency could not land. The second one clicked is
    /// slid along the trait first, just far enough for the curve's centre to
    /// stand over it — that is part of coming to the first. When only the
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
    fn bring_alongside(&mut self, rule: Constraint, leaning: Option<f64>) -> bool {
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
        let past = along - along.clamp(0.0, 1.0);
        let normal = span.perp() / length_squared.sqrt();
        let off = normal.dot(centre - start);
        let side = self.points_it_leans_on(Element::Segment(segment));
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

    fn ends_a_trait(&self, points: &[PointId]) -> bool {
        self.live_segments()
            .any(|(_, line)| points.contains(&line.start) || points.contains(&line.end))
    }

    /// The radius a tangency keeps while it lands: none for one laid from
    /// nowhere, as the circle tool lays its own, which shares the gap with it.
    fn kept_radius(&self, rule: Constraint) -> Option<f64> {
        rule.laid_from()?;
        self.tangent_radius(rule)
    }

    fn tangent_radius(&self, rule: Constraint) -> Option<f64> {
        match rule {
            Constraint::Tangent { circle, .. } => Some(self.circle(circle).radius),
            Constraint::ArcTangent { arc, .. } => Some(self.arc_radius(arc)),
            _ => None,
        }
    }

    /// Settles the drawing into a value just typed, the trait an angle was
    /// typed from held where it is — as it is each time the value is typed
    /// again, whichever way round it was clicked the second time.
    pub fn land_value(
        &mut self,
        target: DimensionTarget,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let from = self
            .dimensions()
            .iter()
            .find(|dimension| dimension.target.is_the_same_as(target))
            .and_then(|dimension| dimension.target.laid_from());
        self.land(from, Landing::Value(target), millimeters_per_unit)
    }

    /// Held only while it lands: once settled, the two are as free as the rule
    /// leaves them, and a value typed later on either reaches the other through
    /// it. Where holding it leaves the rule no way to hold — the thing clicked
    /// second is fixed, or outranks the clicks some other way — the drawing is
    /// put back and settles as if nothing had been clicked first.
    ///
    /// A direction is not left to the solver: the shape of the thing clicked
    /// second — or of a trait an angle is typed against an axis — is turned
    /// whole to it first, and the solver mends only what is left (#532).
    ///
    /// Fixed points outrank the clicks, and give only when neither way lands.
    pub(in crate::sketch) fn land(
        &mut self,
        from: Option<Element>,
        landing: Landing,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        self.landing_or_giving(millimeters_per_unit, |sketch| {
            sketch.land_held(from, landing, millimeters_per_unit)
        })
    }

    /// Lands with the thing clicked first held where it is: its own points,
    /// or for a fillet, which is no element, what it is worked out from — its
    /// corner, the far end of each side, and what a curve side is drawn
    /// about: an arc's centre, an ellipse's centre and the ends of its axes.
    pub(in crate::sketch) fn land_held(
        &mut self,
        from: Option<Element>,
        landing: Landing,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let from_a_cut = match landing {
            Landing::Rule(rule) => rule.laid_from_a_cut(),
            Landing::Value(_) | Landing::Nothing => None,
        };
        let held = match (from, from_a_cut) {
            (Some(from), _) => self.points_it_leans_on(from),
            (None, Some(cut)) => self.cut_stands_on(cut),
            (None, None) => {
                if let Some(landed) = self.land_turned(landing, millimeters_per_unit) {
                    return landed;
                }
                return self.land_near(landing.target(), millimeters_per_unit);
            }
        };
        let ways_up = self.ways_up_kept();
        let square: Vec<Kept> = ways_up
            .iter()
            .filter_map(|(start, end)| Kept::direction(self, *start, *end, None))
            .collect();
        let square_ends: Vec<PointId> = ways_up
            .iter()
            .flat_map(|(start, end)| [*start, *end])
            .collect();
        let tries = [
            (held.clone(), square.clone(), square_ends),
            (Vec::new(), square, Vec::new()),
            (held, Vec::new(), Vec::new()),
        ];
        for (held, lines, square_ends) in tries
            .into_iter()
            .filter(|(held, lines, _)| !held.is_empty() || !lines.is_empty())
        {
            let turns: &[Turned] = match held.is_empty() {
                true => &[Turned::Not],
                false => &Turned::IN_ORDER,
            };
            for how in turns {
                let kept = self.shapes_now();
                let Some(stays) = self.turned(landing, *how, &square_ends) else {
                    continue;
                };
                self.held.stays = stays;
                let shares = self.shares(&held, millimeters_per_unit);
                let sizes = self.held.sizes.len();
                if let Some(Element::Circle(circle)) = from {
                    self.held.sizes.push(circle);
                }
                let landed = self.settle_held(held.clone(), lines.clone(), millimeters_per_unit);
                self.held.sizes.truncate(sizes);
                self.held.stays.clear();
                if landed {
                    self.keep_shares(&shares, &held, &[], millimeters_per_unit);
                    return LengthOutcome::Exact;
                }
                self.give_back(kept);
            }
        }
        self.resolve_keeping_places(millimeters_per_unit)
    }

    /// The direction of a trait along an axis in the shape drawn from the
    /// origin, kept while a rule lands: that shape keeps lying along the
    /// origin's axes, and only the hand turns it off them (#471). Tried before
    /// the clicks are, and given up when the rule cannot hold without turning
    /// it — an angle typed against an axis still does. A shape drawn away from
    /// the origin is left to the clicks (#451).
    fn ways_up_kept(&self) -> Vec<(PointId, PointId)> {
        let groups = self.point_groups();
        self.traits_lying_square(&groups)
            .into_iter()
            .filter(|(owner, _)| *owner == groups[Sketch::ORIGIN.0])
            .map(|(_, ends)| ends)
            .collect()
    }
}
