//! How far a curve strays from one of its points: a bound the walls it lies
//! on give, never a sample of it (#1403). A cone met by a cylinder all but
//! along one of its rulings shoots out in a spike no even step need meet.
//!
//! Read along a cone's rulings, a bore's through a ring, or a ring's meridian,
//! a stretch of the curve runs over a known range of one of a wall's two
//! coordinates. Take the strip of that wall over the range, so far either side
//! of the point: the curve starts within it, and leaves it otherwise than by
//! the range's ends only across one of its two sides, where that side would
//! meet the other wall. So a side whose middle stands further from the other wall
//! than the side reaches is never crossed, and the strip holds the stretch.
//! Two walls read as a pair (`pair.rs`) need no strip: their curve never runs
//! faster than a speed their sizes give.

use std::iter::successors;

use glam::DVec2;

use super::pair::Pair;
use super::reading::Reading;
use super::section::Section;
use crate::brep::curve::{Meet, Wall};
use crate::brep::surface::Surface;

/// How many times a strip is doubled in search of sides the other wall
/// stands clear of: past it the stretch is to be halved instead.
const DOUBLINGS: usize = 16;

/// A stretch of a curve on one of its walls.
struct Strip {
    /// The point halfway, in the wall's coordinates.
    at: DVec2,
    /// Which of the two the stretch runs over, and how far either way.
    along: usize,
    half: f64,
    /// How far the stretch's ends stand from the point halfway in the other.
    across: f64,
}

impl Meet {
    /// How far from its point halfway between two parameters the curve may
    /// stand between them, or none where no bound is found: a shorter stretch
    /// may have one. A side stands clear of a wall by more than `eps`.
    pub(crate) fn stray(&self, from: f64, to: f64, eps: f64) -> Option<f64> {
        let (middle, half) = ((from + to) / 2.0, (to - from).abs() / 2.0);
        let strip = |at: [DVec2; 3], along: usize, half: f64| {
            let across = 1 - along;
            let [middle, ends @ ..] = at.map(|at| at[across]);
            Strip {
                at: at[0],
                along,
                half,
                across: ends
                    .map(|end| (end - middle).abs())
                    .into_iter()
                    .fold(0.0, f64::max),
            }
        };
        let read = [middle, from, to];
        if let Some(reading) = self.reading() {
            return match reading {
                Reading::Tube(tube) => strip(
                    read.map(|t| tube.seen_on_the_cylinder(t)[0]),
                    0,
                    half,
                )
                .held(&self.first, &self.second, eps),
                Reading::Spiric(spiric) => strip(
                    read.map(|t| spiric.seen_on_the_torus(t)[0]),
                    1,
                    half,
                )
                .held(&self.second, &self.first, eps),
            };
        }
        if let Some(ruled) = self.ruled() {
            let lap = self.lap(&ruled)?;
            // `|cos t − cos m| ≤ |sin m|·|t − m| + |t − m|²/2`
            let half = lap.span.map_or(half, |[low, high]| {
                (high - low) / 2.0 * (middle.sin().abs() * half + half * half / 2.0)
            });
            return strip(read.map(|t| ruled.local(lap, t)[0]), 0, half).held(
                &self.first,
                &self.second,
                eps,
            );
        }
        let pair = self.pair();
        Some(pair.fastest() * half + pair.rounding)
    }
}

impl Strip {
    /// How far the strip of `wall` holding the stretch reaches from its point
    /// halfway, the least of those tried whose sides `other` stands clear of.
    fn held(&self, wall: &Wall, other: &Wall, eps: f64) -> Option<f64> {
        let (wall, other) = (wall.surface(), other.surface());
        let ran = |at: DVec2, along: usize, by: f64| by * fastest(&wall, at, along);
        let side = |by: f64| {
            let mut at = self.at;
            at[1 - self.along] += by;
            at
        };
        let least = self.across
            + ran(self.at, self.along, self.half) / ran(self.at, 1 - self.along, 1.0)
            + eps;
        successors(Some(2.0 * least), |by| Some(2.0 * by))
            .take(DOUBLINGS)
            .find_map(|by| {
                let sides = [-by, by].map(side);
                let swept = sides.map(|at| ran(at, self.along, self.half));
                let clear = sides
                    .into_iter()
                    .zip(swept)
                    .all(|(at, swept)| other.distance(wall.point(at)).abs() > swept + eps);
                clear.then(|| ran(self.at, 1 - self.along, by) + swept[0].max(swept[1]))
            })
    }
}

/// The most a point of `wall` runs per unit of its first coordinate, or its
/// second, the other kept at `at`'s.
fn fastest(wall: &Surface, at: DVec2, along: usize) -> f64 {
    match (wall, along) {
        (Surface::Cylinder(cylinder), 0) => cylinder.radius,
        (Surface::Cone(cone), 0) => cone.radius_at(at.y).abs(),
        (Surface::Torus(torus), 0) => torus.center.y + torus.radius,
        (Surface::Torus(torus), _) => torus.radius,
        (Surface::Cylinder(_) | Surface::Cone(_), _) => 1.0,
        // No strip is laid on these.
        (Surface::Plane(_) | Surface::Elliptic(_) | Surface::Sphere(_) | Surface::Spline(_), _) => {
            f64::NAN
        }
    }
}

impl Pair {
    /// The most the pair's curve runs per unit of its parameter. Each factor
    /// `√(g + 2l s²)` of a root is no more than `√(g + 2l)` and changes by no
    /// more than `√(l/2)`, `l` the span's half-width; the height changes by no
    /// more than `l`.
    fn fastest(&self) -> f64 {
        let half = (self.high - self.low) / 2.0;
        let root = |gaps: [f64; 2]| {
            let factors = gaps.map(|gap| (gap + 2.0 * half).sqrt());
            (factors[0] + factors[1]) * (half / 2.0).sqrt()
        };
        let across = |section: Section, gaps: [f64; 2]| match section {
            Section::Round => root(gaps),
            Section::Oval { shear, scale } => shear.abs() * half + scale.abs() * root(gaps),
            Section::Ball => (self.d * half).sqrt(),
        };
        let [x, z] = [
            across(self.sections[0], self.x_gaps),
            across(self.sections[1], self.z_gaps),
        ];
        let rise = self
            .slant
            .map_or(z, |slant| (z + x * slant.cos.abs()) / slant.sin.abs());
        x.hypot(half).hypot(rise)
    }
}
