//! Laying a second copy of part of the drawing down, wherever a transform
//! puts it. What the mirror and the two patterns each ask for, once.

use glam::DVec2;
use serde::{Deserialize, Serialize};

use crate::arc::{Arc, ArcId};
use crate::circle::Circle;
use crate::corner_cut::{CornerCutId, CutSide};
use crate::element::Element;
use crate::ellipse::{Ellipse, EllipseId};
use crate::sketch::{CircleId, PointId, Segment, SegmentId, Sketch};

mod cuts;

/// What a copy of part of the drawing left behind.
///
/// Geometry and nothing else: the rules and the values that spoke of the
/// original stay with it. A pattern lays the same copy down many times, and
/// carrying a rule over each time would hand the solver the same figure to hold
/// once per copy. A corner cut is part of how the geometry is drawn, so a
/// corner whose two sides are copied is cut the same way on the copy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Duplicated {
    pub points: Vec<PointId>,
    pub segments: Vec<SegmentId>,
    pub circles: Vec<CircleId>,
    pub arcs: Vec<ArcId>,
    pub ellipses: Vec<EllipseId>,
    pub cuts: Vec<CornerCutId>,
}

/// Each point and each element of a copy beside what it was copied from. A
/// point or an element left where it stands is paired with itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Pairing {
    pub points: Vec<(PointId, PointId)>,
    pub elements: Vec<(Element, Element)>,
    pub cuts: Vec<(CornerCutId, CornerCutId)>,
}

impl Pairing {
    pub fn point_of(&self, was: PointId) -> Option<PointId> {
        let pair = self.points.iter().find(|(from, _)| *from == was);
        pair.map(|(_, now)| *now)
    }

    /// A lone point is paired both ways, and its place is what says which
    /// point is its copy.
    pub fn element_of(&self, was: Element) -> Option<Element> {
        if let Element::Point(point) = was {
            return self.point_of(point).map(Element::Point);
        }
        let pair = self.elements.iter().find(|(from, _)| *from == was);
        pair.map(|(_, now)| *now)
    }
}

/// Two places nearer than this are the one place, and a copy laid at the second
/// is a copy laid on the first.
const SAME_PLACE: f64 = 1e-9;

impl Sketch {
    /// Lays down a second copy of the elements given, every place they stand on
    /// carried through `by`.
    ///
    /// The copy keeps the original's own joins: two sides that shared a corner
    /// share their copy's corner too, rather than each getting one of its own.
    ///
    /// What would land on its original is left out: the drawing gains nothing
    /// from a second thing nobody can tell from the first.
    ///
    /// An axis of an ellipse stands for its ellipse, which lays its own axes:
    /// copied as a trait of its own as well, it would be laid twice.
    pub fn duplicate(&mut self, of: &[Element], by: impl Fn(DVec2) -> DVec2) -> Duplicated {
        self.duplicate_paired(&Pairing::default(), of, by, false).0
    }

