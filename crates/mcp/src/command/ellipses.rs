//! Ellipses, whole or half.

use larissa_part::Files;
use larissa_part::shapes;
use larissa_sketch::{EllipseMode, ellipse_from};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::place::{Landed, Place};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Draws a whole ellipse by its centre, the end of its first axis and how far its second axis reaches. Both axes are laid with it as construction lines, named in the report. A centre or an axis end laid on a point already there joins it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawEllipse {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// The centre, in millimetres along the sketch's own axes.
    center: Place,
    /// One end of the first axis, which sets its direction and half-length. It must differ from the centre.
    first_end: Place,
    /// A place whose distance from the first axis, whichever side, is the second half-axis. It must not lie on the first axis.
    reach: Place,
    /// Whether the ellipse only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawEllipse {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(
                attempt.document(),
                sketch,
                &[&self.center, &self.first_end, &self.reach],
            )?;
            let [center, first_end, reach] = [0, 1, 2].map(|rank| landed.given(rank).at());
            let drawn = ellipse_from(EllipseMode::ByCentre, &[center, first_end], reach)
                .ok_or(Refusal::NoAxis)?;
            let laid = shapes::ellipse(
                sketch,
                EllipseMode::ByCentre,
                drawn,
                reach,
                self.construction,
                |place| landed.refer(place),
            );
            attempt.apply(laid)?;
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}

/// Draws half an ellipse by the two ends of its first axis and a rise: the half on the side of the first axis the rise falls on. The centre is the middle of the first axis. An end laid on a point already there joins it.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawHalfEllipse {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// One end of the first axis, in millimetres along the sketch's own axes.
    first_from: Place,
    /// The other end of the first axis.
    first_to: Place,
    /// A place on the side of the first axis the half is drawn on. Its distance from the axis is how far the curve rises. It must not lie on the axis.
    rise: Place,
    /// Whether the ellipse only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawHalfEllipse {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(
                attempt.document(),
                sketch,
                &[&self.first_from, &self.first_to, &self.rise],
            )?;
            let [from, to, rise] = [0, 1, 2].map(|rank| landed.given(rank).at());
            let drawn =
                ellipse_from(EllipseMode::ByEnds, &[from, to], rise).ok_or(Refusal::NoAxis)?;
            let laid = shapes::ellipse(
                sketch,
                EllipseMode::ByEnds,
                drawn,
                rise,
                self.construction,
                |place| landed.refer(place),
            );
            attempt.apply(laid)?;
            Ok(Report::making(attempt.drawn_in(sketch)?))
        })
    }
}
