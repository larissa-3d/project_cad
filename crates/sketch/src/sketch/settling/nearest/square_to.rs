//! A distance from a point to a trait, landed by one of the two going square
//! to the other.

use glam::DVec2;

use super::Carry;
use crate::constraints::DimensionTarget;
use crate::equation::Equation;
use crate::length::LengthOutcome;
use crate::precision::USE;
use crate::sketch::{Circle, PointId, SegmentId, Sketch};

type Shapes = (Vec<DVec2>, Vec<Circle>);

impl Sketch {
    /// Settles a distance to a trait, which either the point or the whole
    /// trait may answer by going square to it (#1434). The one with the point
    /// nearest the origin stays, unless only the other stays for good. In order:
    ///
    /// - the other goes, if that is clean;
    /// - where the solver alone leaves on its line what stays, the better of
    ///   its landing and of the other going with the rest, the one that turns
    ///   least, then changes the fewest sizes (#1439);
    /// - the solver lands it with both ends of a trait that stays held, if
    ///   that is better than alone;
    /// - what was to stay goes, if that is clean;
    /// - the other goes with the rest, if that is better than the solver alone,
    ///   or what the solver gave alone stands.
    ///
    /// The other goes with the rest when all that is tied to it goes too, if
    /// that is clean, or else with the solver mending what it leaves.
    pub(super) fn land_square_to(
        &mut self,
        point: PointId,
        segment: SegmentId,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let target = DimensionTarget::PointToSegment { point, segment };
        let Some([the_point, the_trait]) =
            self.carries_square_to(point, segment, millimeters_per_unit)
        else {
            return self.land_from_the_nearest(Some(target), millimeters_per_unit);
        };
        let line = self.segments()[segment.0];
        let ends = vec![line.start, line.end];
        let point_stays = self.point_stays(point, &ends, millimeters_per_unit);
        let (first, second, stay) = match point_stays {
            true => (the_trait, the_point, vec![point]),
            false => (the_point, the_trait, ends),
        };
        if self.land_carried(&first, true, millimeters_per_unit) {
            return LengthOutcome::Exact;
        }

        let drawn = self.shapes_now();
        let near = USE * self.drawing_size();
        let stands = |sketch: &Self| {
            (stay.iter()).all(|point| sketch.point(*point).distance(drawn.0[point.0]) < near)
        };
        let outcome = self.land_from_the_nearest(Some(target), millimeters_per_unit);
        let taken = outcome == LengthOutcome::Exact;
        let alone = self.shapes_now();
        let across = (drawn.0[line.end.0] - drawn.0[line.start.0]).normalize_or_zero();
        let [start, end] =
            [line.start, line.end].map(|end| across.perp_dot(self.point(end) - drawn.0[end.0]));
        let left_on_its_line = taken
            && (start - end).abs() < near
            && match point_stays {
                true => stands(self),
                false => start.abs() < near && end.abs() < near,
            };
        let stood = stands(self);
        self.give_back(drawn.clone());

        let in_place = |sketch: &Self| stands(sketch) && !sketch.is_turned_over_since(&drawn.0);
        // What the solver refuses alone, it bends a drawing to take once a part
        // of it is moved: only a clean carry takes that.
        let mended = taken.then_some(&first);
        let goes_with_the_rest = |sketch: &mut Self| {
            let tied = sketch.with_what_is_tied(&first, &stay, millimeters_per_unit);
            for (carry, clean) in [(tied.as_ref(), true), (mended, false)] {
                if carry
                    .is_some_and(|carry| sketch.land_carried(carry, clean, millimeters_per_unit))
                    && in_place(sketch)
                {
                    return true;
                }
                sketch.give_back(drawn.clone());
            }
            false
        };
        let beats_the_solver =
            |sketch: &Self| !taken || sketch.disturbs_less(&drawn, &sketch.shapes_now(), &alone);
        if left_on_its_line {
            if !goes_with_the_rest(self) || stood && !beats_the_solver(self) {
                self.give_back(alone);
            }
            return outcome;
        }
        if taken && !point_stays {
            self.held.stays = stay.clone();
            let landed = self.settle_held(Vec::new(), Vec::new(), millimeters_per_unit);
            self.held.stays.clear();
            if landed && in_place(self) && beats_the_solver(self) {
                return LengthOutcome::Exact;
            }
            self.give_back(drawn.clone());
        }
        if self.land_carried(&second, true, millimeters_per_unit)
            || goes_with_the_rest(self) && beats_the_solver(self)
        {
            return LengthOutcome::Exact;
        }
        self.give_back(alone);
        outcome
    }

