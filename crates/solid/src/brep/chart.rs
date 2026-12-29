//! Where the chart of a ring may be cut and a ball have its poles, so that no
//! edge lying on either runs there: asked by a boolean of what it lays on one
//! (`combine/seamed.rs`, `combine/charted.rs`), and by a body read from a file
//! of the edges written on it (`listed/charted.rs`). Both give a ball the
//! poles that stand furthest from the circles on it ([`clearest`]), each
//! among the axes it offers and by the room it asks of them.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::curve::{Circle, Curve, Meet, Wall};
use super::surface::{Sphere, Surface, Torus};
use super::topology::{Body, FaceId};

/// Places along a loop a cylinder bores a torus's tube along that the angle
/// along the meridian is read at.
const PLACES: usize = 64;

impl Torus {
    /// The torus with its chart cut at the angle `cut` along the meridian.
    pub(super) fn cut_at(self, cut: f64) -> Torus {
        let seam = cut + PI;
        Torus {
            seam: seam - TAU * (seam / TAU).round(),
            ..self
        }
    }

    /// Whether the angle `angle` along the meridian lies on the chart's cut, or
    /// within `hair` of it.
    pub(super) fn on_the_cut(&self, angle: f64, hair: f64) -> bool {
        let cut = self.seam + PI;
        ((angle - cut + PI).rem_euclid(TAU) - PI).abs() <= hair / self.radius
    }

    /// Whether the angles of `span`, each within half a turn of the one before
    /// it, run within `hair` of the angle `at` along the meridian or
    /// over it.
    pub(super) fn runs_over(&self, span: &[f64], at: f64, hair: f64) -> bool {
        let room = hair / self.radius;
        let low = span.iter().copied().fold(f64::INFINITY, f64::min) - room;
        let high = span.iter().copied().fold(f64::NEG_INFINITY, f64::max) + room;
        low + (at - low).rem_euclid(TAU) <= high
    }

    /// The angles along the meridian of the stretch of `curve`, one lying on
    /// the torus, from `from` to `to`, at [`PLACES`] even places along it, each
    /// within half a turn of the one before.
    pub(super) fn spanned(&self, curve: &Curve, [from, to]: [f64; 2]) -> Vec<f64> {
        let mut angles: Vec<f64> = Vec::with_capacity(PLACES + 1);
        for place in 0..=PLACES {
            let t = from + (to - from) * place as f64 / PLACES as f64;
            let raw = self.parameters(curve.point(t)).y;
            angles.push(match angles.last() {
                Some(last) => raw + TAU * ((last - raw) / TAU).round(),
                None => raw,
            });
        }
        angles
    }

    /// The angles of [`Torus::spanned`] along a stretch of `meet`, the curve a
    /// cylinder bores the tube along; none of one winding round the tube,
    /// which crosses the cut wherever it is, a plane's oval at a slant.
    pub(super) fn bored(&self, meet: &Meet, stretch: [f64; 2]) -> Option<Vec<f64>> {
        let angles = self.spanned(&Curve::Meet(*meet), stretch);
        let low = angles.iter().copied().fold(f64::INFINITY, f64::min);
        let high = angles.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (high - low < PI).then_some(angles)
    }
}

/// The bands `angles` part a turn into, each its width and its middle.
pub(super) fn bands(mut angles: Vec<f64>) -> impl Iterator<Item = (f64, f64)> {
    angles.sort_by(f64::total_cmp);
    angles.dedup();
    (0..angles.len()).map(move |at| {
        let next = angles.get(at + 1).copied().unwrap_or(angles[0] + TAU);
        (next - angles[at], (angles[at] + next) / 2.0)
    })
}

/// The middle of the widest of `bands`.
pub(super) fn widest(bands: impl Iterator<Item = (f64, f64)>) -> Option<f64> {
    bands
        .max_by(|one, other| one.0.total_cmp(&other.0))
        .map(|(_, middle)| middle)
}

/// Each of `curves` a cylinder bores a ring's tube along read in the chart
/// that ring is cut at among `surfaces`.
pub(super) fn followed(curves: &mut [Curve], surfaces: &[Surface], eps: f64) {
    for curve in curves {
        let Curve::Meet(meet) = curve else {
            continue;
        };
        let (Wall::Cylinder(_), Wall::Torus(ring)) = (meet.first, meet.second) else {
            continue;
        };
        let cut = surfaces.iter().find_map(|surface| match surface {
            Surface::Torus(torus) if meet.own(&Wall::Torus(*torus), eps) == Some(false) => {
                Some(torus.seam)
            }
            _ => None,
        });
        if let Some(seam) = cut {
            meet.second = Wall::Torus(Torus { seam, ..ring });
        }
    }
}

/// The curves of the edges bounding `faces` of `body`.
pub(super) fn edged<'a>(body: &'a Body, faces: &'a [FaceId]) -> impl Iterator<Item = &'a Curve> {
    faces
        .iter()
        .flat_map(|&face| body.face(face).loops.iter().flatten())
        .map(|coedge| body.curve(body.edge(coedge.edge).curve))
}

/// Whether every one of `curves` is a circle standing clear of the poles of
/// `sphere`.
pub(super) fn off_the_poles<'a>(
    sphere: &Sphere,
    mut curves: impl Iterator<Item = &'a Curve>,
    eps: f64,
) -> bool {
    curves.all(|curve| match curve {
        Curve::Circle(circle) => !sphere.through_a_pole(circle, eps),
        Curve::Line(_) | Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => false,
    })
}

/// `sphere` read about the one of `axes` whose poles stand furthest from
/// `circles`, those it has for latitudes there aside, among the readings
/// `fits` takes; none where it takes none.
pub(super) fn clearest(
    sphere: &Sphere,
    circles: &[Circle],
    axes: impl Iterator<Item = DVec3>,
    eps: f64,
    fits: impl Fn(&Sphere) -> bool,
) -> Option<Sphere> {
    let clear = |about: &Sphere| {
        (circles.iter())
            .filter(|circle| !about.holds(circle, eps))
            .map(|circle| about.gap_to_a_pole(circle))
            .fold(f64::INFINITY, f64::min)
    };
    axes.map(|axis| sphere.about(axis))
        .filter(fits)
        .max_by(|one, other| clear(one).total_cmp(&clear(other)))
}
