//! A key — two parallel lines and the half circle each end — blended at half
//! its width: the two sides set back meet over the middle, each end comes to a
//! point, and no flat face is left.

use std::f64::consts::{PI, SQRT_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Run};
use larissa_solid::{Body, EdgeName, step};

use super::{Blend, EXACT, PLACE, Part, numbers};
use crate::step_reader::held;

/// A key `long` between the centres of its two half circles of `half`, the one
/// about the point `half` over the origin, its lines along x: a line first, an
/// arc second.
pub fn key(long: f64, half: f64) -> Contour {
    let end = |x: f64| Run::Round {
        center: DVec2::new(x, half),
        turn: PI,
    };
    Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(long, 0.0),
            DVec2::new(long, 2.0 * half),
            DVec2::new(0.0, 2.0 * half),
        ],
        runs: vec![Run::Straight, end(long), Run::Straight, end(0.0)],
    }
}

/// What a key `high` holds over its foot once blended at `half` its width,
/// piece by piece: under the blend the key itself, over it half a shaft
/// between two halves of a half ball, or a roof between two halves of a cone.
pub fn left_of_a_key(blend: Blend, [long, half, high]: [f64; 3]) -> f64 {
    let under = (2.0 * half * long + PI * half * half) * (high - half);
    under
        + match blend {
            Blend::Chamfer => half * half * long + PI * half.powi(3) / 3.0,
            Blend::Fillet => PI * half * half * long / 2.0 + 2.0 * PI * half.powi(3) / 3.0,
        }
}

impl Part {
    /// Holds what a blend of a key asked for half its width or more leaves: the
    /// value taken exactly half the width; a body sound and written; the shape
    /// [`Part::is_ridged`] says; the flat face gone, and the walls where they
    /// are no higher; the faces laid under the one next number; and every
    /// other face under its own, as large as it was but for a wall set back.
    pub fn spent(&self, edges: &[EdgeName], blend: Blend, asked: f64, what: &str) -> Part {
        let what = &format!("{what}, {blend:?} of {asked}");
        let half = self.least_corner();
        let laid = blend
            .on(&self.body, edges, asked)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        assert!(
            laid.asked == asked && (laid.taken - half).abs() < PLACE.max(1e-12 * self.reach()),
            "{what}: asked {} and took {}, where half the width is {half}",
            laid.asked,
            laid.taken
        );
        let after = self.less_a_blend(laid.body, (blend, half));
        after.is_sound(what);
        self.is_ridged(&after, blend, what);
        self.keeps_all_but_its_top(&after.body, (blend, half), what);
        after
    }

