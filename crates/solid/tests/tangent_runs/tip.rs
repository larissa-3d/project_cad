//! Outlines whose run of tangent edges ends at a sharp corner, where two of
//! its lines meet: what such a tip changes of the closed forms, and the edge a
//! blend of the whole run leaves there, on the plane halving the corner.

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Run};

use super::at_the_limit::HAIR;
use super::{Blend, PLACE, Part, along, off_the_outline, rounded};

/// How far an outline turns at a corner to have a tip there: what is left of a
/// tangent one is rounding.
const SHARP: f64 = 1e-3;

/// Steps along a quarter of an ellipse, over which the trapezium rule is
/// exact to rounding.
const STEPS: u32 = 4000;

/// Two lines from (35, 20) tangent at (19, 32) and (19, 8) to an arc of 15
/// about (10, 20).
pub fn teardrop() -> Contour {
    Contour {
        corners: [[35.0, 20.0], [19.0, 32.0], [19.0, 8.0]]
            .map(DVec2::from)
            .to_vec(),
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::new(10.0, 20.0),
                turn: TAU - 2.0 * 0.6f64.acos(),
            },
            Run::Straight,
        ],
    }
}

/// The polygon with each corner rounded by its radius, and left sharp where
/// that is nought.
pub fn rounded_or_sharp(polygon: &[DVec2], radii: &[f64]) -> Contour {
    let all = rounded(polygon, radii);
    let kept = (0..all.runs.len()).filter(|run| match all.runs[*run] {
        Run::Round { center, .. } => all.corners[*run].distance(center) > 0.0,
        _ => true,
    });
    let (corners, runs) = kept.map(|run| (all.corners[run], all.runs[run])).unzip();
    let outline = Contour { corners, runs };
    assert!(
        (0..polygon.len()).all(|side| {
            let along = polygon[(side + 1) % polygon.len()] - polygon[side];
            let lines = (0..outline.runs.len()).filter(|run| outline.runs[*run] == Run::Straight);
            lines
                .map(|run| way(&outline, run, false))
                .any(|way| way.dot(along.normalize()) > 1.0 - 1e-9)
        }),
        "the rounds of {polygon:?} by {radii:?} overlap"
    );
    outline
}

/// The way an outline goes at the start of a run, or at its end.
fn way(outline: &Contour, run: usize, at_its_end: bool) -> DVec2 {
    let ends = [run, (run + 1) % outline.corners.len()].map(|rank| outline.corners[rank]);
    match outline.runs[run] {
        Run::Round { center, turn } => {
            let out = ends[usize::from(at_its_end)] - center;
            (out.perp() * turn.signum()).normalize()
        }
        _ => (ends[1] - ends[0]).normalize(),
    }
}

/// How far an outline turns where a run starts, nought where it is tangent
/// there to the one before.
pub fn turn_at(outline: &Contour, corner: usize) -> f64 {
    let count = outline.corners.len();
    let before = way(outline, (corner + count - 1) % count, true);
    let turn = before.angle_to(way(outline, corner, false));
    if turn.abs() < SHARP { 0.0 } else { turn }
}

/// How much shorter a run is `back` from the wall for the tips at its ends:
/// there each of the two lines stops on the plane halving the corner.
pub fn shorter_by(outline: &Contour, run: usize, back: f64) -> f64 {
    let ends = [run, (run + 1) % outline.corners.len()];
    let tips = ends.map(|corner| (turn_at(outline, corner) / 2.0).tan());
    back * (tips[0] + tips[1])
}

/// A quarter of the ellipse of these half axes.
fn quarter_of_an_ellipse(half: [f64; 2]) -> f64 {
    let speed = |step: u32| {
        let (sin, cos) = (f64::from(step) * FRAC_PI_2 / f64::from(STEPS)).sin_cos();
        (half[0] * sin).hypot(half[1] * cos)
    };
    let ends = (speed(0) + speed(STEPS)) / 2.0;
    (ends + (1..STEPS).map(speed).sum::<f64>()) * FRAC_PI_2 / f64::from(STEPS)
}

