//! A value typed between free points: the one nearest the origin stays where
//! it is, and the rest of the drawing comes to it.

use glam::DVec2;

use super::{LengthOutcome, PointId, Sketch};
use crate::constraints::DimensionTarget;
use crate::precision::{SOLVED, USE};
use crate::sketch::{Element, SegmentId};

/// A value landed as a movement: the far points and where each goes, held
/// there, and the near one left where it is. No far point leaves the whole of
/// it to the solver.
struct Carry {
    near: PointId,
    far: Vec<(PointId, DVec2)>,
}

impl Sketch {
    /// The free point a value typed leaves where it is, for as long as it
    /// lands.
    pub(crate) fn staying_while_it_lands(&self) -> Vec<PointId> {
        self.held.stays.clone()
    }

    /// Settles a value that names no trait to hold, the point of it nearest
    /// the origin left where it is. Without it, the correction spreads over
    /// every free point: a trait alone moves both its ends by half, and a
    /// shape whose width is retyped changes a height nobody typed.
    ///
    /// The value is a movement before it is an equation: the far point is put
    /// where the value says, what hangs on it carried along, and the far point
    /// held there, so the solver has little or nothing left to mend — nothing
    /// to spread, and no height let drift with a width.
    /// When that leaves the drawing no way to hold, the far point is let go,
    /// then the near one, and whatever outranks them — the origin, a fixed
    /// point — decides, as it did before.
    pub(super) fn land_near(
        &mut self,
        target: Option<DimensionTarget>,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        if let Some(DimensionTarget::PointToSegment { point, segment }) = target {
            return self.land_square_to(point, segment, millimeters_per_unit);
        }
        self.land_from_the_nearest(target, millimeters_per_unit)
    }

    /// The same for a distance to a trait, which either the point or the whole
    /// trait may answer by going square to it (#1434): the one further from
    /// the origin goes; failing that the solver lands the value alone, where
    /// that leaves the other lying as it did; failing that the other goes; and
    /// failing all three, what the solver gave stands.
    fn land_square_to(
        &mut self,
        point: PointId,
        segment: SegmentId,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let target = DimensionTarget::PointToSegment { point, segment };
        let line = self.segments()[segment.0];
        let ends = [line.start, line.end];
        let point_stays = self.nearest_the_origin(&[point, line.start, line.end]) == Some(point);
        let carries = self.carries_square_to(point, segment, millimeters_per_unit);
        let [first, second] = match (carries, point_stays) {
            (Some([the_point, the_trait]), true) => [Some(the_trait), Some(the_point)],
            (Some([the_point, the_trait]), false) => [Some(the_point), Some(the_trait)],
            (None, _) => [None, None],
        };
        let goes = |sketch: &mut Self, carry: Option<Carry>| {
            carry.is_some_and(|carry| sketch.land_carried(&carry, true, millimeters_per_unit))
        };
        if goes(self, first) {
            return LengthOutcome::Exact;
        }
        let drawn = self.shapes_now();
        let outcome = self.land_from_the_nearest(Some(target), millimeters_per_unit);
        let near = USE * self.drawing_size();
        let across = (drawn.0[line.end.0] - drawn.0[line.start.0]).normalize_or_zero();
        let [start, end] = ends.map(|end| across.perp_dot(self.point(end) - drawn.0[end.0]));
        let lies_as_it_did = match point_stays {
            true => {
                self.point(point).distance(drawn.0[point.0]) < near && (start - end).abs() < near
            }
            false => start.abs() < near && end.abs() < near,
        };
        if outcome == LengthOutcome::Exact && lies_as_it_did {
            return outcome;
        }
        let landed = self.shapes_now();
        self.give_back(drawn);
        if goes(self, second) {
            return LengthOutcome::Exact;
        }
        self.give_back(landed);
        outcome
    }

    /// The two ways a distance to a trait may land square to it: the point
    /// goes, on the side it is drawn on, or both ends of the trait do. None
    /// for a point on the trait, which is on neither side of it.
    fn carries_square_to(
        &self,
        point: PointId,
        segment: SegmentId,
        millimeters_per_unit: f64,
    ) -> Option<[Carry; 2]> {
        let target = DimensionTarget::PointToSegment { point, segment };
        let line = self.segments()[segment.0];
        let ends = [line.start, line.end];
        let value = self.dimension_of(target)?.value / millimeters_per_unit.max(1e-9);
        let reach = self.point(point) - self.foot_on_segment(point, segment)?;
        if reach.length() < 1e-9 {
            return None;
        }
        let shift = reach.normalize() * value - reach;
        Some([
            Carry {
                near: self.nearest_the_origin(&ends)?,
                far: vec![(point, self.point(point) + shift)],
            },
            Carry {
                near: point,
                far: ends.map(|end| (end, self.point(end) - shift)).to_vec(),
            },
        ])
    }

