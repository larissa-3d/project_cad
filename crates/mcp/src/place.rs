//! A place in a sketch as a model says it, and what a point laid there refers
//! to: the application's own landing, for a click that falls exactly.

use std::fmt;

use glam::DVec2;
use larissa_part::landing::{AT_A_CROSSING, joined_or_born};
use larissa_part::{Operation, PartDocument, PointRef};
use larissa_sketch::{
    Constraint, CornerCutId, CutPoint, Element, PointId, Sketch, SnapSettings, Support,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::attempt::Attempt;
use crate::measures::{asked_in_units, to_units};
use crate::names;
use crate::refusal::Refusal;

/// How near coordinates have to fall to be on something, in millimetres.
pub(crate) const FALLS_ON: f64 = 1e-6;

/// The same once the model has said what they are on: it writes rounded
/// numbers, and a place on a circle seldom is one.
pub(crate) const NAMED_AND_NEAR: f64 = 1e-2;

/// A place in the sketch: either x and y in millimetres along the sketch's own axes, or the name of a point already there.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Place {
    x: Option<f64>,
    y: Option<f64>,
    /// The name of a point of the sketch, such as "point 3" or "origin", in place of x and y; or a point a corner cut offers, "cut 1 centre", "cut 1 first" or "cut 1 second", which the new point is then held on.
    point: Option<String>,
    /// With x and y, what the point is to be held on, one or two of "line 2", "circle 1", "arc 4", "ellipse 1", "cut 1", "x axis" or "y axis". The place has to be within a hundredth of a millimetre of it. Left out, the point is held on whatever the coordinates fall exactly on.
    on: Option<Vec<String>>,
}

/// Coordinates in millimetres along the sketch's own axes. They only point: they hold nothing and join nothing.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    x: f64,
    y: f64,
}

impl fmt::Display for Spot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "x {}, y {}", self.x, self.y)
    }
}

impl Spot {
    pub(crate) fn in_units(self, document: &PartDocument) -> Result<DVec2, Refusal> {
        Ok(DVec2::new(
            asked_in_units(document, self.x)?,
            asked_in_units(document, self.y)?,
        ))
    }

    /// A place of the drawing, said to the millionth of a millimetre.
    pub(crate) fn of(document: &PartDocument, at: DVec2) -> Self {
        let said = |units: f64| (units * document.scale() * 1e6).round() / 1e6;
        Self {
            x: said(at.x),
            y: said(at.y),
        }
    }
}

/// Where a place is, and what the point there refers to.
pub(crate) struct Landing {
    pub refers_to: PointRef,
    at: DVec2,
    reach: f64,
}

impl Landing {
    /// Whether the two are one place, where nothing is drawn between them.
    pub fn is_at(&self, other: &Self) -> bool {
        self.is_there(other.at)
    }

    pub fn is_there(&self, place: DVec2) -> bool {
        self.at.distance(place) <= self.reach
    }
}

impl Landing {
    /// Whether the two stand level or one above the other, which is no
    /// corner of a rectangle.
    pub fn is_flat_with(&self, other: &Self) -> bool {
        let apart = (self.at - other.at).abs();
        apart.x <= self.reach || apart.y <= self.reach
    }

    pub fn at(&self) -> DVec2 {
        self.at
    }
}

/// The places a command was given, and what a place it works out for itself
/// refers to: the one given at that spot, or else a point already there to be
/// joined, as for a click.
pub(crate) struct Landed<'a> {
    sketch: &'a Sketch,
    given: Vec<Landing>,
    reach: f64,
}

impl<'a> Landed<'a> {
    pub fn of(
        document: &'a PartDocument,
        sketch: usize,
        places: &[&Place],
    ) -> Result<Self, Refusal> {
        let given = places
            .iter()
            .map(|place| place.landing(document, sketch))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            sketch: &document.sketches()[sketch],
            given,
            reach: to_units(document, FALLS_ON),
        })
    }

    pub fn given(&self, rank: usize) -> &Landing {
        &self.given[rank]
    }

    pub fn refer(&self, place: DVec2) -> PointRef {
        match self
            .given
            .iter()
            .find(|landing| landing.at.distance(place) <= self.reach)
        {
            Some(landing) => landing.refers_to.clone(),
            None => joined_or_born(self.sketch, place, self.reach),
        }
    }
}

impl Place {
    /// Whether the model said what is there, rather than where alone.
    pub(crate) fn says_what_is_there(&self) -> bool {
        self.point.is_some() || self.on.is_some()
    }

