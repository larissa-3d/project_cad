//! What trimming a curve at a place takes out of a drawing, by hand or by
//! command.

use glam::DVec2;
use larissa_sketch::{Element, Sketch};

use crate::history::Operation;

/// The step that takes out the stretch of a curve a place falls in, between the
/// two points sitting on either side of it, or the whole of a curve that closes
/// on itself and carries fewer than two points. Nothing where there is no
/// stretch to take, and for a point.
pub fn trim_at(sketch: &Sketch, index: usize, curve: Element, place: DVec2) -> Option<Operation> {
    match curve {
        Element::Point(_) => None,
        Element::Segment(segment) => {
            let (from, to) = sketch.stretch_at(segment, place)?;
            Some(Operation::Trim {
                sketch: index,
                segment,
                from,
                to,
            })
        }
        Element::Arc(arc) => {
            let (from, to) = sketch.arc_stretch_at(arc, place)?;
            Some(Operation::TrimArc {
                sketch: index,
                arc,
                from,
                to,
            })
        }
        Element::Circle(circle) => Some(Operation::TrimCircle {
            sketch: index,
            circle,
            between: sketch.circle_stretch_at(circle, place),
        }),
        Element::Ellipse(ellipse) => {
            let between = sketch.ellipse_stretch_at(ellipse, place);
            // Naming nothing to cut between says "take the whole of it", which
            // is what a curve carrying fewer than two points asks for. On a
            // stretch a cut already left, it says instead that the place falls
            // outside what is drawn — and taking the whole arc for that would
            // be a cliff.
            if between.is_none() && sketch.ellipse_ends(ellipse).is_some() {
                return None;
            }
            Some(Operation::TrimEllipse {
                sketch: index,
                ellipse,
                between,
            })
        }
    }
}
