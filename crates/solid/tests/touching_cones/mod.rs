//! Pointed cones a wall touches from inside at one place, and what they hold,
//! read without the kernel.
//!
//! The wall is a cylinder's or a cone's, laid at a place of the pointed cone's
//! flank with the flank's own normal there, and wide enough to hold the pointed
//! cone but for that place. Every ruling of the flank then goes through it
//! twice, but the one through the place, along which the curve the two meet
//! along passes a node: its two laps, each round the cone, come to a corner
//! there.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::Random;
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

/// How high every pointed cone here stands.
pub const HIGH: f64 = 8.0;

/// A wall about the axis through `origin` along `axis`, of the radius `at`
/// there, growing by `slope` along it: nought for a cylinder.
#[derive(Clone, Copy, Debug)]
struct Wall {
    origin: DVec3,
    axis: DVec3,
    at: f64,
    slope: f64,
}

/// Which of the two stands within the other but for the place they touch at,
/// each seen along its own lines: every line within it goes through the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inner {
    Cone,
    Wall,
}

/// How far apart the double exponential rule is read.
const STEP: f64 = 1.0 / 24.0;

/// A pointed cone, its foot about the origin and its point [`HIGH`] over it,
/// and the wall touching its flank from without.
#[derive(Clone, Copy, Debug)]
pub struct Touched {
    foot: f64,
    wall: Wall,
    inner: Inner,
    /// The angles of the place they touch at, about the axis of each, the inner
    /// one's first.
    place: [f64; 2],
}

/// What is left of the cone less what stands within the wall.
#[derive(Clone, Copy, Debug)]
pub struct Left {
    pub volume: f64,
    pub area: f64,
}

/// `∫ f` between `from` and `to`, by the double exponential rule at every
/// `step`: to rounding for what is smooth between them, whatever root or corner
/// it has at either.
fn between(from: f64, to: f64, step: f64, f: impl Fn(f64) -> f64) -> f64 {
    let half = (to - from) / 2.0;
    let each_way = (3.7 / step) as i32;
    let sum: f64 = (-each_way..=each_way)
        .map(|rank| {
            let t = f64::from(rank) * step;
            let out = PI / 2.0 * t.sinh();
            let weight = PI / 2.0 * t.cosh() / out.cosh().powi(2);
            // How far from the nearer end, told apart from it however near.
            let off = half * (-out.abs()).exp() / out.cosh();
            weight * f(if t < 0.0 { from + off } else { to - off })
        })
        .sum();
    sum * step * half
}

impl Wall {
    /// The two lengths `from + l way` crosses the wall at, within which it is
    /// inside; none where the line misses it, or runs inside without end.
    fn within(&self, [from, way]: [DVec3; 2]) -> Option<[f64; 2]> {
        let (out, along) = (from - self.origin, way.dot(self.axis));
        let level = out.dot(self.axis);
        let (radius, grows) = (self.at + self.slope * level, self.slope * along);
        let [across, runs] = [out - self.axis * level, way - self.axis * along];
        let a = runs.length_squared() - grows * grows;
        let b = across.dot(runs) - radius * grows;
        let c = across.length_squared() - radius * radius;
        if a <= 0.0 || b * b < a * c {
            return None;
        }
        let root = (b * b - a * c).sqrt();
        let far = if b > 0.0 { -b - root } else { -b + root };
        let mut ends = [far / a, c / far];
        ends.sort_by(f64::total_cmp);
        (ends.iter().all(|l| radius + grows * l > 0.0)).then_some(ends)
    }

    fn around(&self) -> [DVec3; 2] {
        let u = self.axis.any_orthonormal_vector();
        [u, self.axis.cross(u)]
    }

    /// The line within the wall at `angle` about its axis, `share` of the way out
    /// to it, one along the axis for each of it: from its apex, or from a place
    /// level with the origin of a cylinder's axis.
    fn line(&self, angle: f64, share: f64) -> [DVec3; 2] {
        let [u, v] = self.around();
        let out = (u * angle.cos() + v * angle.sin()) * share;
        match self.slope {
            0.0 => [self.origin + out * self.at, self.axis],
            slope => [
                self.origin - self.axis * self.at / slope,
                self.axis + out * slope,
            ],
        }
    }