    /// Whether the point of a distance to a trait is what stays, rather than
    /// the trait.
    fn point_stays(&self, point: PointId, ends: &[PointId], millimeters_per_unit: f64) -> bool {
        let stays = self.points_that_stay();
        let trait_is_held = ends.iter().any(|end| stays[end.0]);
        // A value that holds already asks nothing to go.
        if stays[point.0] != trait_is_held && !self.leaves_nothing_to_mend(millimeters_per_unit) {
            return stays[point.0];
        }
        self.nearest_the_origin(&[&[point], ends].concat()) == Some(point)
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
                alone: false,
            },
            Carry {
                near: point,
                far: ends.map(|end| (end, self.point(end) - shift)).to_vec(),
                alone: false,
            },
        ])
    }

    /// The same carry with all that has to go by as much for the rules and the
    /// values to hold: a side with a typed distance to the point that goes, a
    /// circle resting on the side that does (#1439). A rule one more point
    /// answers takes that one, and another all of its points; a shape hung on
    /// nothing goes whole. None where there is nothing to add.
    fn with_what_is_tied(
        &self,
        carry: &Carry,
        stay: &[PointId],
        millimeters_per_unit: f64,
    ) -> Option<Carry> {
        let shift = carry.far[0].1 - self.point(carry.far[0].0);
        let stays = self.points_that_stay();
        let groups = self.shapes_joined();
        let bound = |point: PointId| {
            let group = groups[point.0];
            stay.iter()
                .chain(carry.far.iter().map(|(far, _)| far))
                .any(|other| groups[other.0] == group)
                || self.hangs_on_what_stays(&groups, point, &stays)
        };
        let rows = self.equations(millimeters_per_unit);
        let by = |row: &Equation, point: PointId| {
            DVec2::new(row.gradient[point.0 * 2], row.gradient[point.0 * 2 + 1]).dot(shift)
        };
        let slack = USE * shift.length();
        let mut goes: Vec<PointId> = carry.far.iter().map(|(point, _)| *point).collect();
        while let Some((row, off)) = rows.iter().find_map(|row| {
            let off = row.error + goes.iter().map(|point| by(row, *point)).sum::<f64>();
            (off.abs() > slack).then_some((row, off))
        }) {
            let free: Vec<PointId> = (0..self.points().len())
                .map(PointId)
                .filter(|point| !goes.contains(point) && !stay.contains(point))
                .filter(|point| !stays[point.0] && by(row, *point) != 0.0)
                .collect();
            let answers = free
                .iter()
                .find(|point| (off + by(row, **point)).abs() <= slack);
            let added = answers.map_or(free.clone(), |point| vec![*point]);
            if added.is_empty() {
                return None;
            }
            for point in added {
                match bound(point) {
                    true => goes.push(point),
                    false => goes.extend(
                        (0..groups.len())
                            .filter(|other| groups[*other] == groups[point.0])
                            .map(PointId),
                    ),
                }
            }
        }
        (goes.len() > carry.far.len()).then(|| Carry {
            near: carry.near,
            far: (goes.into_iter())
                .map(|point| (point, self.point(point) + shift))
                .collect(),
            alone: true,
        })
    }

    /// Whether `one` turns the traits drawn less than `other` does or, as
    /// much, changes less the length of the traits and the size of the curves.
    fn disturbs_less(&self, drawn: &Shapes, one: &Shapes, other: &Shapes) -> bool {
        let lines = self.live_segments().map(|(_, line)| (line.start, line.end));
        let radii = self.live_arcs().map(|(_, arc)| (arc.center, arc.start));
        let (lines, radii): (Vec<_>, Vec<_>) = (lines.collect(), radii.collect());
        let [one, other] = [one, other].map(|landed| {
            let ways = |(from, to): &(PointId, PointId)| {
                [drawn, landed].map(|shapes| shapes.0[to.0] - shapes.0[from.0])
            };
            let turned = lines.iter().map(ways);
            let turned: f64 = turned.map(|[was, is]| was.angle_to(is).abs()).sum();
            let sized = lines.iter().chain(&radii).map(ways);
            let sized: f64 = sized
                .map(|[was, is]| (was.length() - is.length()).abs())
                .sum();
            let circles = drawn.1.iter().zip(&landed.1);
            let circles: f64 = circles
                .map(|(was, is)| (was.radius - is.radius).abs())
                .sum();
            (turned, sized + circles)
        });
        match (one.0 - other.0).abs() < USE {
            true => one.1 < other.1 - USE * self.drawing_size(),
            false => one.0 < other.0,
        }
    }

    /// Whether a trait has been reversed since the points stood at `drawn`, or
    /// a point sent to the other side of what its distance is measured from.
    pub(super) fn is_turned_over_since(&self, drawn: &[DVec2]) -> bool {
        let across = |points: &[DVec2], point: PointId, segment: SegmentId| {
            let line = self.segments()[segment.0];
            let start = points[line.start.0];
            (points[line.end.0] - start).perp_dot(points[point.0] - start) > 0.0
        };
        self.live_segments().any(|(_, line)| {
            let way = |points: &[DVec2]| points[line.end.0] - points[line.start.0];
            way(drawn).dot(way(self.points())) < 0.0
        }) || (self.dimensions().iter()).any(|dimension| match dimension.target {
            DimensionTarget::PointToSegment { point, segment } => {
                across(drawn, point, segment) != across(self.points(), point, segment)
            }
            DimensionTarget::Projected { from, to, axis } => {
                let along =
                    |points: &[DVec2]| (points[to.0] - points[from.0]).dot(axis.direction());
                along(drawn) * along(self.points()) < 0.0
            }
            _ => false,
        })
    }
}
