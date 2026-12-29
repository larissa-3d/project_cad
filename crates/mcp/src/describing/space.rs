//! Places and directions of the part's space, as a model reads them.

use glam::DVec3;
use larissa_part::PartDocument;
use serde_json::{Value, json};

/// A direction, or a place already in millimetres.
pub(super) fn vector(at: DVec3) -> Value {
    // Adding nought turns -0.0 to 0.0.
    let at = at + DVec3::ZERO;
    json!({"x": at.x, "y": at.y, "z": at.z})
}

/// How a sketch lies in the part.
pub(crate) fn plane(document: &PartDocument, sketch: usize) -> Value {
    let plane = document.sketches()[sketch].plane;
    json!({
        "origin": vector(plane.origin * document.scale()),
        "x_axis": vector(plane.u),
        "y_axis": vector(plane.v),
        "normal": vector(plane.normal()),
    })
}