    /// What stands within the wall between two lengths of its lines at `share`,
    /// over the angle and the share.
    fn held(&self, share: f64, [near, far]: [f64; 2]) -> f64 {
        match self.slope {
            0.0 => share * self.at.powi(2) * (far - near),
            slope => share * slope.powi(2) * (far.powi(3) - near.powi(3)) / 3.0,
        }
    }

    /// The area between two lengths of its rulings, over the angle.
    fn laid(&self, [near, far]: [f64; 2]) -> f64 {
        match self.slope {
            0.0 => self.at * (far - near),
            slope => 1f64.hypot(slope) * slope * (far * far - near * near) / 2.0,
        }
    }

    fn level(&self, place: DVec3) -> f64 {
        (place - self.origin).dot(self.axis)
    }
}

impl Touched {
    /// A cone and a wall drawn at random until every line within the one of the
    /// two `inner` goes through the other, between the two ends of each; and
    /// until what is left is read alike at two steps.
    pub fn drawn(random: &mut Random, conical: bool, inner: Inner) -> Touched {
        std::iter::repeat_with(|| Touched::once(random, conical, inner))
            .find(|touched| touched.levels().is_some() && touched.is_told())
            .expect("one in some draws is held")
    }

    fn once(random: &mut Random, conical: bool, inner: Inner) -> Touched {
        let foot = random.between(4.0, 12.0);
        let angle = random.between(0.0, TAU);
        let down = random.between(1.5, 6.5);
        let out = DVec3::new(angle.cos(), angle.sin(), 0.0);
        let place = DVec3::Z * (HIGH - down) + out * down * foot / HIGH;
        let normal = (out * HIGH + DVec3::Z * foot).normalize();
        let level = normal.cross(DVec3::Z).normalize();
        let turn = random.between(-1.2, 1.2);
        let ruling = level * turn.cos() + normal.cross(level) * turn.sin();
        let radius = match inner {
            Inner::Cone => random.between(1.0, 7.0),
            Inner::Wall => random.between(0.3, 3.0),
        };
        let leans = match conical {
            true => random.between(0.1, 0.7),
            false => 0.0,
        };
        let away = normal * leans.cos() + ruling * leans.sin();
        let wall = Wall {
            origin: place - away * radius,
            axis: (ruling * leans.cos() - normal * leans.sin()).normalize(),
            at: radius,
            slope: if conical { leans.tan() } else { 0.0 },
        };
        let mut touched = Touched {
            foot,
            wall,
            inner,
            place: [0.0; 2],
        };
        touched.place = touched.two().map(|wall| {
            let [u, v] = wall.around();
            let from = place - wall.origin;
            from.dot(v).atan2(from.dot(u))
        });
        touched
    }

    /// The inner of the two first: the cone as a wall, counted down from its
    /// point, and the wall.
    fn two(&self) -> [Wall; 2] {
        let flank = Wall {
            origin: DVec3::Z * HIGH,
            axis: DVec3::NEG_Z,
            at: 0.0,
            slope: self.foot / HIGH,
        };
        match self.inner {
            Inner::Cone => [flank, self.wall],
            Inner::Wall => [self.wall, flank],
        }
    }

    /// Between which levels of the wall's axis it goes through the cone; none
    /// where a line within the inner of the two does not go through the other
    /// clear of the cone's point and foot and of the wall's own, or barely does
    /// other than by the place they touch at.
    fn levels(&self) -> Option<[f64; 2]> {
        const CLEAR: f64 = 0.2;
        let [inner, outer] = self.two();
        let mut levels = [f64::INFINITY, f64::NEG_INFINITY];
        for rank in 1..180 {
            let off = TAU * f64::from(rank) / 180.0;
            for share in 0..=8 {
                let line = inner.line(self.place[0] + off, f64::from(share) / 8.0);
                let ends = outer.within(line)?;
                let aside = off.min(TAU - off) > 0.3 || share < 6;
                if aside && (ends[1] - ends[0]) * line[1].length() < CLEAR {
                    return None;
                }
                for end in ends {
                    let place = line[0] + line[1] * end;
                    let level = self.wall.level(place);
                    levels = [levels[0].min(level), levels[1].max(level)];
                    if !(CLEAR..HIGH - CLEAR).contains(&place.z) {
                        return None;
                    }
                }
            }
        }
        (self.wall.at + self.wall.slope * levels[0] > 0.1).then_some(levels)
    }

