//! The fillets and chamfers of a sketch, each with the values it was given,
//! under the names the commands take them by, and the points it offers.

use larissa_part::{Formula, PartDocument};
use larissa_sketch::{CornerCut, CornerCutId, CutPoint, CutShape, CutSide, Element, Sketch};
use serde_json::{Map, Value, json};

use crate::cut_values;
use crate::names::{of_cut, of_cut_point, of_element};

pub(super) fn cuts(document: &PartDocument, sketch: usize) -> Vec<Value> {
    let drawing = &document.sketches()[sketch];
    let drawn = drawing.drawn_cuts();
    drawing
        .live_corner_cuts()
        .map(|(id, cut)| {
            let fits = drawn.iter().any(|drawn| drawn.id == id && drawn.fits);
            let mut said = described(drawing, id, cut, document.scale());
            said.insert("fits".to_string(), json!(fits));
            let formulas = formulas(document, sketch, id, cut);
            if !formulas.is_empty() {
                said.insert("formulas".to_string(), Value::Object(formulas));
            }
            Value::Object(said)
        })
        .collect()
}

fn described(drawing: &Sketch, id: CornerCutId, cut: CornerCut, scale: f64) -> Map<String, Value> {
    let kind = match cut.shape {
        CutShape::Fillet { .. } => "fillet",
        CutShape::Chamfer(_) => "chamfer",
    };
    let points: Vec<Value> = [CutPoint::Centre, CutPoint::First, CutPoint::Second]
        .into_iter()
        .filter_map(|at| drawing.cut_point(id, at).map(|place| (at, place * scale)))
        .map(|(at, place)| json!({"name": of_cut_point(id, at), "x": place.x, "y": place.y}))
        .collect();
    let laid_with: Vec<String> = drawing
        .cuts_grouped_with(id)
        .into_iter()
        .filter(|other| *other != id)
        .map(of_cut)
        .collect();
    let mut said = cut_values::named(cut.shape.each_length(|length| length * scale));
    for (key, value) in [
        ("name", json!(of_cut(id))),
        ("cut", json!(kind)),
        ("corner", json!(of_element(Element::Point(cut.corner)))),
        ("sides", json!(cut.sides.map(side))),
        ("construction", json!(cut.construction)),
        ("points", json!(points)),
        ("laid_with", json!(laid_with)),
    ] {
        said.insert(key.to_string(), value);
    }
    said
}

fn side(side: CutSide) -> String {
    of_element(match side {
        CutSide::Trait(segment) => Element::Segment(segment),
        CutSide::Arc(arc) => Element::Arc(arc),
        CutSide::ArcOfEllipse(ellipse) => Element::Ellipse(ellipse),
    })
}

/// The values that follow the part's variables, as they were written.
fn formulas(
    document: &PartDocument,
    sketch: usize,
    id: CornerCutId,
    cut: CornerCut,
) -> Map<String, Value> {
    let stored = document.sketches()[sketch].cut_written(id);
    let follows = stored.map(|note| {
        note.and_then(|note| Formula::from_stored(&note))
            .is_some_and(|formula| formula.as_number().is_none())
    });
    cut_values::in_order(cut.shape)
        .iter()
        .zip(follows)
        .zip(document.cut_written(sketch, id))
        .filter(|((_, follows), _)| *follows)
        .filter_map(|((name, _), written)| Some((name.to_string(), json!(written?))))
        .collect()
}
