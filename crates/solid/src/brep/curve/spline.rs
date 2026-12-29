//! A free-form curve, held as the file it came from wrote it.

use std::sync::Arc;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::brep::knots::{Broken, Pieces, Written};

/// A B-spline curve: `poles.len()` poles, each knot with how many times it
/// counts, and weights where it is rational.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WrittenCurve {
    pub degree: usize,
    pub poles: Vec<DVec3>,
    pub weights: Option<Vec<f64>>,
    pub knots: Vec<(f64, usize)>,
}

/// A [`WrittenCurve`] the kernel can read. A clone shares it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "WrittenCurve", into = "WrittenCurve")]
pub struct SplineCurve(Arc<Path>);

#[derive(Debug)]
struct Path {
    written: WrittenCurve,
    pieces: Pieces,
}

impl TryFrom<WrittenCurve> for SplineCurve {
    type Error = Broken;

    fn try_from(written: WrittenCurve) -> Result<SplineCurve, Broken> {
        if written.degree == 0 {
            return Err(Broken::Malformed);
        }
        let (pieces, _) = Pieces::of(&Written {
            degrees: [written.degree, 0],
            counts: [written.poles.len(), 1],
            poles: &written.poles,
            weights: written.weights.as_deref(),
            knots: [&written.knots, &[(0.0, 1), (1.0, 1)]],
        })?;
        if pieces.extent() <= pieces.hair() {
            return Err(Broken::Empty);
        }
        Ok(SplineCurve(Arc::new(Path { written, pieces })))
    }
}

impl From<SplineCurve> for WrittenCurve {
    fn from(curve: SplineCurve) -> WrittenCurve {
        curve.written().clone()
    }
}

impl PartialEq for SplineCurve {
    fn eq(&self, other: &SplineCurve) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.written() == other.written()
    }
}

impl SplineCurve {
    pub fn written(&self) -> &WrittenCurve {
        &self.0.written
    }

    pub fn point(&self, t: f64) -> DVec3 {
        self.0.pieces.at([t, 0.0])[0]
    }

    pub fn derivative(&self, t: f64) -> DVec3 {
        self.0.pieces.at([t, 0.0])[1]
    }

    pub fn parameter(&self, point: DVec3) -> f64 {
        self.0.pieces.parameters(point).x
    }
}

#[cfg(test)]
mod tests;