    fn is_told(&self) -> bool {
        let [one, other] = [1.0 / 16.0, STEP].map(|step| self.read(step));
        (one.volume - other.volume).abs() < 1e-10 * other.volume
            && (one.area - other.area).abs() < 1e-10 * other.area
    }

    pub fn left(&self) -> Left {
        self.read(STEP)
    }

    fn read(&self, step: f64) -> Left {
        let [inner, outer] = self.two();
        let round = [self.place[0], self.place[0] + TAU];
        let through = |angle: f64, share: f64| {
            let line = inner.line(angle, share);
            outer.within(line).unwrap_or([0.0; 2])
        };
        let taken = between(round[0], round[1], step, |angle| {
            between(0.0, 1.0, step, |share| {
                inner.held(share, through(angle, share))
            })
        });
        let within_outer = between(round[0], round[1], step, |angle| {
            inner.laid(through(angle, 1.0))
        });
        let within_inner = self.within_inner(step);
        let (gone, made) = match self.inner {
            Inner::Cone => (within_outer, within_inner),
            Inner::Wall => (within_inner, within_outer),
        };
        let foot = PI * self.foot * self.foot;
        let flank = PI * self.foot * HIGH.hypot(self.foot);
        Left {
            volume: foot * HIGH / 3.0 - taken,
            area: foot + flank - gone + made,
        }
    }

    /// The area of the outer of the two within the inner, its rulings read
    /// between the angles they come to cross it at.
    fn within_inner(&self, step: f64) -> f64 {
        const STEPS: i32 = 4000;
        let [inner, outer] = self.two();
        let crossing = |angle: f64| inner.within(outer.line(angle, 1.0));
        let width = TAU / f64::from(STEPS);
        let at = |rank: i32| self.place[1] + width * f64::from(rank);
        let mut ends = vec![self.place[1]];
        for rank in 1..STEPS - 1 {
            let (mut from, mut to) = (at(rank), at(rank + 1));
            let inside = crossing(from).is_some();
            if inside == crossing(to).is_some() {
                continue;
            }
            for _ in 0..60 {
                let middle = (from + to) / 2.0;
                match crossing(middle).is_some() == inside {
                    true => from = middle,
                    false => to = middle,
                }
            }
            ends.push((from + to) / 2.0);
        }
        ends.push(self.place[1] + TAU);
        (ends.windows(2))
            .filter(|pair| crossing((pair[0] + pair[1]) / 2.0).is_some())
            .map(|pair| {
                between(pair[0], pair[1], step, |angle| {
                    outer.laid(crossing(angle).unwrap_or([0.0; 2]))
                })
            })
            .sum()
    }

    /// The cone and the wall's solid, long enough to go through it, on `frame`.
    pub fn bodies(&self, frame: Frame) -> [Body; 2] {
        let carried = |way: DVec3| frame.u * way.x + frame.v * way.y + frame.normal() * way.z;
        let cone = [[0.0, 0.0], [self.foot, 0.0], [0.0, HIGH]].map(DVec2::from);
        let upright = Frame {
            origin: frame.origin,
            u: frame.u,
            v: frame.normal(),
        };
        let cone = turned(&Body::default(), upright, cone.to_vec());
        let [low, high] = self.levels().expect("the wall goes through the cone");
        let wall = &self.wall;
        let radius = |level: f64| wall.at + wall.slope * level;
        let (mut low, high) = (low - 1.0, high + 1.0);
        while radius(low) < 0.05 {
            low += 0.05;
        }
        let corners = [
            [0.0, low],
            [radius(low), low],
            [radius(high), high],
            [0.0, high],
        ];
        let along = Frame {
            origin: frame.origin + carried(wall.origin),
            u: carried(wall.around()[0]),
            v: carried(wall.axis),
        };
        let wall = turned(&cone, along, corners.map(DVec2::from).to_vec());
        [cone, wall]
    }
}

/// `corners`, each its distance from the `v` of `frame` and its height along it,
/// turned about it: a solid numbered past the faces of `past`.
fn turned(past: &Body, frame: Frame, corners: Vec<DVec2>) -> Body {
    let profile = Profile {
        exact: Some((Contour::straight(corners.clone()), Vec::new())),
        sampled: Loop::straight(&corners),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    past.tool_turned(&profile, frame, &Turn::of(about, TAU, 0.0, &profile))
        .expect("the outline is turned")
}
