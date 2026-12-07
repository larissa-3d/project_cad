//! A rule laid, or an angle typed, between two things: the one clicked first
//! stays where it is, and the second comes to it.

use super::turned_whole::Turned;
use super::{Kept, Landing, LengthOutcome, Sketch};
use crate::constraints::{Constraint, DimensionTarget};
use crate::sketch::{Element, PointId};

impl Sketch {
    /// Lays a rule down and settles the drawing into it, the thing it was laid
    /// from held where it is. A tangency keeps the curve's size whichever was
    /// clicked first: the trait or the centre moves instead, and the rule is
    /// refused when neither can (#1160). One the trait cannot stay for lands
    /// as if the curve had been clicked first, and is kept as it was clicked.
    /// An arc's size is held by the solver only when neither way lands
    /// without (#1167): held from the first pass, it bent #1160's slots out of
    /// shape where they were to be refused and land the other way round.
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
        let past_half = drawn.arc_past_half(rule);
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
                .is_none_or(|(was, now)| (was - now).abs() < scale * crate::precision::SOLVED)
                && self.arc_past_half(rule) == past_half;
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