    /// The copy, and what each piece of it was copied from.
    ///
    /// With `sharing`, a point `by` leaves where it stands is not copied: the
    /// copy ends on the original's own point, paired with itself, as is an
    /// element that would land on its original.
    ///
    /// Over a copy already `standing`, each piece is laid in the place of the
    /// one it was copied to before and keeps its rank, one erased since is not
    /// laid again, and the rest is laid after. A point standing is left where
    /// it is: whoever holds the copy puts it back first.
    pub(crate) fn duplicate_paired(
        &mut self,
        standing: &Pairing,
        of: &[Element],
        by: impl Fn(DVec2) -> DVec2,
        sharing: bool,
    ) -> (Duplicated, Pairing) {
        let mut laid: Vec<Element> = Vec::new();
        let mut images: Vec<(Element, Element)> = Vec::new();
        for held in of.iter().copied().map(|held| self.standing_for(held)) {
            if laid.contains(&held) {
                continue;
            }
            match self.lands_on_its_original(held, &by) {
                true if sharing => images.push((held, held)),
                true => {}
                false => laid.push(held),
            }
        }
        let (laid, deleted): (Vec<Element>, Vec<Element>) = laid.into_iter().partition(|held| {
            standing
                .element_of(*held)
                .is_none_or(|copy| self.is_drawn(copy))
        });

        let mut made = Duplicated::default();
        let mut copied: Vec<(PointId, PointId)> = Vec::new();
        for held in &laid {
            for point in self.points_it_leans_on(*held) {
                if copied.iter().any(|(was, _)| *was == point) {
                    continue;
                }
                let place = by(self.point(point));
                if sharing && place.distance(self.point(point)) <= SAME_PLACE {
                    copied.push((point, point));
                    continue;
                }
                let stood = standing
                    .point_of(point)
                    .filter(|now| self.is_drawn(Element::Point(*now)));
                let now = stood.unwrap_or_else(|| {
                    let now = self.add_point(place);
                    made.points.push(now);
                    now
                });
                copied.push((point, now));
            }
        }
        let copy_of = |point: PointId| {
            copied
                .iter()
                .find(|(was, _)| *was == point)
                .map(|(_, now)| *now)
        };

        let mut sides: Vec<(CutSide, CutSide)> = Vec::new();
        for held in &laid {
            let over = standing.element_of(*held).map(rank_of);
            match *held {
                Element::Point(_) => {}
                Element::Segment(id) => {
                    let Some(side) = self.segments().get(id.0).copied() else {
                        continue;
                    };
                    let (Some(start), Some(end)) = (copy_of(side.start), copy_of(side.end)) else {
                        continue;
                    };
                    let image = Segment { start, end, ..side };
                    let copy = SegmentId(lay_over(&mut self.segments, over, image));
                    sides.push((id.into(), copy.into()));
                    images.push((*held, Element::Segment(copy)));
                    made.segments.push(copy);
                }
                Element::Circle(id) => {
                    let Some(round) = self.circles().get(id.0).copied() else {
                        continue;
                    };
                    let Some(centre) = copy_of(round.center) else {
                        continue;
                    };
                    let image = Circle {
                        center: centre,
                        ..round
                    };
                    let copy = CircleId(lay_over(&mut self.circles, over, image));
                    images.push((*held, Element::Circle(copy)));
                    made.circles.push(copy);
                }
                Element::Arc(id) => {
                    let Some(curve) = self.arcs().get(id.0).copied() else {
                        continue;
                    };
                    let (Some(centre), Some(start), Some(end)) = (
                        copy_of(curve.center),
                        copy_of(curve.start),
                        copy_of(curve.end),
                    ) else {
                        continue;
                    };
                    // An arc runs counter-clockwise from one end to the other.
                    // A transform that turns the plane over turns that around
                    // with it, so the two ends change places or the copy sweeps
                    // the long way round.
                    let (start, end) = match turns_over(&by) {
                        true => (end, start),
                        false => (start, end),
                    };
                    let image = Arc {
                        center: centre,
                        start,
                        end,
                        ..curve
                    };
                    let copy = ArcId(lay_over(&mut self.arcs, over, image));
                    sides.push((id.into(), copy.into()));
                    images.push((*held, Element::Arc(copy)));
                    made.arcs.push(copy);
                }
                Element::Ellipse(id) => {
                    let Some(oval) = self.ellipses().get(id.0).copied() else {
                        continue;
                    };
                    let Some([centre, west, east, south, north]) = self
                        .ellipse_points(id)
                        .map(copy_of)
                        .into_iter()
                        .collect::<Option<Vec<_>>>()
                        .and_then(|copies| <[PointId; 5]>::try_from(copies).ok())
                    else {
                        continue;
                    };
                    let axes = over.map(|over| self.ellipses[over]);
                    let mut axis = |over: Option<SegmentId>, start, end| {
                        let image = Segment {
                            start,
                            end,
                            construction: true,
                        };
                        let over = over.map(|over| over.0);
                        SegmentId(lay_over(&mut self.segments, over, image))
                    };
                    let first = axis(axes.map(|axes| axes.first), west, east);
                    let second = axis(axes.map(|axes| axes.second), south, north);
                    let image = Ellipse {
                        center: centre,
                        first,
                        second,
                        drawn: None,
                        ..oval
                    };
                    let copy = EllipseId(lay_over(&mut self.ellipses, over, image));
                    // A copy of an arc of ellipse is drawn over the same
                    // stretch of its own curve as the one it was made from.
                    // The way the curve runs is read off its axes, and a
                    // transform that turns the plane over turns that around
                    // with it — so the two ends change places, or the copy is
                    // drawn over everything but the stretch it should be.
                    if let Some((from, to)) = oval.drawn
                        && let (Some(from), Some(to)) = (copy_of(from), copy_of(to))
                    {
                        let (from, to) = match turns_over(&by) {
                            true => (to, from),
                            false => (from, to),
                        };
                        self.draw_the_stretch(copy, from, to);
                    }
                    // The axes are laid with the ellipse, and are as much a
                    // part of what the copy left behind.
                    made.segments.extend([first, second]);
                    images.extend([
                        (*held, Element::Ellipse(copy)),
                        (Element::Segment(oval.first), Element::Segment(first)),
                        (Element::Segment(oval.second), Element::Segment(second)),
                    ]);
                    sides.push((id.into(), copy.into()));
                    made.ellipses.push(copy);
                }
            }
        }
        for held in &deleted {
            let kept = standing.elements.iter().copied();
            images.extend(kept.filter(|(was, _)| {
                self.standing_for(*was) == *held && !matches!(was, Element::Point(_))
            }));
            for point in self.points_it_leans_on(*held) {
                if let Some(stood) = standing.point_of(point)
                    && copied.iter().all(|(was, _)| *was != point)
                {
                    copied.push((point, stood));
                }
            }
        }
        let cuts = self.cut_the_copies(standing, &sides, &copied);
        made.cuts = cuts.iter().map(|(_, copy)| *copy).collect();
        let pairing = Pairing {
            points: copied,
            elements: images,
            cuts,
        };
        (made, pairing)
    }

