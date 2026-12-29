//! A point, or a handful of them, put where they were dropped, and the rest of
//! the drawing settled around them.

use glam::DVec2;

use super::{LengthOutcome, PointId, Sketch};

mod alongside;
mod fixed_gives;
mod give;
mod held_size;
mod joins;
mod kept;
mod landing;
mod nearest;
mod onto_axis;
mod point_on_curve;
mod point_on_trait;
mod pull;
mod shape;
mod share;
mod turned_whole;

pub(crate) use kept::Kept;
pub use point_on_curve::CLEAR_OF_AN_END;
pub use pull::PointPull;
pub(in crate::sketch) use turned_whole::Landing;

/// How a settling with points held came out. A curve brought to or through
/// nothing is told apart from the rest: the hand stops short of it, rather
/// than the drawing finding a place of its own to rest at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settled {
    Whole,
    Broken,
    ThroughNothing,
}

/// What the user is holding while a drag lasts: points the solver reads as
/// immovable, and the lines the drag keeps where they lie — or, while a rule
/// lands, what it was laid from, curves' sizes included — and the fixed points
/// let go of while a value only they stand in the way of lands — and the free
/// point a value typed leaves where it is, which stays as a fixed point does
/// for as long as the value lands. Nothing to save: it lives only as long as
/// the gesture.
#[derive(Clone, Debug, Default)]
pub(crate) struct Held {
    pub(crate) points: Vec<PointId>,
    pub(crate) lines: Vec<Kept>,
    pub(crate) sizes: Vec<super::CircleId>,
    pub(crate) arcs: Vec<(crate::arc::ArcId, f64)>,
    pub(crate) released: Vec<PointId>,
    pub(crate) stays: Vec<PointId>,
    /// Points held on two things that cannot follow either alone: what holds
    /// them gives as well, rather than the point alone (#548).
    pub(crate) loosened: Vec<PointId>,
    /// How far the drag under way may throw a point, the dragged one
    /// included (#597).
    pub(crate) throw: Option<pull::Throw>,
}

impl Sketch {
    /// Takes a point where it was dropped and settles the rest of the drawing
    /// around it, as [`Sketch::pull`] reads the drag from the drawing as it
    /// stands — the pull read and laid down at once, for a drag of one frame.
    /// A replay reads the pull before the drop lays its holds, and lays it
    /// with [`Sketch::settle_pulled`].
    pub fn settle_around(
        &mut self,
        point: PointId,
        position: DVec2,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let pull = self.pull(point, millimeters_per_unit);
        self.settle_pulled(&pull, position, millimeters_per_unit)
    }

    /// The drag as it always was, for a point nothing else stays for: the
    /// point exactly where it was put and the drawing settled around it.
    ///
    /// An end of an ellipse's axis stretches the curve about its centre,
    /// which is held where it stands for that: left free, it would share the
    /// pull with the end and slide off towards the cursor.
    fn settle_plainly(
        &mut self,
        point: PointId,
        position: DVec2,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let mut dropped = vec![(point, position)];
        let anchored: Vec<PointId> = self.centre_turned_about(point).into_iter().collect();
        dropped.extend(anchored.iter().map(|centre| (*centre, self.point(*centre))));
        self.settle_around_dropped(&dropped, &anchored, millimeters_per_unit)
    }

    /// Settles the drawing with `points` held still and `lines` kept, and
    /// says whether it came out whole: every value true, no trait squeezed to
    /// nothing, no tangency slid off, nothing kept come out the other way
    /// round where it may not (`Kept::runs_backwards`), no point thrown past
    /// the bound of a drag under way (`Sketch::throws_a_point`), no curve the
    /// drag of its centre brought to nothing or turned inside out
    /// (`Sketch::shrinks_a_curve`, `Sketch::turns_an_axis_round`).
    pub(crate) fn settle_held(
        &mut self,
        points: Vec<PointId>,
        lines: Vec<Kept>,
        millimeters_per_unit: f64,
    ) -> bool {
        self.judge_held(points, lines, millimeters_per_unit) == Settled::Whole
    }

