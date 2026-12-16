//! What the measure tool does on a 3D body while no sketch is open, imported
//! or of one's own, read on the body drawn — the part as the history is read
//! back, its volumes hidden or not, a section reading the whole of its faces:
//! it lights what is under the hand, and a click measures it, written in the
//! view rather than in the top bar, which keeps the tool's prompt. A face
//! writes its area where it was clicked. A vertex or an edge picked first
//! waits for a second, an edge writing its length at its middle at once; the
//! second, vertex or edge, writes the shortest distance between the two at the
//! middle of the line joining their nearest points, and ends the measure, the
//! next click starting another; each is listed for the tool's palette. A mesh
//! has nothing to measure, and says so. Like a sketch's reading, it writes
//! nothing in the part, and hands back `false` on every path.

mod under_the_hand;

use larissa_part::PartDocument;
use larissa_solid::Element;

use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::screens::viewport::part_measure::{Under, Written, measured};
use crate::wording::measure::{OfThePart, of_the_part};
use under_the_hand::under_the_hand;

pub(in crate::screens::viewport::input) fn read_the_part(
    state: &mut ViewportState,
    context: &mut SketchContext<'_>,
    clicked: bool,
    (pointer, rect): (egui::Pos2, egui::Rect),
) -> bool {
    let document: &PartDocument = context.document;
    if context.editor.tool != Tool::Measure {
        return false;
    }
    if document.body().is_mesh() {
        if clicked {
            context.editor.message = Some(context.lang.t("measure.mesh_has_no_faces"));
        }
        return false;
    }
    let shown = state.part_shown(document);
    let body = measured(shown.as_deref(), document);
    let drawn = (&*context.editor, document);
    state.part_measure.lit = under_the_hand(state, drawn, body, (pointer, rect));
    let (Some(picked), true) = (state.part_measure.lit.as_ref(), clicked) else {
        return false;
    };
    let element = match picked {
        Under::Face { face, at, .. } => Err((*face, *at)),
        Under::Vertex { name, .. } => Ok(Element::Vertex(name.clone())),
        Under::Edge(name) => Ok(Element::Edge(name.clone())),
    };
    let (unit, figures) = (state.config.unit, state.config.measure_figures);
    let written = |read, at, between| Written {
        text: of_the_part(context.lang, read, unit, figures),
        at,
        between,
    };
    let measure = &mut state.part_measure;
    measure.written = match (element, measure.first.take()) {
        (Err((face, at)), _) => body
            .area_of(face)
            .map(|area| written(OfThePart::Area(area), at, None)),
        (Ok(element), Some(first)) => {
            body.nearest_points_between(&first, &element)
                .map(|(one, other)| {
                    let apart = OfThePart::Distance(one.distance(other));
                    written(apart, (one + other) / 2.0, Some([one, other]))
                })
        }
        (Ok(element), None) => {
            let length = match &element {
                Element::Edge(edge) => body.length_of(edge).zip(body.middle_of(edge)),
                Element::Vertex(_) => None,
            };
            measure.first = Some(element);
            length.map(|(length, middle)| written(OfThePart::Length(length), middle, None))
        }
    };
    measure
        .listed
        .extend(measure.written.iter().map(|written| written.text.clone()));
    false
}