    /// The element a copy is made of: an axis of an ellipse is the ellipse.
    pub(crate) fn standing_for(&self, held: Element) -> Element {
        match held {
            Element::Segment(id) => self.ellipse_of_axis(id).map_or(held, Element::Ellipse),
            _ => held,
        }
    }

    /// Whether carrying an element through `by` leaves it standing on the very
    /// places it already stands on.
    ///
    /// A trait lying along a mirror axis, a circle centred on one, a point
    /// turned about itself: the copy covers the original exactly, and two
    /// things nobody can tell apart is what the drawing is left with.
    fn lands_on_its_original(&self, held: Element, by: &impl Fn(DVec2) -> DVec2) -> bool {
        let places: Vec<DVec2> = self
            .points_it_leans_on(held)
            .into_iter()
            .map(|point| self.point(point))
            .collect();
        !places.is_empty()
            && places.iter().all(|place| {
                places
                    .iter()
                    .any(|other| by(*place).distance(*other) <= SAME_PLACE)
            })
    }
}

/// Lays a piece in the place of the one at that rank, or after every other,
/// and says at which rank it stands.
fn lay_over<T>(pieces: &mut Vec<T>, over: Option<usize>, piece: T) -> usize {
    match over {
        Some(rank) => {
            pieces[rank] = piece;
            rank
        }
        None => {
            pieces.push(piece);
            pieces.len() - 1
        }
    }
}

fn rank_of(element: Element) -> usize {
    match element {
        Element::Point(id) => id.0,
        Element::Segment(id) => id.0,
        Element::Circle(id) => id.0,
        Element::Arc(id) => id.0,
        Element::Ellipse(id) => id.0,
    }
}

/// Whether a transform turns the plane over, read off what it does to the two
/// directions the plane is measured in.
fn turns_over(by: &impl Fn(DVec2) -> DVec2) -> bool {
    let origin = by(DVec2::ZERO);
    (by(DVec2::X) - origin).perp_dot(by(DVec2::Y) - origin) < 0.0
}

#[cfg(test)]
mod tests;
