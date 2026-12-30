//! An outline held tangent, set truly tangent once an operation has settled.
//!
//! An arc brushes a line when its centre stands one radius away. Where the
//! arc's end is also the line's, that is a double root: a gap `g` left by the
//! stop line leaves an angle of `√(2g/r)`, thousands of times coarser, and no
//! finer stop reaches what the matter needs to round the edge. Said the other
//! way — the shared end stands square under the centre — the same tangency is
//! a single root, and a few Newton steps close it.
//!
//! It is a pass of its own rather than the solver's row: put in every solve,
//! that row lands other drawings elsewhere (#1407).

use crate::constraints::Constraint;
use crate::equation::{Equation, Row};
use crate::precision::SOLVED;
use crate::sketch::{PointId, SegmentId, Sketch};

/// The sine off tangent under which a shared end is left alone: a hundredth of
/// what the matter reads as smooth.
const SQUARE: f64 = 1e-10;

/// Each step squares what is left, and the worst angle a settled drawing keeps
/// is gone in three.
const STEPS: usize = 4;

/// The furthest a point may be moved, as a share of the drawing's size: how far
/// along its line the stop line lets the end of an arc as large as the drawing
/// stand, `√(2 · SOLVED)`. A correction asking for more is closing something
/// else than what the stop line left.
const FURTHEST: f64 = 4.5e-5;

/// An arc's end that is also the end of the line it is held tangent to.
struct SharedEnd {
    /// The entry of the system the tangency is.
    row: usize,
    end: PointId,
    centre: PointId,
    segment: SegmentId,
}

/// What a pass reads the system with, the same from its start to its end.
struct Reading {
    millimeters_per_unit: f64,
    scale: f64,
    pinned: Vec<bool>,
    pulled: Vec<bool>,
}

impl Sketch {
    /// Sets each end an arc shares with a line it is held tangent to square
    /// under the arc's centre. A drawing whose ends all are is not touched, nor
    /// is what nothing ties to one that is not; and a figure is left as it
    /// stood when squaring it would break a rule or a value, or move a point
    /// further than the solve can have left it.
    pub fn square_tangent_ends(&mut self, millimeters_per_unit: f64) {
        let ends = self.shared_ends();
        let scale = self.drawing_size();
        let off: Vec<&SharedEnd> = ends
            .iter()
            .filter(|end| self.off_square(end) > SQUARE)
            .filter(|end| self.gap(end) <= scale * FURTHEST)
            .collect();
        if off.is_empty() {
            return;
        }
        let pinned = self.pinned_points();
        let reading = Reading {
            pulled: self.pulled_elsewhere(millimeters_per_unit, scale, &pinned),
            millimeters_per_unit,
            scale,
            pinned,
        };
        let tied = self.tied_rows(&ends, &reading);
        let mut done: Vec<usize> = Vec::new();
        for end in off {
            let figure = tied[end.row];
            if done.contains(&figure) {
                continue;
            }
            done.push(figure);
            let rows: Vec<usize> = (0..tied.len()).filter(|row| tied[*row] == figure).collect();
            let ends: Vec<&SharedEnd> = ends.iter().filter(|e| tied[e.row] == figure).collect();
            self.square_figure(&rows, &ends, &reading);
        }
    }

    fn square_figure(&mut self, rows: &[usize], ends: &[&SharedEnd], reading: &Reading) {
        let before = self.places();
        let (was, flipped) = (self.errors(reading), self.has_a_flipped_tangent());
        let worst = |sketch: &Self| {
            let off = ends.iter().map(|end| sketch.off_square(end));
            off.fold(0.0, f64::max)
        };
        let started = worst(self);
        for _ in 0..STEPS {
            let mut equations = Vec::new();
            for row in rows {
                let written = equations.len();
                self.squared_row(*row, ends, reading, &mut equations);
                let held_alone = self.held_alone(*row, &reading.pinned, &reading.pulled);
                if let Some(point) = held_alone {
                    for equation in &mut equations[written..] {
                        equation.hold_to(point);
                    }
                }
            }
            if !self.stepped_along(&equations, reading.scale) || worst(self) <= SQUARE {
                break;
            }
        }
        let furthest = (before.0.iter().zip(self.points()))
            .map(|(was, is)| was.distance(*is))
            .fold(0.0, f64::max);
        let holds =
            (self.errors(reading).iter().zip(&was)).all(|(is, was)| *is < SOLVED || is <= was);
        let kept = worst(self) < started
            && furthest <= reading.scale * FURTHEST
            && holds
            && (flipped || !self.has_a_flipped_tangent());
        if !kept {
            self.restore(&before);
        }
    }

