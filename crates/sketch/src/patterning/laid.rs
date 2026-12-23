//! What a circular pattern laid, kept so that it can be changed afterwards:
//! which copy came from which original, rank by rank round the turn.

use serde::{Deserialize, Serialize};

use crate::duplicating::Pairing;
use crate::element::Element;
use crate::sketch::{PointId, Sketch};

/// The copies a circular pattern laid, each beside its original, for every
/// rank round from the first after the originals.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LaidPattern {
    pub(super) ranks: Vec<Pairing>,
}

impl LaidPattern {
    /// Every element laid, in order round, whether or not it still stands: the
    /// axes of an ellipse follow it, and a point is one only when it was
    /// copied for itself.
    pub fn copies(&self) -> impl Iterator<Item = Element> + '_ {
        self.ranks
            .iter()
            .flat_map(|rank| &rank.elements)
            .filter(|(was, now)| was != now)
            .map(|(_, now)| *now)
    }

    /// Whether the element is one the pattern laid, a point any of its copies
    /// stands on included. An original never is.
    pub fn laid(&self, element: Element) -> bool {
        match element {
            Element::Point(point) => self
                .ranks
                .iter()
                .flat_map(|rank| &rank.points)
                .any(|(was, now)| was != now && *now == point),
            _ => self.copies().any(|copy| copy == element),
        }
    }
}

/// A circular pattern changed: what it lays from now on, and how many rules
/// and values went with the copies it took away.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternChanged {
    pub laid: LaidPattern,
    pub rules: usize,
    pub values: usize,
}

impl Sketch {
    /// Repeats what is held around a point of the drawing as
    /// [`Self::pattern_around`] does, and says which copy came from what.
    pub fn lay_pattern(
        &mut self,
        of: &[Element],
        centre: PointId,
        degrees: f64,
        count: usize,
    ) -> Option<LaidPattern> {
        Some(self.lay_around(of, centre, degrees, count)?.1)
    }

    /// Gives a pattern already laid other originals, another centre, step or
    /// count, the copies that stay keeping their ranks. Nothing, and the
    /// drawing untouched, when it lays nothing.
    pub fn change_pattern(
        &mut self,
        _laid: &LaidPattern,
        _of: &[Element],
        _centre: PointId,
        _degrees: f64,
        _count: usize,
    ) -> Option<PatternChanged> {
        None
    }

    /// Whether the element is drawn: laid down, and not erased since.
    pub fn is_drawn(&self, element: Element) -> bool {
        match element {
            Element::Point(id) => id.0 < self.points().len() && !self.is_erased_point(id),
            Element::Segment(id) => id.0 < self.segments().len() && !self.is_erased_segment(id),
            Element::Circle(id) => id.0 < self.circles().len() && !self.is_erased_circle(id),
            Element::Arc(id) => id.0 < self.arcs().len() && !self.is_erased_arc(id),
            Element::Ellipse(id) => id.0 < self.ellipses().len() && !self.is_erased_ellipse(id),
        }
    }
}