    fn land_from_the_nearest(
        &mut self,
        target: Option<DimensionTarget>,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let Some((near, far)) =
            target.and_then(|target| self.nearest_of(target, millimeters_per_unit))
        else {
            return self.resolve_keeping_places(millimeters_per_unit);
        };
        let alone = Carry {
            near,
            far: Vec::new(),
        };
        let carried = far.map(|far| Carry {
            near,
            far: vec![far],
        });
        for carry in carried.iter().chain([&alone]) {
            if self.land_carried(carry, false, millimeters_per_unit) {
                return LengthOutcome::Exact;
            }
        }
        self.resolve_keeping_places(millimeters_per_unit)
    }

    /// Carries the far points and settles the drawing from there, or gives it
    /// back as it was. Where only a `clean` carry will do, it is given up as
    /// soon as it leaves the solver something to mend, or the drawing turned
    /// over somewhere.
    fn land_carried(&mut self, carry: &Carry, clean: bool, millimeters_per_unit: f64) -> bool {
        let held: Vec<PointId> = carry.far.iter().map(|(point, _)| *point).collect();
        let stays = self.points_that_stay();
        if clean && held.iter().any(|point| stays[point.0]) {
            return false;
        }
        let kept = self.shapes_now();
        let still: Vec<PointId> = held.iter().copied().chain([carry.near]).collect();
        // Read on the drawing as it was: a point held on a trait keeps its
        // place along the trait before the value, not after it (#446).
        let shares = self.shares(&still, millimeters_per_unit);
        if !carry.far.is_empty() {
            self.stretch_to_the_value(carry, millimeters_per_unit);
        }
        if !clean
            || (!self.is_turned_over_since(&kept.0)
                && self.leaves_nothing_to_mend(millimeters_per_unit))
        {
            self.held.stays = vec![carry.near];
            let landed = self.settle_held(held, Vec::new(), millimeters_per_unit);
            self.held.stays.clear();
            if landed {
                self.keep_shares(&shares, &still, &[], millimeters_per_unit);
                return true;
            }
        }
        self.give_back(kept);
        false
    }

    /// Whether a trait has been reversed since the points stood at `drawn`, or
    /// a point sent across the trait it is measured to.
    fn is_turned_over_since(&self, drawn: &[DVec2]) -> bool {
        let across = |points: &[DVec2], point: PointId, segment: SegmentId| {
            let line = self.segments()[segment.0];
            let start = points[line.start.0];
            (points[line.end.0] - start).perp_dot(points[point.0] - start) > 0.0
        };
        self.live_segments().any(|(_, line)| {
            let way = |points: &[DVec2]| points[line.end.0] - points[line.start.0];
            way(drawn).dot(way(self.points())) < 0.0
        }) || self.dimensions().iter().any(|dimension| {
            matches!(dimension.target, DimensionTarget::PointToSegment { point, segment }
                if across(drawn, point, segment) != across(self.points(), point, segment))
        })
    }

    /// Takes the far points where the value says, the shape they belong to
    /// stretched along the way they go: what lies level with `near` or behind
    /// it stays, what lies level with `far` or beyond it goes the whole way,
    /// and what lies between goes part of it. A far side goes with its corner,
    /// and a height stays a height. Another shape the value reaches travels
    /// whole.
    ///
    /// Where that stretch breaks something already decided — a side typed
    /// beside the one the value stretches — the far point goes alone instead,
    /// if that leaves the solver nothing to mend. Mending the stretch would
    /// move a corner nobody asked to move (#530).
    ///
    /// What stays for good does not move, and the solver takes it from there.
    fn stretch_to_the_value(&mut self, carry: &Carry, millimeters_per_unit: f64) {
        let (near, (far, to)) = (carry.near, carry.far[0]);
        let (from, shift) = (self.point(near), to - self.point(far));
        let reach = self.point(far) - from;
        let way = shift.try_normalize().unwrap_or(DVec2::ZERO);
        let way = way * way.dot(reach).signum();
        let span = reach.dot(way);
        if span < 1e-9 {
            self.move_all(&carry.far);
            return;
        }
        let groups = self.shapes_joined();
        let stays = self.points_that_stay();
        let apart =
            groups[near.0] != groups[far.0] && !self.hangs_on_what_stays(&groups, far, &stays);
        let drawn = self.shapes_now();
        for index in 0..self.points().len() {
            let point = PointId(index);
            if stays[index] || point == near || self.out_of_play(point) {
                continue;
            }
            let share = match groups[index] {
                group if apart && group == groups[far.0] => 1.0,
                group if !apart && group == groups[near.0] => {
                    ((self.point(point) - from).dot(way) / span).clamp(0.0, 1.0)
                }
                _ => continue,
            };
            self.place_point(point, self.point(point) + shift * share);
        }
        if apart || self.leaves_nothing_to_mend(millimeters_per_unit) {
            return;
        }

        let stretched = self.shapes_now();
        self.give_back(drawn);
        self.move_all(&carry.far);
        if !self.leaves_nothing_to_mend(millimeters_per_unit) {
            self.give_back(stretched);
        }
    }

