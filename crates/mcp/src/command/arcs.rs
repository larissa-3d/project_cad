//! Arcs, always from the start round to the end, counter-clockwise.

use larissa_part::Files;
use larissa_part::shapes;
use larissa_sketch::construct::circumcentre;
use larissa_sketch::{ArcMode, ArcSoFar, arc_from};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::place::{Landed, Place, Spot};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Draws an arc of a circle by its centre, the place it starts at and the direction it ends in, running counter-clockwise from its start. The end is brought back onto the circle the start fixes, so only its direction from the centre counts; an end given by `point` or held `on` something has to be where the arc ends, and is refused otherwise. A point already at the centre, the start or the end is joined.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawArc {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// The centre of the circle, in millimetres along the sketch's own axes.
    center: Place,
    /// Where the arc starts, which sets the radius. It must differ from the centre.
    start: Place,
    /// A place in the direction the arc ends in, as seen from the centre. It must not lie in the direction of the start.
    end: Place,
    /// Whether the arc only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawArc {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(
                attempt.document(),
                sketch,
                &[&self.center, &self.start, &self.end],
            )?;
            let [center, start, end] = [0, 1, 2].map(|rank| landed.given(rank).at());
            if center.distance(start) < 1e-9 {
                return Err(Refusal::NoRadius);
            }
            let so_far = ArcSoFar {
                places: &[center, start],
                turned: 0.0,
            };
            let drawn = arc_from(ArcMode::ByCenter, so_far, end).ok_or(Refusal::NoSweep)?;
            // An end only pointed at gives a direction. One said by what is there
            // is meant to be stood on, which the arc would not do.
            if self.end.says_what_is_there() && !landed.given(2).is_there(drawn.end) {
                let ends_at = Spot::of(attempt.document(), drawn.end);
                return Err(Refusal::EndsElsewhere(ends_at));
            }
            let laid = shapes::arc(sketch, drawn, self.construction, |place| {
                landed.refer(place)
            });
            attempt.apply(laid)?;
            attempt.shape_drawn_in(sketch)
        })
    }
}

/// Draws an arc through two ends and a third place it passes through, which sets the centre and the radius. It is recorded from whichever end makes the turn counter-clockwise through the third place, whichever end is named first. A point already at an end or at the centre is joined.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DrawArcThrough {
    /// The number of the sketch to draw in.
    sketch: u32,
    /// One end of the arc, in millimetres along the sketch's own axes.
    from: Place,
    /// The other end.
    to: Place,
    /// A place on the curve between the ends. The three must not be aligned.
    through: Place,
    /// Whether the arc only helps to draw: it bounds no area.
    #[serde(default)]
    construction: bool,
}

impl Carried for DrawArcThrough {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let sketch = names::sketch(attempt.document(), self.sketch)?;
            let landed = Landed::of(
                attempt.document(),
                sketch,
                &[&self.from, &self.to, &self.through],
            )?;
            let [from, to, through] = [0, 1, 2].map(|rank| landed.given(rank).at());
            circumcentre(from, to, through).ok_or(Refusal::Aligned)?;
            let so_far = ArcSoFar {
                places: &[from, to],
                turned: 0.0,
            };
            let drawn = arc_from(ArcMode::ByEnds, so_far, through).ok_or(Refusal::Aligned)?;
            let laid = shapes::arc(sketch, drawn, self.construction, |place| {
                landed.refer(place)
            });
            attempt.apply(laid)?;
            attempt.shape_drawn_in(sketch)
        })
    }
}