/// The outline as the flat face keeps it once blended at `value`, an arc of
/// that very radius a point of it; none where a line or an arc is left shorter
/// than the kernel tells two cuts apart by, or it comes nearer than the value to
/// another part of the outline.
pub fn set_back(outline: &Contour, value: f64) -> Option<Contour> {
    let count = outline.runs.len();
    let left = |run: usize| match outline.runs[run] {
        Run::Round { center, turn } => {
            outline.corners[run].distance(center) - value * turn.signum()
        }
        _ => {
            let length = outline.corners[run].distance(outline.corners[(run + 1) % count]);
            length - shorter_by(outline, run, value)
        }
    };
    let is_a_point = |run: usize| outline.runs[run] != Run::Straight && left(run).abs() < 1e-9;
    let reach = (outline.corners.iter()).fold(0.0, |far: f64, at| far.max(at.abs().max_element()));
    if (0..count).any(|run| left(run) <= HAIR * reach && !is_a_point(run)) {
        return None;
    }
    let corners = (0..count).map(|corner| stands_back(outline, corner, value).0);
    let laid = Contour {
        corners: corners.collect(),
        runs: outline.runs.clone(),
    };
    let clear = (0..count).all(|run| {
        (0..=32).all(|step| {
            let at = along(&laid, run, f64::from(step) / 32.0);
            let (off, inside) = off_the_outline(outline, at);
            inside && off >= value * (1.0 - 1e-9)
        })
    });
    clear.then_some(laid)
}

/// Where a corner of the outline stands once set back by `value` from both its
/// runs, and how far that is.
fn stands_back(outline: &Contour, corner: usize, value: f64) -> (DVec2, f64) {
    let turn = turn_at(outline, corner);
    let back = value / (turn / 2.0).cos();
    let halving = DVec2::from_angle(turn / 2.0).rotate(way(
        outline,
        (corner + outline.corners.len() - 1) % outline.corners.len(),
        true,
    ));
    (outline.corners[corner] + halving.perp() * back, back)
}

impl Part {
    /// The corners of the outline that are tips.
    pub fn tips(&self) -> Vec<usize> {
        (0..self.runs())
            .filter(|&corner| turn_at(&self.outline, corner) != 0.0)
            .collect()
    }

    /// Holds the shape a blend of `value` leaves at each tip: a corner of the
    /// flat face set back on the line halving it, a corner on the edge between
    /// the two walls, `value` down it, and one edge from one to the other,
    /// straight for the chamfer and a quarter of an ellipse for the fillet.
    pub fn has_its_tips(&self, after: &Body, (blend, value): (Blend, f64), what: &str) {
        let normal = self.frame.normal();
        let down = normal * (self.foot - self.rim).signum() * value;
        let place = |at: DVec2| self.frame.at(at) + normal * self.rim;
        let near = |one: DVec3, other: DVec3| {
            let reach = one.abs().max(other.abs()).max_element();
            one.distance(other) <= 10.0 * PLACE.max(1e-12 * reach)
        };
        let edges = after.edges();
        let ending =
            |at: DVec3| (edges.iter().flat_map(|edge| edge.ends)).filter(move |end| near(*end, at));
        for tip in self.tips() {
            let sharp = place(self.outline.corners[tip]);
            let (at, back) = stands_back(&self.outline, tip, value);
            let (top, low) = (place(at), sharp + down);
            let across: Vec<f64> = (edges.iter())
                .filter(|edge| {
                    let [one, other] = edge.ends;
                    near(one, top) && near(other, low) || near(one, low) && near(other, top)
                })
                .map(|edge| edge.length)
                .collect();
            let long = match blend {
                Blend::Chamfer => value.hypot(back),
                Blend::Fillet => quarter_of_an_ellipse([back, value]),
            };
            assert!(
                matches!(across[..], [length] if (length - long).abs() <= 1e-7 * long),
                "{what}: one edge {long} long from {top} to {low}, where {across:?} are"
            );
            let below = if self.is_taken_to_its_foot(value) {
                3
            } else {
                4
            };
            assert_eq!(
                [
                    ending(top).count(),
                    ending(low).count(),
                    ending(sharp).count()
                ],
                [3, below, 0],
                "{what}: the edges ending at the tip of the flat face, at the one under it, and \
                 where the sharp corner was"
            );
        }
    }
}