    fn move_all(&mut self, points: &[(PointId, DVec2)]) {
        for (point, to) in points {
            self.move_point(*point, *to);
        }
    }

    /// Whether the shape of `point` holds a point that stays, or is drawn from
    /// one: such a shape cannot travel whole.
    fn hangs_on_what_stays(&self, groups: &[usize], point: PointId, stays: &[bool]) -> bool {
        let group = groups[point.0];
        (0..groups.len()).any(|index| stays[index] && groups[index] == group)
            || self.live_segments().any(|(_, segment)| {
                let ends = [segment.start.0, segment.end.0];
                ends.iter().any(|end| stays[*end]) && ends.iter().any(|end| groups[*end] == group)
            })
    }

    fn leaves_nothing_to_mend(&self, millimeters_per_unit: f64) -> bool {
        self.worst_error(millimeters_per_unit, self.drawing_size()) < SOLVED
    }

    /// Which shape each point belongs to, with what an arc or an ellipse
    /// stands on joined to where it hangs from: an arc off the end of a trait
    /// goes with that end. The origin joins none of them: a value retyped in
    /// one shape drawn from it stretches no other.
    fn shapes_joined(&self) -> Vec<usize> {
        let mut group = self.groups_joined(false);
        fn root(group: &mut [usize], mut point: usize) -> usize {
            while group[point] != point {
                group[point] = group[group[point]];
                point = group[point];
            }
            point
        }
        let curves: Vec<Element> = self
            .live_arcs()
            .map(|(id, _)| Element::Arc(id))
            .chain(self.live_ellipses().map(|(id, _)| Element::Ellipse(id)))
            .collect();
        for curve in curves {
            let points = self.points_it_leans_on(curve);
            for pair in points.windows(2) {
                let (a, b) = (root(&mut group, pair[0].0), root(&mut group, pair[1].0));
                group[a] = b;
            }
        }
        (0..group.len())
            .map(|point| root(&mut group, point))
            .collect()
    }

    /// The point of a value that stays while it lands — the one nearest the
    /// origin, or of two as near, the one drawn first — and where the value
    /// puts the other, when it names a way to go. None when a point of it
    /// already stays for good, which ranks above.
    fn nearest_of(
        &self,
        target: DimensionTarget,
        millimeters_per_unit: f64,
    ) -> Option<(PointId, Option<(PointId, DVec2)>)> {
        let (points, axis) = match target {
            DimensionTarget::Length(segment) => {
                let line = self.segments()[segment.0];
                (vec![line.start, line.end], None)
            }
            DimensionTarget::Distance { from, to } => (vec![from, to], None),
            DimensionTarget::Projected { from, to, axis } => (vec![from, to], Some(axis)),
            DimensionTarget::PointToSegment { point, segment } => {
                let line = self.segments()[segment.0];
                (vec![point, line.start, line.end], None)
            }
            _ => return None,
        };
        let stays = self.points_that_stay();
        if points.iter().any(|point| stays[point.0]) {
            return None;
        }
        let near = self.nearest_the_origin(&points)?;
        if points.len() != 2 {
            return Some((near, None));
        }
        let other = points.into_iter().find(|point| *point != near)?;
        let value = self.dimension_of(target)?.value / millimeters_per_unit.max(1e-9);
        let span = self.point(other) - self.point(near);
        let moved = match axis {
            None => self.point(near) + span.try_normalize()? * value,
            Some(axis) => {
                let along = span.dot(axis.direction());
                let way = if along < 0.0 { -1.0 } else { 1.0 };
                self.point(other) + axis.direction() * (way * value - along)
            }
        };
        Some((near, Some((other, moved))))
    }

    /// The point of `points` nearest the origin, or of two as near, the one
    /// drawn first: what stays while a value, or a rule turning a shape, lands.
    pub(super) fn nearest_the_origin(&self, points: &[PointId]) -> Option<PointId> {
        // Read to a millionth of a unit, so that two points drawn as far out
        // tie and the one drawn first stays.
        let origin = self.point(Sketch::ORIGIN);
        let far = |point: &PointId| (self.point(*point).distance(origin) * 1e6).round() as i64;
        points
            .iter()
            .copied()
            .filter(|point| !self.out_of_play(*point))
            .min_by_key(|point| (far(point), point.0))
    }
}

#[cfg(test)]
mod tests;
