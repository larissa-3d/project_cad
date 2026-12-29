//! A place in a sketch as a model says it, and what a point laid there refers
//! to: the application's own landing, for a click that falls exactly.

use glam::DVec2;
use larissa_part::landing::{AT_A_CROSSING, joined_or_born};
use larissa_part::{PartDocument, PointRef};
use larissa_sketch::{Sketch, SnapSettings, Support};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::measures::to_units;
use crate::names;
use crate::refusal::Refusal;

/// How near coordinates have to fall to be on something, in millimetres.
const FALLS_ON: f64 = 1e-6;

/// The same once the model has said what they are on: it writes rounded
/// numbers, and a place on a circle seldom is one.
const NAMED_AND_NEAR: f64 = 1e-2;

/// A place in the sketch: either x and y in millimetres along the sketch's own axes, or the name of a point already there.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Place {
    x: Option<f64>,
    y: Option<f64>,
    /// The name of a point of the sketch, such as "point 3" or "origin", in place of x and y.
    point: Option<String>,
    /// With x and y, what the point is to be held on, one or two of "line 2", "circle 1", "arc 4", "ellipse 1", "cut 1", "x axis" or "y axis". The place has to be within a hundredth of a millimetre of it. Left out, the point is held on whatever the coordinates fall exactly on.
    on: Option<Vec<String>>,
}

/// Where a value is written, in millimetres along the sketch's own axes: it holds nothing and joins nothing.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WrittenAt {
    x: f64,
    y: f64,
}

impl WrittenAt {
    pub(crate) fn in_units(self, document: &PartDocument) -> DVec2 {
        DVec2::new(to_units(document, self.x), to_units(document, self.y))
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
        self.at.distance(other.at) <= self.reach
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
    pub(crate) fn landing(
        &self,
        document: &PartDocument,
        sketch: usize,
    ) -> Result<Landing, Refusal> {
        let drawing = &document.sketches()[sketch];
        let reach = to_units(document, FALLS_ON);
        let refers_to = match (&self.point, self.x, self.y, &self.on) {
            (Some(name), None, None, None) => PointRef::Existing(names::point(drawing, name)?),
            (None, Some(x), Some(y), on) => {
                let asked = DVec2::new(to_units(document, x), to_units(document, y));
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
