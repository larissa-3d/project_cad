//! Places and directions of the part's space, as a model reads them.

use glam::DVec3;
use larissa_part::PartDocument;
use larissa_sketch::WorkPlane;
use serde_json::{Value, json};

/// A direction, or a place already in millimetres.
pub(crate) fn vector(at: DVec3) -> Value {
    // Adding nought turns -0.0 to 0.0.
    let at = at + DVec3::ZERO;
    json!({"x": at.x, "y": at.y, "z": at.z})
}

/// How a sketch lies in the part.
pub(crate) fn plane(document: &PartDocument, sketch: usize) -> Value {
    lies(&document.sketches()[sketch].plane, document.scale())
}

/// How a plane lies in the part.
pub(super) fn lies(plane: &WorkPlane, scale: f64) -> Value {
    json!({
        "origin": vector(plane.origin * scale),
        "x_axis": vector(plane.u),
        "y_axis": vector(plane.v),
        "normal": vector(plane.normal()),
    })
}
