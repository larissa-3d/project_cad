//! What a click of the measure tool reads off the part while no sketch is
//! open, on the part's whole body, said in the top bar; a mesh has nothing to
//! read, and says so. A face reads its area.
//! A vertex or an edge picked first waits for a second, an edge reading its
//! length at once; the second, vertex or edge, reads the shortest distance
//! between the two and ends the measure, the next click starting another.
//! Like a sketch's reading, it writes nothing, and hands back `false` on every
//! path.

mod under_the_hand;

use larissa_solid::Element;

use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::wording::measure::{OfThePart, of_the_part};
use under_the_hand::{Picked, under_the_hand};

pub(in crate::screens::viewport::input) fn read_the_part(
    state: &mut ViewportState,
    context: &mut SketchContext<'_>,
    clicked: bool,
    (pointer, rect): (egui::Pos2, egui::Rect),
) -> bool {
    if !clicked || context.editor.tool != Tool::Measure {
        return false;
    }
    let body = context.document.body();
    if body.is_mesh() {
        context.editor.message = Some(context.lang.t("measure.mesh_has_no_faces"));
        return false;
    }
    let scale = context.document.scale();
    let drawn = (&*context.editor, &*context.document);
    let read = match under_the_hand(state, drawn, pointer, rect) {
        None => return false,
        Some(Picked::Face(face)) => {
            state.measured_first = None;
            body.area_of(face)
                .map(|area| OfThePart::Area(area * scale * scale))
        }
        Some(Picked::Element(picked)) => match state.measured_first.take() {
            Some(first) => body
                .distance_between(&first, &picked)
                .map(|distance| OfThePart::Distance(distance * scale)),
            None => {
                let length = match &picked {
                    Element::Edge(edge) => body.length_of(edge),
                    Element::Vertex(_) => None,
                };
                state.measured_first = Some(picked);
                length.map(|length| OfThePart::Length(length * scale))
            }
        },
    };
    let (unit, figures) = (state.config.unit, state.config.measure_figures);
    context.editor.message = Some(match read {
        Some(read) => of_the_part(context.lang, read, unit, figures),
        None => context.lang.t("sketch.point_at_what_to_measure"),
    });
    false
}
