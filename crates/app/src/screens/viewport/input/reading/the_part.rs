//! What the measure tool does on a 3D body while no sketch is open, imported
//! or of one's own, read on the body drawn — the part as the history is read
//! back, its volumes hidden or not, a section reading the whole of its faces:
//! it lights what is under the hand, and a click measures it, written in the
//! view rather than in the top bar, which keeps the tool's prompt. A face
//! writes its area where it was clicked. A vertex or an edge picked first
//! waits for a second, an edge writing its length at its middle at once; the
//! second, vertex or edge, writes the shortest distance between the two at the
//! middle of the line joining their nearest points, and ends the measure, the
//! next click starting another; what each read the tool's palette shows. Of a
//! part of several bodies, each pick is read on its own body, and a distance
//! may run from one body to another. A mesh has nothing to measure, and says
//! so. Like a sketch's reading, it writes nothing in the part, and hands back
//! `false` on every path.

mod under_the_hand;

use larissa_part::PartDocument;
use larissa_solid::Element;

use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::screens::viewport::part_measure::{Reading, Under, Written, measured, of_a_mesh};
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
    if of_a_mesh(document) {
        if clicked {
            context.editor.message = Some(context.lang.t("measure.mesh_has_no_faces"));
        }
        return false;
    }
    let shown = state.part_shown(document);
    let bodies = measured(shown.as_deref(), document);
    let drawn = (&*context.editor, document);
    let under = under_the_hand(state, drawn, bodies, (pointer, rect));
    state.part_measure.light(under);
    let (Some(picked), true) = (state.part_measure.lit.as_ref(), clicked) else {
        return false;
    };
    let rank = state.part_measure.lit_on;
    let named = picked.named(rank);
    let element = match picked {
        Under::Face { face, at, .. } => Err((*face, *at)),
        Under::Vertex { name, .. } => Ok(Element::Vertex(name.clone())),
        Under::Edge(name) => Ok(Element::Edge(name.clone())),
    };
    let Some(body) = bodies.get(rank) else {
        return false;
    };
    let measure = &mut state.part_measure;
    if element.is_err() || measure.first.is_none() {
        measure.picked.clear();
    }
    measure.picked.push(named);
    let read = match (element, measure.first.take()) {
        (Err((face, at)), _) => body.area_of(face).map(|area| {
            let perimeter = body.perimeter_of(face);
            (Reading::Face { area, perimeter }, at)
        }),
        (Ok(element), Some((first_s, first))) => (bodies.get(first_s))
            .and_then(|first_s| first_s.nearest_points_to(&first, body, &element))
            .map(|(one, other)| (Reading::Distance([one, other]), (one + other) / 2.0)),
        (Ok(element), None) => {
            let length = match &element {
                Element::Edge(edge) => body.length_of(edge).zip(body.middle_of(edge)),
                Element::Vertex(_) => None,
            };
            measure.first = Some((rank, element));
            length.map(|(length, middle)| (Reading::Length(length), middle))
        }
    };
    let (unit, figures) = (state.config.unit, state.config.measure_figures);
    let measure = &mut state.part_measure;
    measure.reading = read.map(|(reading, _)| reading);
    measure.written = read.map(|(reading, at)| {
        let (said, between) = match reading {
            Reading::Length(length) => (OfThePart::Length(length), None),
            Reading::Distance([one, other]) => {
                (OfThePart::Distance(one.distance(other)), Some([one, other]))
            }
            Reading::Face { area, perimeter } => (OfThePart::Face { area, perimeter }, None),
        };
        let text = of_the_part(context.lang, said, unit, figures);
        Written { text, at, between }
    });
    false
}
