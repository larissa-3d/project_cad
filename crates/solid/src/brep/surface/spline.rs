//! A free-form surface, held as the file it came from wrote it.

mod sound;

use std::sync::{Arc, OnceLock};

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

use crate::brep::Declined;
use crate::brep::knots::bent::Bent;
use crate::brep::knots::{Broken, Foot, Pieces, Written, solved};

/// A B-spline patch: `counts[0]` rows of `counts[1]` poles, row by row, each
/// knot with how many times it counts, and weights where it is rational.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WrittenSurface {
    pub degrees: [usize; 2],
    pub counts: [usize; 2],
    pub poles: Vec<DVec3>,
    pub weights: Option<Vec<f64>>,
    pub knots: [Vec<(f64, usize)>; 2],
}

/// A [`WrittenSurface`] the kernel can read: it has a normal everywhere, which
/// turns nowhere by a jump, and it is open. A clone shares it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "WrittenSurface", into = "WrittenSurface")]
pub struct SplineSurface(Arc<Patch>);

#[derive(Debug)]
struct Patch {
    written: WrittenSurface,
    pieces: Pieces,
    /// Found by the first drawing.
    bent: OnceLock<Bent>,
}

impl TryFrom<WrittenSurface> for SplineSurface {
    type Error = Broken;

    fn try_from(written: WrittenSurface) -> Result<SplineSurface, Broken> {
        if written.degrees.contains(&0) {
            return Err(Broken::Malformed);
        }
        let (pieces, slack) = Pieces::of(&Written {
            degrees: written.degrees,
            counts: written.counts,
            poles: &written.poles,
            weights: written.weights.as_deref(),
            knots: written.knots.each_ref().map(Vec::as_slice),
        })?;
        sound::checked(&pieces, &slack)?;
        Ok(SplineSurface(Arc::new(Patch {
            written,
            pieces,
            bent: OnceLock::new(),
        })))
    }
}

impl From<SplineSurface> for WrittenSurface {
    fn from(patch: SplineSurface) -> WrittenSurface {
        patch.written().clone()
    }
}

impl PartialEq for SplineSurface {
    fn eq(&self, other: &SplineSurface) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.written() == other.written()
    }
}

impl SplineSurface {
    pub fn written(&self) -> &WrittenSurface {
        &self.0.written
    }

    pub fn point(&self, at: DVec2) -> DVec3 {
        self.0.pieces.at(at.to_array())[0]
    }

    /// How fast the point runs with each parameter.
    pub fn tangents(&self, at: DVec2) -> [DVec3; 2] {
        let [_, first, second] = self.0.pieces.at(at.to_array());
        [first, second]
    }

    pub fn normal(&self, at: DVec2) -> DVec3 {
        let [first, second] = self.tangents(at);
        first.cross(second).normalize()
    }

    /// The foot of `point` where the patch comes within `within` of it, proven
    /// to be the nearest to a billionth of a millimetre; [`Declined::Unproven`]
    /// where the proof runs out.
    pub fn nearest(&self, point: DVec3, within: f64) -> Result<Option<Foot>, Declined> {
        self.nearest_in(point, within, &mut self.pieces().boxes())
    }

    /// The same, the boxes looked at taken off those left.
    pub fn nearest_in(
        &self,
        point: DVec3,
        within: f64,
        boxes: &mut usize,
    ) -> Result<Option<Foot>, Declined> {
        match self.0.pieces.nearest(point, within, boxes) {
            (foot, true) => Ok(foot.filter(|foot| foot.distance <= within)),
            (_, false) => Err(Declined::Unproven),
        }
    }

    /// Whether no side of the patch is a single point and no two opposite ones
    /// are one, where two places are one within `eps`.
    pub fn open_within(&self, eps: f64) -> Result<(), Broken> {
        sound::open(self.pieces(), eps.max(self.pieces().hair()))
    }

    /// The place the patch comes nearest `point` by from `at`, Newton's method
    /// going down to it: the nearest of all only where `at` is near it.
    pub fn near(&self, point: DVec3, at: DVec2) -> DVec2 {
        self.0.pieces.near(point, at)
    }

    /// The polynomial pieces the patch is made of.
    pub fn pieces(&self) -> &Pieces {
        &self.0.pieces
    }

    pub fn bent(&self) -> &Bent {
        self.0.bent.get_or_init(|| Bent::of(&self.0.pieces))
    }

    /// How fast the parameters of the foot run while the point `at` is the foot
    /// of moves at `speed`.
    pub fn pace(&self, at: DVec2, speed: DVec3) -> DVec2 {
        solved(self.tangents(at), speed)
    }

    /// Those of the nearest foot found, proven or not.
    pub fn parameters(&self, point: DVec3) -> DVec2 {
        self.0.pieces.parameters(point)
    }

    /// To the nearest foot found, proven or not, on the side of its normal.
    /// Past the border the side means nothing.
    pub fn distance(&self, point: DVec3) -> f64 {
        let at = self.parameters(point);
        let off = point - self.point(at);
        if off.dot(self.normal(at)) < 0.0 {
            -off.length()
        } else {
            off.length()
        }
    }
}

#[cfg(test)]
mod tests;
