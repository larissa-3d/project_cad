//! A value typed between free points: the one nearest the origin stays where
//! it is, and the rest of the drawing comes to it.

use glam::DVec2;

use super::{LengthOutcome, PointId, Sketch};
use crate::constraints::DimensionTarget;
use crate::precision::SOLVED;
use crate::sketch::{Element, SegmentId};

/// A way a value may land as a movement: `far` taken by `shift`, `near` left
/// where it is. No `far` leaves the whole movement to the solver.
struct Carry {
    near: PointId,
    far: Vec<PointId>,
    shift: DVec2,
    /// Whether it is given up as soon as it leaves the solver something to
    /// mend, or a point across the trait it is measured to.
    only_clean: bool,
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
        let kept = self.shapes_now();
        for carry in target
            .and_then(|target| self.ways_to_land(target, millimeters_per_unit))
            .unwrap_or_default()
        {
            let still: Vec<PointId> = carry.far.iter().copied().chain([carry.near]).collect();
            // Read on the drawing as it was: a point held on a trait keeps its
            // place along the trait before the value, not after it (#446).
            let shares = self.shares(&still, millimeters_per_unit);
            if !carry.far.is_empty() {
                let sides = self.sides_measured_from();
                self.stretch_to_the_value(&carry, millimeters_per_unit);
                if carry.only_clean
                    && (self.sides_measured_from() != sides
                        || !self.leaves_nothing_to_mend(millimeters_per_unit))
                {
                    self.give_back(kept.clone());
                    continue;
                }
            }
            self.held.stays = vec![carry.near];
            let landed = self.settle_held(carry.far, Vec::new(), millimeters_per_unit);
            self.held.stays.clear();
            if landed {
                self.keep_shares(&shares, &still, &[], millimeters_per_unit);
                return LengthOutcome::Exact;
            }
            self.give_back(kept.clone());
        }
        self.resolve_keeping_places(millimeters_per_unit)
    }

    /// Which side of its trait each point measured to one stands on.
    fn sides_measured_from(&self) -> Vec<bool> {
        self.dimensions()
            .iter()
            .filter_map(|dimension| match dimension.target {
                DimensionTarget::PointToSegment { point, segment } => {
                    let (start, end) = self.endpoints(segment);
                    Some((end - start).perp_dot(self.point(point) - start) > 0.0)
                }
                _ => None,
            })
            .collect()
    }

    /// Takes `far` by `shift`, the shape it belongs to stretched along the way it
    /// goes: what lies level with `near` or behind it stays, what lies level
    /// with `far` or beyond it goes the whole way, and what lies between goes
    /// part of it. A far side goes with its corner, and a height stays a
    /// height. Another shape the value reaches travels whole.
    ///
    /// Where that stretch breaks something already decided — a side typed
    /// beside the one the value stretches — the far point goes alone instead,
    /// if that leaves the solver nothing to mend. Mending the stretch would
    /// move a corner nobody asked to move (#530).
    ///
    /// What stays for good does not move, and the solver takes it from there.
    fn stretch_to_the_value(&mut self, carry: &Carry, millimeters_per_unit: f64) {
        let (near, far, shift) = (carry.near, carry.far[0], carry.shift);
        let from = self.point(near);
        let reach = self.point(far) - from;
        let way = shift.try_normalize().unwrap_or(DVec2::ZERO);
        let way = way * way.dot(reach).signum();
        let span = reach.dot(way);
        if span < 1e-9 {
            self.move_all(&carry.far, shift);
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
        self.move_all(&carry.far, shift);
        if !self.leaves_nothing_to_mend(millimeters_per_unit) {
            self.give_back(stretched);
        }
    }

    fn move_all(&mut self, points: &[PointId], shift: DVec2) {
        for point in points {
            self.move_point(*point, self.point(*point) + shift);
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

    /// The ways a value may land, in the order they are tried. What stays is
    /// the point of it nearest the origin, or of two as near, the one drawn
    /// first. None when a point of it already stays for good, which ranks
    /// above.
    fn ways_to_land(
        &self,
        target: DimensionTarget,
        millimeters_per_unit: f64,
    ) -> Option<Vec<Carry>> {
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
        let value = self.dimension_of(target)?.value / millimeters_per_unit.max(1e-9);
        let stays = self.points_that_stay();
        let near = self.nearest_the_origin(&points)?;
        let left_to_the_solver = (!points.iter().any(|point| stays[point.0])).then(|| Carry {
            near,
            far: Vec::new(),
            shift: DVec2::ZERO,
            only_clean: false,
        });
        if let DimensionTarget::PointToSegment { point, segment } = target {
            let mut carries = self.carries_square_to(point, segment, value, &stays)?;
            if near == point {
                carries.reverse();
            }
            carries.retain(|carry| !carry.far.iter().any(|point| stays[point.0]));
            carries.extend(left_to_the_solver);
            return Some(carries);
        }
        let left_to_the_solver = left_to_the_solver?;
        let other = points.into_iter().find(|point| *point != near)?;
        let span = self.point(other) - self.point(near);
        let shift = match axis {
            None => span.try_normalize()? * value - span,
            Some(axis) => {
                let along = span.dot(axis.direction());
                let way = if along < 0.0 { -1.0 } else { 1.0 };
                axis.direction() * (way * value - along)
            }
        };
        let carry = Carry {
            near,
            far: vec![other],
            shift,
            only_clean: false,
        };
        Some(vec![carry, left_to_the_solver])
    }

    /// The two ways a distance to a trait may land square to it: the point
    /// goes, on the side it is drawn on, or the trait does (#1434). A shape
    /// hung on what stays is not taken by a point of it: that would turn it.
    fn carries_square_to(
        &self,
        point: PointId,
        segment: SegmentId,
        value: f64,
        stays: &[bool],
    ) -> Option<Vec<Carry>> {
        let line = self.segments()[segment.0];
        let ends = vec![line.start, line.end];
        let reach = self.point(point) - self.foot_on_segment(point, segment)?;
        // A point on the trait is on neither side of it: the solver chooses.
        if reach.length() < 1e-9 {
            return Some(Vec::new());
        }
        let shift = reach.normalize() * value - reach;
        let groups = self.shapes_joined();
        let turns = |far: PointId| {
            groups[point.0] != groups[line.start.0] && self.hangs_on_what_stays(&groups, far, stays)
        };
        let the_point_goes = (!turns(point)).then_some(Carry {
            near: self.nearest_the_origin(&ends)?,
            far: vec![point],
            shift,
            only_clean: true,
        });
        let the_trait_goes = (!turns(line.start)).then_some(Carry {
            near: point,
            far: ends,
            shift: -shift,
            only_clean: true,
        });
        Some(the_point_goes.into_iter().chain(the_trait_goes).collect())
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
