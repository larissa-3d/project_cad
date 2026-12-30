//! An outline held tangent, set truly tangent on a copy of its drawing, for the
//! matter to be made from.
//!
//! An arc brushes a line when its centre stands one radius away. Where the
//! arc's end is also the line's, that is a double root: a gap `g` left by the
//! stop line leaves an angle of `√(2g/r)`, thousands of times coarser, and no
//! finer stop reaches what the matter needs to round the edge. Said the other
//! way — the shared end stands square under the centre — the same tangency is
//! a single root, and a few Newton steps close it.
//!
//! The drawing itself stays as the solver leaves it: once the end stands square,
//! the solver's own row has no slope left, so the drawing would read as freer
//! than it is and take a value too many (#1407).

use crate::constraints::Constraint;
use crate::equation::{Equation, Row};
use std::collections::BTreeSet;

use super::SETTLED_ALREADY;
use crate::corner_cut::CutSide;
use crate::element::Element;
use crate::naming::CurveId;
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

/// The figures of a drawing: which one each entry of the system belongs to,
/// and which one each unknown does, when an entry speaks of it.
struct Figures {
    of_row: Vec<usize>,
    of_unknown: Vec<Option<usize>>,
}

impl Sketch {
    /// A copy of the drawing where each end an arc shares with a line it is
    /// held tangent to stands square under the arc's centre, in the figures
    /// the curves named belong to. Nothing when no such end is off square, or
    /// when none of those figures could be squared: one is left as it stands
    /// when squaring it would break a rule or a value, or move a point further
    /// than the solve can have left it.
    ///
    /// A figure is squared alone, so it comes out the same to the bit whatever
    /// other curves are named with its own.
    pub fn squared_along(
        &self,
        curves: &BTreeSet<CurveId>,
        millimeters_per_unit: f64,
    ) -> Option<Self> {
        let mut squared = self.clone();
        let unknowns = self.unknowns_of(curves);
        squared
            .square_figures(millimeters_per_unit, |figures| {
                let figure = |unknown: &usize| figures.of_unknown[*unknown];
                unknowns.iter().filter_map(figure).collect()
            })
            .then_some(squared)
    }

    #[cfg(test)]
    fn square_tangent_ends(&mut self, millimeters_per_unit: f64) {
        self.square_figures(millimeters_per_unit, |figures| {
            figures.of_row.iter().copied().collect()
        });
    }

    /// Squares the figures `asked` for, and says whether one was.
    fn square_figures(
        &mut self,
        millimeters_per_unit: f64,
        asked: impl Fn(&Figures) -> BTreeSet<usize>,
    ) -> bool {
        let ends = self.shared_ends();
        let scale = self.drawing_size();
        let off: Vec<&SharedEnd> = ends
            .iter()
            .filter(|end| self.off_square(end) > SQUARE)
            .filter(|end| self.gap(end) <= scale * FURTHEST)
            .collect();
        if off.is_empty() {
            return false;
        }
        let pinned = self.pinned_points();
        let reading = Reading {
            pulled: self.pulled_elsewhere(millimeters_per_unit, scale, &pinned),
            millimeters_per_unit,
            scale,
            pinned,
        };
        let figures = self.figures(&ends, &reading);
        let asked = asked(&figures);
        let to_square: BTreeSet<usize> = (off.iter().map(|end| figures.of_row[end.row]))
            .filter(|figure| asked.contains(figure))
            .collect();
        let mut squared = false;
        for figure in to_square {
            let rows: Vec<usize> = (0..figures.of_row.len())
                .filter(|row| figures.of_row[*row] == figure)
                .collect();
            let ends: Vec<&SharedEnd> = (ends.iter())
                .filter(|end| figures.of_row[end.row] == figure)
                .collect();
            squared |= self.square_figure(&rows, &ends, &reading);
        }
        squared
    }

    /// Squares one figure, or puts it back as it stood and says no.
    fn square_figure(&mut self, rows: &[usize], ends: &[&SharedEnd], reading: &Reading) -> bool {
        let before = self.places();
        let (was, flipped) = (self.errors(rows, reading), self.flipped(rows));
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
            if !self.stepped_along(&equations, reading.scale) {
                break;
            }
            // Two outlines laid on one place are told as one by the kernel only
            // where their other rules are met as finely as the ends are square.
            let settled = (self.errors(rows, reading).iter().zip(&was))
                .all(|(is, was)| *is < SOLVED * SETTLED_ALREADY || *was >= SOLVED);
            if settled && worst(self) <= SQUARE {
                break;
            }
        }
        let furthest = (before.0.iter().zip(self.points()))
            .map(|(was, is)| was.distance(*is))
            .fold(0.0, f64::max);
        let holds = (self.errors(rows, reading).iter().zip(&was))
            .all(|(is, was)| *is < SOLVED || is <= was);
        let kept = worst(self) < started
            && furthest <= reading.scale * FURTHEST
            && holds
            && self.flipped(rows).iter().all(|row| flipped.contains(row));
        if !kept {
            self.restore(&before);
        }
        kept
    }

    /// The tangencies among these entries whose contact stands off its trait.
    fn flipped(&self, rows: &[usize]) -> Vec<usize> {
        let flips = |row: &usize| match self.row(*row) {
            Row::Rule(at) => self.is_a_flipped_tangent(self.constraints()[at]),
            _ => false,
        };
        rows.iter().copied().filter(flips).collect()
    }

    /// The unknowns these curves are drawn from.
    fn unknowns_of(&self, curves: &BTreeSet<CurveId>) -> BTreeSet<usize> {
        let mut points: Vec<PointId> = Vec::new();
        let mut unknowns = BTreeSet::new();
        for curve in curves {
            let mut leans_on = |element| points.extend(self.points_it_leans_on(element));
            match *curve {
                CurveId::Segment(segment) => leans_on(Element::Segment(segment)),
                CurveId::Arc(arc) => leans_on(Element::Arc(arc)),
                CurveId::Ellipse(ellipse) => leans_on(Element::Ellipse(ellipse)),
                CurveId::Circle(circle) => {
                    leans_on(Element::Circle(circle));
                    unknowns.extend(self.radius_column(circle));
                }
                CurveId::Corner(cut) => {
                    let sides = self.corner_cuts().get(cut.0).map(|cut| cut.sides);
                    for side in sides.into_iter().flatten() {
                        leans_on(match side {
                            CutSide::Trait(segment) => Element::Segment(segment),
                            CutSide::Arc(arc) => Element::Arc(arc),
                            CutSide::ArcOfEllipse(ellipse) => Element::Ellipse(ellipse),
                        });
                    }
                }
            }
        }
        unknowns.extend(
            points
                .iter()
                .flat_map(|point| [point.0 * 2, point.0 * 2 + 1]),
        );
        unknowns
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

    /// Two entries that speak of one unknown are of the same figure, and so are
    /// those tied through others.
    fn figures(&self, ends: &[SharedEnd], reading: &Reading) -> Figures {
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
        Figures {
            of_row: (0..tied.len()).map(|row| root(&tied, row)).collect(),
            of_unknown: (speaks.into_iter())
                .map(|row| row.map(|row| root(&tied, row)))
                .collect(),
        }
    }

    /// How far off each of these entries stands, as the solver writes them.
    fn errors(&self, rows: &[usize], reading: &Reading) -> Vec<f64> {
        let mut entry = Vec::new();
        rows.iter()
            .map(|row| {
                self.any_equation(
                    *row,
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
