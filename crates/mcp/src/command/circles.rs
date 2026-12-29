//! Circles, whichever way they are pointed at.

use glam::DVec2;
use larissa_part::Files;
use larissa_part::shapes::{self, Drawn};
use larissa_sketch::construct::circumcentre;
use larissa_sketch::{CircleMode, Found, SegmentId, Sketch, circle_from};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::ceilings::within_reach;
use crate::names;
use crate::place::{Landed, Place};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Draws a circle by its centre and its radius. A point of its rim is kept at the centre's right, so the circle can be grabbed and resized by it. A centre laid on a point already there joins it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawCircle {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// The centre, in millimetres along the sketch's own axes.
    center: Place,
    /// The radius in millimetres, above zero.
    radius: f64,
    /// Whether the circle only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawCircle {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let document = attempt.document();
            let landed = Landed::of(document, sketch, &[&self.center])?;
            let center = landed.given(0).at();
            within_reach(self.radius)?;
            let found = circle_from(
                CircleMode::Center,
                &[center],
                &[],
                center,
                Some(self.radius * 2.0),
                document.scale(),
            )
            .ok_or(Refusal::NoRadius)?;
            let drawn = Drawn {
                mode: CircleMode::Center,
                found,
                places: &[center],
                cursor: center,
            };
            let laid = shapes::circle(
                &document.sketches()[sketch],
                sketch,
                drawn,
                &[],
                self.construction,
                |place| landed.refer(place),
            );
            for step in laid {
                attempt.apply(step)?;
            }
            attempt.shape_drawn_in(sketch)
        })
    }
}

/// Draws a circle through places it keeps as points of its rim: two places that are the ends of a diameter, or three places the circle passes through. A place laid on a point already there joins it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawCircleThrough {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// Two places, the ends of a diameter, or three places on the rim, in millimetres along the sketch's own axes. Three must not be aligned.
    points: Vec<Place>,
    /// Whether the circle only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawCircleThrough {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let document = attempt.document();
            if !(2..=3).contains(&self.points.len()) {
                return Err(Refusal::NotTwoOrThree {
                    what: "places",
                    got: self.points.len(),
                });
            }
            let landed = Landed::of(document, sketch, &self.points.iter().collect::<Vec<_>>())?;
            let places: Vec<DVec2> = (0..self.points.len())
                .map(|rank| landed.given(rank).at())
                .collect();
            let (mode, kept, cursor) = match places[..] {
                [first, second] => (CircleMode::TwoPoints, vec![first], second),
                [first, second, third] => (
                    CircleMode::ThreePoints,
                    vec![first, second],
                    circumcentre(first, second, third).ok_or(Refusal::Aligned)?,
                ),
                _ => return Err(Refusal::Aligned),
            };
            let found = circle_from(mode, &kept, &[], cursor, None, document.scale())
                .ok_or(Refusal::NoRadius)?;
            // Every place given stays on the rim: a third is a place it passes
            // through, where the tool's own three-point circle takes a centre.
            let rim = match mode {
                CircleMode::ThreePoints => &places,
                _ => &kept,
            };
            let drawn = Drawn {
                mode,
                found,
                places: rim,
                cursor,
            };
            let laid = shapes::circle(
                &document.sketches()[sketch],
                sketch,
                drawn,
                &[],
                self.construction,
                |place| landed.refer(place),
            );
            for step in laid {
                attempt.apply(step)?;
            }
            attempt.shape_drawn_in(sketch)
        })
    }
}

/// Draws a circle tangent to two lines or to three, each tangency a rule that holds it. Three lines settle the one circle inscribed between them. Two lines leave four circles, and `near` says which is meant. A circle of a given radius between two lines slides along their bisector.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawTangentCircle {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// The names of two or three lines of the sketch, such as "line 1".
    tangent_to: Vec<String>,
    /// With two lines, a place close to the circle meant, which is the nearest to it. Required with two lines, and left out with three.
    near: Option<Place>,
    /// With two lines, the radius in millimetres, above zero: the circle of that size nearest `near`. Left out, the circle through `near`.
    radius: Option<f64>,
    /// Whether the circle only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawTangentCircle {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let document = attempt.document();
            if !(2..=3).contains(&self.tangent_to.len()) {
                return Err(Refusal::NotTwoOrThree {
                    what: "lines",
                    got: self.tangent_to.len(),
                });
            }
            let drawing = &document.sketches()[sketch];
            let touched = self
                .tangent_to
                .iter()
                .map(|name| names::segment(drawing, name))
                .collect::<Result<Vec<SegmentId>, _>>()?;
            let landed = Landed::of(document, sketch, &self.near.iter().collect::<Vec<_>>())?;
            let near = self.near.as_ref().map(|_| landed.given(0).at());
            let (mode, found, cursor) =
                self.circle_touching(drawing, document.scale(), &touched, near)?;
            let drawn = Drawn {
                mode,
                found,
                places: &[],
                cursor,
            };
            let laid = shapes::circle(
                drawing,
                sketch,
                drawn,
                &touched,
                self.construction,
                |place| landed.refer(place),
            );
            for step in laid {
                attempt.apply(step)?;
            }
            attempt.shape_drawn_in(sketch)
        })
    }
}

impl DrawTangentCircle {
    /// Which circle the lines and `near` mean, and the place it was pointed at.
    fn circle_touching(
        &self,
        drawing: &Sketch,
        scale: f64,
        touched: &[SegmentId],
        near: Option<DVec2>,
    ) -> Result<(CircleMode, Found, DVec2), Refusal> {
        if (1..touched.len()).any(|rank| touched[..rank].contains(&touched[rank])) {
            return Err(Refusal::NoTangentCircle);
        }
        let lines: Vec<_> = touched
            .iter()
            .map(|segment| drawing.endpoints(*segment))
            .collect();
        let (mode, cursor, diameter) = match (touched.len(), near) {
            (3, None) if self.radius.is_none() => (CircleMode::ThreeTangents, DVec2::ZERO, None),
            (3, _) => return Err(Refusal::SettledByThree),
            (_, None) => return Err(Refusal::NoNear),
            (_, Some(near)) => (CircleMode::TwoTangents, near, self.radius.map(|r| r * 2.0)),
        };
        if diameter.is_some_and(|diameter| diameter <= 0.0) {
            return Err(Refusal::NoRadius);
        }
        self.radius.map(within_reach).transpose()?;
        let found = circle_from(mode, &[], &lines, cursor, diameter, scale)
            .ok_or(Refusal::NoTangentCircle)?;
        Ok((mode, found, cursor))
    }
}
