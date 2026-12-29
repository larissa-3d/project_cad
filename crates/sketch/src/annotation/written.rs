//! Where a dimension writes its value, said without a view: for whoever names a
//! place on the drawing rather than a pixel on a screen.
//!
//! A value put somewhere is recorded against the geometry alone, and that is
//! the place given here. The few pixels a view then clears its text off the line
//! by are the view's own. A value never put anywhere stands off by pixels only,
//! and is given where a view holding the whole drawing would show it.

use glam::DVec2;

use super::{AnnotationMetrics, Placement};
use crate::constraints::DimensionTarget;
use crate::sketch::{PointId, Sketch};

/// How many pixels the longer side of the drawing covers in the view a value
/// never put anywhere is read in.
const WHOLE_DRAWING_PIXELS: f64 = 500.0;

impl Sketch {
    /// Where the value of a dimension is written, in the sketch's units. That
    /// of a radius or of a diameter is on its line, which stands off nothing.
    pub fn written_at(&self, target: DimensionTarget) -> Option<DVec2> {
        let put_down = self
            .dimension_of(target)
            .is_some_and(|dimension| dimension.offset.is_some());
        let pixel = match put_down || self.turns_about(target).is_some() {
            true => 0.0,
            false => self.bounds().map_or(0.0, |(low, high)| {
                (high - low).max_element() / WHOLE_DRAWING_PIXELS
            }),
        };
        self.placed_at_pixel(target, pixel)
            .map(|placement| placement.text_at)
    }

    /// The offset that writes the value of a dimension at `place`.
    ///
    /// The line of a radius or of a diameter turns about its centre and holds
    /// its value partway along: `place` says which way it points.
    pub fn offset_to_write_at(&self, target: DimensionTarget, place: DVec2) -> Option<DVec2> {
        match self.turns_about(target) {
            Some(center) => Some(place - *self.points().get(center.0)?),
            None => Some(self.placed_at_pixel(target, 0.0)?.offset_to(place)),
        }
    }

    fn placed_at_pixel(&self, target: DimensionTarget, pixel: f64) -> Option<Placement> {
        self.place(target, AnnotationMetrics::at_pixel(pixel, DVec2::ZERO))
    }

    fn turns_about(&self, target: DimensionTarget) -> Option<PointId> {
        match target {
            DimensionTarget::Radius(circle) | DimensionTarget::Diameter(circle) => {
                self.circles().get(circle.0).map(|circle| circle.center)
            }
            DimensionTarget::ArcRadius(arc) => self.arcs().get(arc.0).map(|arc| arc.center),
            _ => None,
        }
    }
}