    /// Holds the shape a key blended at half its width has in its STEP file: a
    /// fillet lays one half cylinder, its axis under the middle, and a quarter
    /// of a ball at each end; a chamfer two slants meeting in one straight ridge
    /// from the middle of an end to the other's, and half a cone at each.
    pub fn is_ridged(&self, after: &Part, blend: Blend, what: &str) {
        let (solid, before) = (after.written(what), self.written(what));
        let half = self.least_corner();
        let walls = if self.is_taken_to_its_foot(half) {
            2
        } else {
            0
        };
        let cones = |body: &Body| {
            let text = step::of(body, 1.0).expect("the body is written");
            held::instances(&text, "CONICAL_SURFACE").len()
        };
        let laid = [
            solid.planes.len() + walls + 1 - before.planes.len(),
            solid.cylinders.len() + walls - before.cylinders.len(),
            solid.spheres.len() - before.spheres.len(),
            cones(&after.body) - cones(&self.body),
        ];
        let expected = match blend {
            Blend::Chamfer => [2, 0, 0, 2],
            Blend::Fillet => [0, 1, 2, 0],
        };
        assert_eq!(
            laid, expected,
            "{what}: planes, cylinders, balls and cones laid, the flat face gone"
        );
        let near = solid.uncertainty.max(PLACE);
        let normal = self.frame.normal();
        let down = normal * (self.foot - self.rim).signum() * half;
        let ends: Vec<DVec3> = (0..self.runs())
            .filter_map(|run| self.arc(run))
            .map(|(centre, ..)| self.frame.at(centre) + normal * self.rim)
            .collect();
        let [one, other] = ends[..] else {
            panic!("{what}: a key has two round ends");
        };
        match blend {
            Blend::Fillet => {
                for end in [one, other] {
                    assert!(
                        (solid.spheres.iter()).any(|&(at, radius)| {
                            at.distance(end + down) <= near && (radius - half).abs() <= near
                        }),
                        "{what}: no ball of {half} about {}: {:?}",
                        end + down,
                        solid.spheres
                    );
                }
                let way = (other - one).normalize();
                assert!(
                    (solid.cylinders.iter()).any(|&(at, axis, radius)| {
                        axis.cross(way).length() <= near
                            && (at - one - down).cross(way).length() <= near
                            && (radius - half).abs() <= near
                    }),
                    "{what}: no cylinder of {half} under the middle: {:?}",
                    solid.cylinders
                );
            }
            Blend::Chamfer => {
                let ridges = (after.body.drawn_edges().iter())
                    .filter(|edge| {
                        let ends = [edge.points[0], edge.points[edge.points.len() - 1]];
                        [[one, other], [other, one]].iter().any(|ridge| {
                            ends[0].distance(ridge[0]) <= near && ends[1].distance(ridge[1]) <= near
                        })
                    })
                    .count();
                assert_eq!(ridges, 1, "{what}: the ridges from {one} to {other}");
            }
        }
    }

    fn keeps_all_but_its_top(&self, after: &Body, (blend, half): (Blend, f64), what: &str) {
        let made = self.numbers_made(after);
        assert_eq!(
            made,
            [self.body.faces_end()],
            "{what}: the faces laid answer to one number, the next"
        );
        let (top, walls) = self.faces();
        let long = self.length(0);
        let laid = match blend {
            Blend::Chamfer => SQRT_2 * (2.0 * long * half + PI * half * half),
            Blend::Fillet => PI * long * half + TAU * half * half,
        };
        let whole: f64 = (self.body.area_of(top)).expect("the flat face is there") + laid;
        for number in numbers(&self.body).into_iter().chain(made) {
            let expected = if number == top {
                None
            } else if number == self.body.faces_end() {
                Some(laid)
            } else {
                let had = self.body.area_of(number).expect("the face is there");
                match walls.iter().position(|&wall| wall == number) {
                    Some(_) if self.is_taken_to_its_foot(half) => None,
                    Some(run) => Some(had - self.length(run) * half),
                    None => Some(had),
                }
            };
            let Some(expected) = expected else {
                assert!(!after.has_face(number), "{what}: face {number} is there");
                continue;
            };
            let left = after.area_of(number);
            assert!(
                left.is_some_and(|left| (left - expected).abs() <= EXACT * (whole + expected)),
                "{what}: face {number} is left {left:?} of area, where the arithmetic gives \
                 {expected}"
            );
        }
    }

    /// The matter a prism over a part of the plan, from a height to another
    /// over the foot, finds in the key blended at half its width: `cells` gives
    /// the middles of the cells that part is cut in, each with its area.
    pub fn found_in_a_ridge(
        &self,
        blend: Blend,
        cells: impl Iterator<Item = (DVec2, f64)>,
        [from, to]: [f64; 2],
    ) -> f64 {
        let half = self.least_corner();
        cells
            .map(|(at, area)| {
                let (off, inside) = super::off_the_outline(&self.outline, at);
                let left = self.high() - blend.depth(half, off);
                match inside {
                    true => (left.min(to) - from.max(0.0)).max(0.0) * area,
                    false => 0.0,
                }
            })
            .sum()
    }
}