    /// The same, saying apart a drawing whole but for a curve brought to or
    /// through nothing.
    pub(crate) fn judge_held(
        &mut self,
        points: Vec<PointId>,
        lines: Vec<Kept>,
        millimeters_per_unit: f64,
    ) -> Settled {
        self.held.points = points;
        self.held.lines = lines;
        let outcome = self.resolve(millimeters_per_unit);
        let backwards = self.held.lines.iter().any(|line| line.runs_backwards(self));
        let inside_out = self.turns_an_axis_round(&self.held.lines);
        self.held.points.clear();
        self.held.lines.clear();
        let broken = outcome != LengthOutcome::Exact
            || backwards
            || crate::precision::has_a_collapsed_trait(self, self.drawing_size())
            || self.has_a_flipped_tangent()
            || self.throws_a_point();
        match (broken, inside_out || self.shrinks_a_curve()) {
            (true, _) => Settled::Broken,
            (false, true) => Settled::ThroughNothing,
            (false, false) => Settled::Whole,
        }
    }

    /// The same for a whole handful of points dropped at once, which is how a
    /// selection is moved in one block.
    ///
    /// Held, they do not give: the drawing settles around them rather than
    /// pulling them back, so a shape follows the mouse instead of squirming
    /// away from it.
    ///
    /// When holding them is more than the drawing can bear — a corner dragged
    /// somewhere no tangency can reach it — the values already given win over
    /// the cursor: everything goes back and settles the ordinary way, and
    /// when that leaves anything untrue too, nothing moves. Leaving the
    /// half-solved state was what let a circle be dragged out of shape, and a
    /// rectangle out of square (#472), and stay that way.
    pub fn settle_around_all(
        &mut self,
        dropped: &[(PointId, DVec2)],
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        self.settle_around_dropped(dropped, &[], millimeters_per_unit)
    }

    /// A handful of points all travelled by the same step and held there: a
    /// shape moved as a block keeps its shape, and the rest of the drawing
    /// settles around it.
    pub fn move_together(
        &mut self,
        points: &[PointId],
        by: DVec2,
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let dropped: Vec<(PointId, DVec2)> = points
            .iter()
            .filter_map(|point| {
                self.points()
                    .get(point.0)
                    .map(|place| (*point, *place + by))
            })
            .collect();
        self.settle_around_all(&dropped, millimeters_per_unit)
    }

    /// The same, told which of the points stay put whatever happens.
    ///
    /// An ellipse's centre is one: the values already given may refuse the
    /// drag outright — a length and an angle leave an axis free to travel and
    /// nothing else — and the drawing settling the ordinary way then slides
    /// the whole curve after the cursor. What the gesture cannot do, it does
    /// not do: the centre is pinned for that pass too.
    fn settle_around_dropped(
        &mut self,
        dropped: &[(PointId, DVec2)],
        anchored: &[PointId],
        millimeters_per_unit: f64,
    ) -> LengthOutcome {
        let kept = self.shapes_now();
        let place = |sketch: &mut Self| {
            for (point, position) in dropped {
                sketch.move_point(*point, *position);
            }
        };
        let still: Vec<PointId> = dropped.iter().map(|(point, _)| *point).collect();
        let shares = self.shares(&still, millimeters_per_unit);

        place(self);
        self.held.points = still.clone();
        let outcome = self.resolve(millimeters_per_unit);
        self.held.points.clear();
        if outcome == LengthOutcome::Exact && !self.throws_a_point() {
            self.keep_shares(&shares, &still, &[], millimeters_per_unit);
            return outcome;
        }

        self.points.clone_from(&kept.0);
        self.circles.clone_from(&kept.1);
        place(self);
        self.held.points = anchored.to_vec();
        let outcome = self.resolve(millimeters_per_unit);
        self.held.points.clear();
        if outcome == LengthOutcome::Exact
            && !crate::precision::has_a_collapsed_trait(self, self.drawing_size())
            && !self.has_a_flipped_tangent()
            && !self.throws_a_point()
        {
            self.keep_shares(&shares, anchored, &[], millimeters_per_unit);
            return outcome;
        }

        // Neither way leaves a drawing worth keeping: a value or a rule left
        // untrue, a trait or a curve collapsed, a tangency's contact slid off
        // its segment, or a point a drag threw far beyond the drawing (#597).
        // The gesture is refused rather than the shape broken — the point
        // simply does not go there (#472).
        self.give_back(kept);
        LengthOutcome::BestEffort
    }
}

#[cfg(test)]
mod tests;
