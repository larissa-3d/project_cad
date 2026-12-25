//! What a circular pattern laid, kept so that it can be changed afterwards:
//! which copy came from which original, rank by rank round the turn.

use glam::DVec2;
use serde::{Deserialize, Serialize};

use super::{NO_STEP, largest_count_around};
use crate::duplicating::{Duplicated, Pairing};
use crate::element::Element;
use crate::sketch::{PointId, Sketch};

/// The copies a circular pattern laid, each beside its original, for every
/// rank round from the first after the originals.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LaidPattern {
    ranks: Vec<Pairing>,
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

    fn copied(&self, element: Element) -> bool {
        self.ranks
            .iter()
            .flat_map(|rank| &rank.elements)
            .any(|(was, _)| *was == element)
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
        let laid = self.lay_around(&LaidPattern::default(), of, centre, degrees, count)?;
        Some(laid.1)
    }

    /// Gives a pattern already laid other originals, another centre, step or
    /// count, the copies that stay keeping their ranks: the drawing ends as
    /// laying it from the originals as they stand would leave it, but for what
    /// was deleted by hand. Nothing, and the drawing untouched, when it lays
    /// nothing.
    pub fn change_pattern(
        &mut self,
        laid: &LaidPattern,
        of: &[Element],
        centre: PointId,
        degrees: f64,
        count: usize,
    ) -> Option<PatternChanged> {
        let (rules, values) = (self.constraints().len(), self.dimensions().len());
        let (_, laid) = self.lay_around(laid, of, centre, degrees, count)?;
        Some(PatternChanged {
            laid,
            rules: rules.saturating_sub(self.constraints().len()),
            values: values.saturating_sub(self.dimensions().len()),
        })
    }

    /// Lays a circular pattern over the copies it already has — none, the
    /// first time.
    ///
    /// A copy never repeats itself, nor turns about a point of its own: what
    /// the pattern laid is no original of it.
    pub(super) fn lay_around(
        &mut self,
        standing: &LaidPattern,
        of: &[Element],
        centre: PointId,
        degrees: f64,
        count: usize,
    ) -> Option<(Duplicated, LaidPattern)> {
        let at = *self.points().get(centre.0)?;
        let count = largest_count_around(degrees).map_or(count, |largest| count.min(largest));
        let step = degrees.to_radians();
        if self.is_erased_point(centre)
            || standing.laid(Element::Point(centre))
            || count < 2
            || step.abs() <= NO_STEP
        {
            return None;
        }
        let of: Vec<Element> = of
            .iter()
            .copied()
            .filter(|held| self.is_drawn(*held) && !standing.laid(*held))
            .collect();
        let turned = |rank: usize, place: DVec2| {
            at + DVec2::from_angle(step * rank as f64).rotate(place - at)
        };

        let stood_on = self.points_of_the_copies(standing);
        self.drop_the_copies(standing, &of, count);
        self.put_the_copies_back(standing, &of, count, turned);
        let mut made = Duplicated::default();
        let mut laid = LaidPattern::default();
        let nothing = Pairing::default();
        for rank in 1..count {
            let over = standing.ranks.get(rank - 1).unwrap_or(&nothing);
            let (copy, pairing) =
                self.duplicate_paired(over, &of, |place| turned(rank, place), false);
            let kept = |now: Element| pairing.elements.iter().any(|(_, copy)| *copy == now);
            let onto_its_original = over.elements.iter().filter(|(_, now)| !kept(*now));
            for (_, now) in onto_its_original {
                self.erase_a_copy(standing, &of, *now);
            }
            laid.ranks.push(naming_lone_points(pairing, &of));
            made.points.extend(copy.points);
            made.segments.extend(copy.segments);
            made.circles.extend(copy.circles);
            made.arcs.extend(copy.arcs);
            made.ellipses.extend(copy.ellipses);
        }
        for point in stood_on {
            let element = Element::Point(point);
            if self.is_drawn(element) && !laid.laid(element) && !self.anything_stands_on(point) {
                self.erase(element);
            }
        }
        Some((made, laid))
    }

    /// Every point the copies were laid on, and the ends a cut by hand left on
    /// a copied ellipse.
    fn points_of_the_copies(&self, standing: &LaidPattern) -> Vec<PointId> {
        let ends = standing.copies().filter_map(|copy| match copy {
            Element::Ellipse(id) if self.is_drawn(copy) => self.ellipse_ends(id),
            _ => None,
        });
        let laid = standing.ranks.iter().flat_map(|rank| &rank.points);
        laid.map(|(_, now)| *now)
            .chain(ends.flat_map(|(from, to)| [from, to]))
            .collect()
    }

    /// Erases the copies past the count, and those whose original is erased or
    /// no longer repeated.
    fn drop_the_copies(&mut self, standing: &LaidPattern, of: &[Element], count: usize) {
        for (rank, pairing) in (1..).zip(&standing.ranks) {
            for (was, now) in &pairing.elements {
                if rank >= count || !self.is_one_of(*was, of) {
                    self.erase_a_copy(standing, of, *now);
                }
            }
        }
    }

    /// Erases a copy as deleting it would, its mirrored twins with it — but
    /// for an original or another copy of the pattern, which stay whatever
    /// symmetry they were given. Its points are left to whoever knows what
    /// still stands on them.
    fn erase_a_copy(&mut self, standing: &LaidPattern, of: &[Element], copy: Element) {
        if matches!(copy, Element::Point(_)) {
            return;
        }
        for twin in self.twins_of(copy) {
            if !self.is_one_of(twin, of) && !standing.copied(twin) && !standing.laid(twin) {
                self.erase(twin);
            }
        }
        self.erase(copy);
    }

    /// Whether an element is among those repeated, an axis standing for its
    /// ellipse.
    fn is_one_of(&self, element: Element, of: &[Element]) -> bool {
        let element = self.standing_for(element);
        of.iter().any(|held| self.standing_for(*held) == element)
    }

    /// Moves the points of the copies that stay to their place round.
    ///
    /// A copy is always laid after its original, so going by rank settles an
    /// original drawn on a copy's point before what was copied from it. A
    /// point left by a copy deleted by hand, that something else stands on
    /// now, is no longer the pattern's to move.
    fn put_the_copies_back(
        &mut self,
        standing: &LaidPattern,
        of: &[Element],
        count: usize,
        turned: impl Fn(usize, DVec2) -> DVec2,
    ) {
        let repeated: Vec<PointId> = of
            .iter()
            .flat_map(|held| self.points_it_leans_on(self.standing_for(*held)))
            .collect();
        let mut placed: Vec<(PointId, PointId, usize)> = Vec::new();
        for (rank, pairing) in (1..count).zip(&standing.ranks) {
            let held_up: Vec<PointId> = pairing
                .elements
                .iter()
                .filter(|(_, copy)| self.is_drawn(*copy))
                .flat_map(|(_, copy)| self.points_it_leans_on(*copy))
                .collect();
            placed.extend(
                pairing
                    .points
                    .iter()
                    .filter(|(was, now)| {
                        repeated.contains(was)
                            && (held_up.contains(now) || !self.anything_stands_on(*now))
                    })
                    .map(|(was, now)| (*now, *was, rank)),
            );
        }
        placed.sort_unstable_by_key(|(now, _, _)| now.0);
        for (now, was, rank) in placed {
            self.place_point(now, turned(rank, self.point(was)));
        }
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

/// A copy lists the points it stands on apart from its elements: one copied
/// for itself is an element too.
fn naming_lone_points(mut pairing: Pairing, of: &[Element]) -> Pairing {
    let alone = pairing
        .points
        .iter()
        .filter(|(was, _)| of.contains(&Element::Point(*was)))
        .map(|(was, now)| (Element::Point(*was), Element::Point(*now)));
    pairing.elements.extend(alone);
    pairing
}
