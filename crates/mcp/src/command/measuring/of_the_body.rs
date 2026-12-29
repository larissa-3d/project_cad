//! What is measured of the matter: an edge, a face, or the way between two
//! corners or edges.

use larissa_part::PartDocument;
use larissa_solid::Element;
use serde_json::{Value, json};

use crate::body_names::{self, Named};
use crate::describing::vector;
use crate::refusal::Refusal;

pub(super) fn read(document: &PartDocument, of: &[String]) -> Result<Value, Refusal> {
    let (bodies, scale) = (document.bodies(), document.scale());
    if !(1..=2).contains(&of.len()) {
        return Err(Refusal::OneOrTwo);
    }
    let named = of
        .iter()
        .map(|name| body_names::named(bodies, name))
        .collect::<Result<Vec<_>, _>>()?;
    let unread = || Refusal::NothingRead(of.join(", "));
    match named.as_slice() {
        [Named::Face(body, face)] => {
            let body = &bodies[*body];
            let area = body.area_of(*face).ok_or_else(unread)?;
            Ok(json!({
                "area": area * scale * scale,
                "perimeter": body.perimeter_of(*face).map(|round| round * scale),
            }))
        }
        [Named::Face(..), _] => Err(Refusal::FaceAlone(of[0].clone())),
        [_, Named::Face(..)] => Err(Refusal::FaceAlone(of[1].clone())),
        [Named::Element(body, Element::Edge(edge))] => {
            let length = bodies[*body].length_of(edge).ok_or_else(unread)?;
            Ok(json!({"length": length * scale}))
        }
        [one, other] if one == other => Err(Refusal::MeasuredTwice(of[0].clone())),
        [Named::Element(one_of, one), Named::Element(other_of, other)] => {
            let (from, to) = bodies[*one_of]
                .nearest_points_to(one, &bodies[*other_of], other)
                .ok_or_else(unread)?;
            Ok(json!({
                "distance": from.distance(to) * scale,
                "from": vector(from * scale),
                "to": vector(to * scale),
                "along": vector((to - from).abs() * scale),
            }))
        }
        _ => Err(Refusal::MeasuredAlone(of[0].clone())),
    }
}
