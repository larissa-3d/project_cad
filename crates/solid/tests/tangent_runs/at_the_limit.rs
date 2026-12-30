//! A run blended at the radius of a corner the matter is within: the arc set
//! back there is a point, the middle of the corner. What the arithmetic says
//! of the body about that point, and of a hole through it.

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::{Body, Declined, step};

use super::{Blend, PLACE, Part, circle, off_the_outline, tool};
use crate::step_reader::{self, held};

/// Even steps along a ray and round a quarter, for Simpson's rule: its error
/// goes as their fourth power, far under the billionth of a volume.
const STEPS: usize = 100;

/// A value nearer than this under the most a run gives, as a share of how far the
/// part reaches, may be taken at that: four of the lengths the kernel
/// tells two cuts apart by.
pub const HAIR: f64 = 1e-7;

/// No edge a step leaves is as short as this: a sliver in place of a point.
const SLIVER: f64 = 1e-4;

/// Simpson's rule over nought to one.
fn simpson(value: impl Fn(f64) -> f64) -> f64 {
    let summed: f64 = (0..=STEPS)
        .map(|step| {
            let weight = match step {
                0 | STEPS => 1.0,
                _ if step % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * value(step as f64 / STEPS as f64)
        })
        .sum();
    summed / (3.0 * STEPS as f64)
}

impl Part {
    /// The least radius of the corners the matter is within, which a blend of
    /// the run leaves nothing of the arc of past it.
    pub fn least_corner(&self) -> f64 {
        (0..self.runs())
            .filter_map(|run| self.arc(run))
            .filter(|(_, _, turn)| (*turn > 0.0) == self.inside)
            .map(|(_, radius, _)| radius)
            .fold(f64::INFINITY, f64::min)
    }

    /// The most a blend of the run is made at: the least corner the matter is
    /// within, or the height of the walls where that is less.
    pub fn most(&self) -> f64 {
        self.least_corner().min(self.high())
    }

    /// Whether an arc of the run is set back by `value` to a point.
    pub fn comes_to_a_point(&self, run: usize, value: f64) -> bool {
        self.arc(run).is_some_and(|(_, radius, turn)| {
            (turn > 0.0) == self.inside && (radius - value).abs() < PLACE.max(1e-12 * radius)
        })
    }

    /// Whether a blend asked for one value may be made at another: at itself,
    /// or at the most the run gives where it is that much or a hair under.
    pub fn may_take(&self, asked: f64, taken: f64) -> bool {
        let (most, near) = (self.most(), PLACE.max(1e-12 * self.reach()));
        if asked >= most || asked > most - HAIR * self.reach() && taken != asked {
            return (taken - most).abs() <= near;
        }
        (taken - asked).abs() <= near
    }

    /// A point of the plan on the flat face.
    fn on_the_rim(&self, at: DVec2) -> DVec3 {
        self.frame.at(at) + self.frame.normal() * self.rim
    }

    /// Holds the shape a blend of `value` leaves: along each line a flat of
    /// the chamfer or a cylinder of the fillet; along each arc a cone, or a
    /// ring, but a ball of the fillet's radius where the arc comes to a point,
    /// which the fillets beside it run onto smoothly, their axes through its
    /// middle and their radius its own; and there the flat face has a sharp
    /// corner, where four edges end and no sliver of an arc is left.
    pub fn comes_to_its_points(
        &self,
        [before, solid]: [&step_reader::Solid; 2],
        (after, top): (&Body, usize),
        (blend, value): (Blend, f64),
        what: &str,
    ) {
        let arcs = (0..self.runs()).filter(|&run| self.arc(run).is_some());
        let points: Vec<usize> = (arcs.clone())
            .filter(|&run| self.comes_to_a_point(run, value))
            .collect();
        let arcs = arcs.count();
        let lines = self.runs() - arcs;
        let [cones, rings] = ["CONICAL_SURFACE", "TOROIDAL_SURFACE"].map(|keyword| {
            let [had, has] = [&self.body, after].map(|body| {
                let text = step::of(body, 1.0).expect("the body is written");
                let whole = held::instances(&text, keyword).len();
                whole + held::instances(&text, &format!("DEGENERATE_{keyword}")).len()
            });
            has - had
        });
        // Walls no higher than the blend are gone.
        let [flat, round] = match self.is_taken_to_its_foot(value) {
            true => [lines, arcs],
            false => [0; 2],
        };
        let laid = [
            solid.planes.len() + flat - before.planes.len(),
            solid.cylinders.len() + round - before.cylinders.len(),
            cones,
            rings,
            solid.spheres.len() - before.spheres.len(),
        ];
        let expected = match blend {
            Blend::Chamfer => [lines, 0, arcs, 0, 0],
            Blend::Fillet => [0, lines, 0, arcs - points.len(), points.len()],
        };
        assert_eq!(
            laid, expected,
            "{what}: planes, cylinders, cones, rings and balls laid, less the walls gone"
        );

        let (near, normal) = (solid.uncertainty.max(PLACE), self.frame.normal());
        let edges = after.drawn_edges();
        let lengths = (edges.iter()).filter_map(|edge| after.length_of(&edge.name));
        let shortest = lengths.fold(f64::INFINITY, f64::min);
        assert!(shortest > SLIVER, "{what}: an edge is {shortest} long");
        let top = after
            .plane_of(top)
            .unwrap_or_else(|| panic!("{what}: the flat face is there, and flat"));
        for run in points {
            let (centre, ..) = self.arc(run).expect("an arc");
            let point = self.on_the_rim(centre);
            assert!(
                (top.corners.iter()).any(|corner| corner.distance(point) <= near),
                "{what}: the flat face has no corner at {point}, where run {run} ends"
            );
            let ending = (edges.iter())
                .flat_map(|edge| [edge.points[0], edge.points[edge.points.len() - 1]])
                .filter(|end| end.distance(point) <= near)
                .count();
            assert_eq!(ending, 4, "{what}: the edges ending at {point}");
            if let Blend::Fillet = blend {
                let down = normal * (self.foot - self.rim).signum();
                let middle = point + down * value;
                let is_there = |&(at, radius): &(DVec3, f64)| {
                    at.distance(middle) <= near && (radius - value).abs() <= near
                };
                assert!(
                    solid.spheres.iter().any(is_there),
                    "{what}: no ball of {value} about {middle}: {:?}",
                    solid.spheres
                );
                let beside = (solid.cylinders.iter())
                    .filter(|(_, axis, _)| axis.dot(normal).abs() <= near)
                    .filter(|(at, axis, radius)| {
                        (middle - *at).cross(*axis).length() <= near
                            && (radius - value).abs() <= near
                    })
                    .count();
                let count = self.runs();
                let sides = [(run + count - 1) % count, (run + 1) % count];
                let lines = (sides.iter())
                    .filter(|&&side| self.arc(side).is_none())
                    .count();
                assert_eq!(
                    beside, lines,
                    "{what}: the fillets whose axis goes through the middle of the ball at \
                     {middle}, of its radius"
                );
            }
        }
    }

    /// The matter a hole of `radius` at `centre` takes through the part once
    /// its run is blended at `value`, the hole holding `point`, or its rim going
    /// through it, the middle of a corner of a rectangle that comes to a point there: ray by ray from
    /// it, the four quarters about it apart, over each of which how deep the
    /// blend is runs smoothly.
    pub fn drilled_out(
        &self,
        (blend, value): (Blend, f64),
        point: DVec2,
        (centre, radius): (DVec2, f64),
    ) -> f64 {
        let off = point - centre;
        assert!(
            off.length() <= radius,
            "the hole holds the point, or touches it"
        );
        let high = (self.rim - self.foot).abs();
        let along = |way: DVec2| {
            let far = (radius * radius - off.perp_dot(way).powi(2)).sqrt() - off.dot(way);
            // By the sine of an angle, along which the round of a fillet runs
            // smoothly up to the wall it ends upright on.
            let left = |share: f64| {
                let (sin, cos) = (share * FRAC_PI_2).sin_cos();
                let (back, _) = off_the_outline(&self.outline, point + way * far * sin);
                (high - blend.depth(value, back)) * sin * cos
            };
            far * far * FRAC_PI_2 * simpson(left)
        };
        (0..4)
            .map(|quarter| {
                let from = f64::from(quarter) * FRAC_PI_2;
                FRAC_PI_2 * simpson(|share| along(DVec2::from_angle(from + share * FRAC_PI_2)))
            })
            .sum()
    }

    /// The part with a hole that holds a point its corner comes to, blended at
    /// `value`; or why it is declined.
    pub fn drilled_through_a_point(
        &self,
        unblended: &Part,
        blend: (Blend, f64),
        point: DVec2,
        (centre, radius): (DVec2, f64),
    ) -> Result<Part, Declined> {
        let high = (self.rim - self.foot).abs();
        let [low, top] = [self.rim.min(self.foot), self.rim.max(self.foot)];
        let outline = circle(centre, radius);
        let drill = tool(&self.body, self.frame, outline, [low - 1.0, top + 1.0]);
        let gone = unblended.drilled_out(blend, point, (centre, radius));
        self.body.difference(&drill).map(|body| Part {
            body,
            volume: self.volume - gone,
            curved: self.curved + TAU * radius * high,
            outline: self.outline.clone(),
            ..*self
        })
    }
}
