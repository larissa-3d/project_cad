//! What dragging an ellipse by its curve asks for.

use larissa_sketch::EllipseId;
use serde::{Deserialize, Serialize};

/// The ellipse scaled whole about its centre, until its first axis reaches
/// `reach` from it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EllipseResize {
    pub sketch: usize,
    pub ellipse: EllipseId,
    pub reach: f64,
}