    pub(crate) fn asks_to_be_held(&self) -> bool {
        self.on.is_some()
    }

    pub(crate) fn landing(
        &self,
        document: &PartDocument,
        sketch: usize,
    ) -> Result<Landing, Refusal> {
        let drawing = &document.sketches()[sketch];
        let reach = to_units(document, FALLS_ON);
        let refers_to = match (&self.point, self.x, self.y, &self.on) {
            (Some(name), None, None, None) => match names::cut_point(drawing, name)? {
                Some((cut, at)) => {
                    on_a_cut(drawing, cut, at, reach).ok_or(Refusal::NothingDrawn)?
                }
                None => PointRef::Existing(names::point(drawing, name)?),
            },
            (None, Some(x), Some(y), on) => {
                let asked = Spot { x, y }.in_units(document)?;
                match on {
                    None => joined_or_born(drawing, pulled(drawing, asked, reach), reach),
                    Some(on) => {
                        let near = pulled(drawing, asked, to_units(document, NAMED_AND_NEAR));
                        held(drawing, near, on, reach)?
                    }
                }
            }
            _ => return Err(Refusal::NotAPlace),
        };
        let at = match &refers_to {
            PointRef::Existing(point) => drawing.point(*point),
            PointRef::New(at) | PointRef::Held { at, .. } => *at,
        };
        Ok(Landing {
            refers_to,
            at,
            reach,
        })
    }
}

/// What stands on a point a corner cut offers: the point already held there, or
/// one already at that place, or else a new one held on it.
fn on_a_cut(sketch: &Sketch, cut: CornerCutId, at: CutPoint, reach: f64) -> Option<PointRef> {
    let place = sketch.cut_point(cut, at)?;
    let held = sketch.constraints().iter().find_map(|rule| match rule {
        Constraint::AtCutPoint {
            point,
            cut: held_on,
            at: held_at,
            ..
        } if (*held_on, *held_at) == (cut, at) => Some(*point),
        _ => None,
    });
    Some(match held.or_else(|| sketch.nearest_point(place, reach)) {
        Some(point) => PointRef::Existing(point),
        None => PointRef::Held {
            at: place,
            on: vec![Support::CutPoint(cut, at)],
        },
    })
}

/// The point standing on a point a corner cut offers, laid there and held if
/// there was none: the names of what was laid say which.
pub(crate) fn hung_on_a_cut(
    attempt: &mut Attempt<'_>,
    sketch: usize,
    cut: CornerCutId,
    at: CutPoint,
) -> Result<(PointId, Option<String>), Refusal> {
    let document = attempt.document();
    let drawing = &document.sketches()[sketch];
    let next = PointId(drawing.points().len());
    match on_a_cut(drawing, cut, at, to_units(document, FALLS_ON)) {
        Some(PointRef::Existing(point)) => Ok((point, None)),
        Some(PointRef::Held { at: position, on }) => {
            attempt.apply(Operation::AddPoint {
                sketch,
                position,
                on,
            })?;
            Ok((next, Some(names::of_element(Element::Point(next)))))
        }
        Some(PointRef::New(_)) | None => Err(Refusal::NothingDrawn),
    }
}

/// The place the magnets of a click would take, reaching no further than that.
fn pulled(sketch: &Sketch, place: DVec2, reach: f64) -> DVec2 {
    let magnets = SnapSettings {
        point_reach: reach,
        curve_reach: reach,
        grid_step: None,
        grid_reach: 0.0,
    };
    sketch.magnetise(place, &magnets).0
}

/// A point held on what the model named and on nothing else.
fn held(sketch: &Sketch, at: DVec2, on: &[String], reach: f64) -> Result<PointRef, Refusal> {
    if on.is_empty() || on.len() > AT_A_CROSSING {
        return Err(Refusal::HeldOnTooMany);
    }
    let there = sketch.supports_at(at);
    let mut supports: Vec<Support> = Vec::new();
    for name in on {
        let asked = names::curve(sketch, name)?;
        let found = there
            .iter()
            .copied()
            .find(|support| names::curve_of(*support) == asked)
            .ok_or_else(|| Refusal::NotOn(name.clone()))?;
        supports.push(found);
    }
    supports.dedup();
    Ok(match sketch.nearest_point(at, reach) {
        Some(point) => PointRef::Existing(point),
        None => PointRef::Held { at, on: supports },
    })
}