    fn shared_ends(&self) -> Vec<SharedEnd> {
        (0..self.equation_count())
            .filter_map(|row| {
                let Row::Rule(at) = self.row(row) else {
                    return None;
                };
                let Constraint::ArcTangent { arc, segment, .. } = self.constraints()[at] else {
                    return None;
                };
                let (arc, line) = (self.arcs().get(arc.0)?, self.segments().get(segment.0)?);
                let end = [arc.start, arc.end]
                    .into_iter()
                    .find(|end| *end == line.start || *end == line.end)?;
                Some(SharedEnd {
                    row,
                    end,
                    centre: arc.center,
                    segment,
                })
            })
            .collect()
    }

    /// How far along its line a shared end stands from the foot of the centre.
    fn gap(&self, end: &SharedEnd) -> f64 {
        self.foot_equation(end.end, end.centre, end.segment)
            .map_or(0.0, |foot| foot.error.abs())
    }

    /// The same as the sine of the angle between the arc and its line.
    fn off_square(&self, end: &SharedEnd) -> f64 {
        let radius = self.point(end.end).distance(self.point(end.centre));
        match radius > 1e-9 {
            true => self.gap(end) / radius,
            false => 0.0,
        }
    }

    /// One entry of the system, a tangency at a shared end said square.
    fn squared_row(
        &self,
        row: usize,
        ends: &[&SharedEnd],
        reading: &Reading,
        into: &mut Vec<Equation>,
    ) {
        let written = into.len();
        self.any_equation(
            row,
            reading.millimeters_per_unit,
            reading.scale,
            &reading.pinned,
            into,
        );
        let Some(end) = ends.iter().find(|end| end.row == row) else {
            return;
        };
        let foot = self.foot_equation(end.end, end.centre, end.segment);
        if let (Some(mut foot), Some(brushing)) = (foot, into.get_mut(written)) {
            for (point, _) in reading.pinned.iter().enumerate().filter(|(_, held)| **held) {
                foot.gradient[point * 2] = 0.0;
                foot.gradient[point * 2 + 1] = 0.0;
            }
            *brushing = foot;
        }
    }

    /// Which figure each entry of the system belongs to: two that speak of one
    /// unknown are of the same, and so are those tied through others.
    fn tied_rows(&self, ends: &[SharedEnd], reading: &Reading) -> Vec<usize> {
        let ends: Vec<&SharedEnd> = ends.iter().collect();
        let mut tied: Vec<usize> = (0..self.equation_count()).collect();
        let mut speaks: Vec<Option<usize>> = vec![None; self.variables()];
        fn root(tied: &[usize], mut row: usize) -> usize {
            while tied[row] != row {
                row = tied[row];
            }
            row
        }
        let mut entry = Vec::new();
        for row in 0..tied.len() {
            self.squared_row(row, &ends, reading, &mut entry);
            for equation in entry.drain(..) {
                for (column, slope) in equation.gradient.iter().enumerate() {
                    if *slope == 0.0 {
                        continue;
                    }
                    let other = root(&tied, *speaks[column].get_or_insert(row));
                    let here = root(&tied, row);
                    tied[here.max(other)] = here.min(other);
                }
                equation.recycle();
            }
        }
        (0..tied.len()).map(|row| root(&tied, row)).collect()
    }

    /// How far off each entry of the system stands, as the solver writes them.
    fn errors(&self, reading: &Reading) -> Vec<f64> {
        let mut entry = Vec::new();
        (0..self.equation_count())
            .map(|row| {
                self.any_equation(
                    row,
                    reading.millimeters_per_unit,
                    reading.scale,
                    &reading.pinned,
                    &mut entry,
                );
                let off = entry.iter().map(|equation| equation.off_by(reading.scale));
                let worst = off.fold(0.0, f64::max);
                entry.drain(..).for_each(Equation::recycle);
                worst
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
