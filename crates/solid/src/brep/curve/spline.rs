//! A free-form curve, held as the file it came from wrote it.

use std::sync::Arc;

use glam::{DVec3, Vec4Swizzles};
use serde::{Deserialize, Serialize};

use crate::brep::knots::{Broken, Piece, Pieces, Whole, Written, furthest};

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

    /// The pole every piece is told from.
    pub fn origin(&self) -> DVec3 {
        self.0.pieces.origin
    }

    /// The polynomial pieces of the stretch from `from` to `to`, the first and
    /// the last cut there.
    pub fn between(&self, from: f64, to: f64) -> Vec<Piece> {
        (self.0.pieces.held.iter())
            .filter(|piece| piece.spans[0][0] < to && piece.spans[0][1] > from)
            .map(|piece| {
                let [[start, end], other] = piece.spans;
                let [low, high] = [start.max(from), end.min(to)];
                let mut net = piece.net.clone();
                if high < end {
                    [net, _] = net.parted(0, (high - start) / (end - start));
                }
                if low > start {
                    [_, net] = net.parted(0, (low - start) / (high - start));
                }
                Piece::of([[low, high], other], net)
            })
            .collect()
    }

    /// Where the stretch goes furthest either way along each axis: at a knot,
    /// where it may turn a corner, or between two.
    pub fn furthest(&self, from: f64, to: f64) -> Vec<DVec3> {
        let pieces = self.between(from.min(to), from.max(to));
        let knots: Vec<DVec3> = (pieces.iter())
            .flat_map(|piece| [piece.net.at([0.0, 0.0]), piece.net.at([1.0, 0.0])])
            .map(|place| place.xyz() / place.w)
            .collect();
        (DVec3::AXES.into_iter().flat_map(|axis| [axis, -axis]))
            .filter_map(|way| {
                let knot = (knots.iter().copied())
                    .max_by(|&one, &other| way.dot(one).total_cmp(&way.dot(other)))?;
                furthest(&pieces, way, way.dot(knot), &Whole).or(Some(knot))
            })
            .map(|point| point + self.origin())
            .collect()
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
