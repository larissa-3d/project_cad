//! Lines asked where they meet a surface turned about an axis, near the
//! origin and then far from it: the very same surface and lines turned and
//! carried together, as a part placed in an assembly is.
//!
//! What a line meets is worked out here from the distance to the surface's
//! meridian alone, read where the surface stands near the origin, never from
//! the roots the surface gives there.

use std::f64::consts::TAU;

use glam::{DQuat, DVec2, DVec3};

use crate::soundness::Random;

/// How far from the origin the surfaces are carried.
const AWAY: [f64; 4] = [0.0, 300.0, 1000.0, 3000.0];

/// How long a stretch of each line is asked, how many steps it is walked in,
/// and how near the surface a line turns back from it at the least to be told
/// apart from one touching it: more than the surface bends in a step.
const STRETCH: f64 = 80.0;
const STEPS: u32 = 4000;
const TURNED_BACK: f64 = 0.05;

/// How many roundings of where it stands a root may stand off its line's own
/// crossing, across the surface.
const STRAY: f64 = 32.0;

/// How many roundings, of how far the line stands and of the square of how
/// far it starts from its touch, a line runs inside the surface or outside it
/// to be told for certain from one touching it: twice the roundings the kernel
/// reads a point as on a surface within. Half of that tells a ball, a cone and a
/// cylinder apart, and a torus's thin tube asks for more.
const CERTAIN: f64 = 32.0;

/// A line, from its start along its direction.
pub(crate) type Line = [DVec3; 2];

/// A surface turned about an axis: `off` is how far the place `(h, ρ)` stands
/// off its meridian, and `roots` is where the kernel says the line meets it,
/// laid about the axis through a point along a direction, `h` read from the
/// point.
pub(crate) struct Turned<'a> {
    pub off: &'a dyn Fn(DVec2) -> f64,
    pub roots: &'a dyn Fn([DVec3; 2], Line) -> Vec<f64>,
}

fn direction(random: &mut Random) -> DVec3 {
    let z: f64 = random.between(-1.0, 1.0);
    let around = random.between(0.0, TAU);
    let across = (1.0 - z * z).sqrt();
    DVec3::new(across * around.cos(), across * around.sin(), z)
}

struct Place {
    turn: DQuat,
    by: DVec3,
}

impl Place {
    /// A place `away` from the origin, or the same one square to `axis` once
    /// turned: there the axis passes no farther from the origin than its
    /// surface does, however far that is.
    fn drawn(random: &mut Random, axis: DVec3, away: f64, square: bool) -> Self {
        let turn = DQuat::from_axis_angle(direction(random), random.between(0.0, TAU));
        let (way, axis) = (direction(random), turn * axis);
        let way = match square {
            true => way.cross(axis).normalize(),
            false => way,
        };
        Self {
            turn,
            by: way * away,
        }
    }

    fn laid(&self, [at, along]: [DVec3; 2]) -> [DVec3; 2] {
        [self.turn * at + self.by, self.turn * along]
    }
}

fn axis_drawn(random: &mut Random) -> [DVec3; 2] {
    let point = direction(random) * random.between(0.0, 20.0);
    [point, direction(random)]
}

/// Every place the surface and its lines are asked at.
fn places(random: &mut Random, axis: DVec3) -> Vec<Place> {
    let mut places = vec![Place {
        turn: DQuat::IDENTITY,
        by: DVec3::ZERO,
    }];
    for away in AWAY {
        for square in [false, true] {
            places.push(Place::drawn(random, axis, away, square));
        }
    }
    places
}

impl Turned<'_> {
    fn off_at(&self, [point, axis]: [DVec3; 2], at: DVec3) -> f64 {
        let from = at - point;
        let h = from.dot(axis);
        (self.off)(DVec2::new(h, (from - axis * h).length()))
    }

    /// Where the line meets the surface over its stretch, each with how steeply
    /// it goes through; none for a line that turns back too near the surface,
    /// or ends there, to be told from one touching it.
    fn met(&self, laid: [DVec3; 2], [start, along]: Line) -> Option<Vec<[f64; 2]>> {
        let off = |t: f64| self.off_at(laid, start + along * t);
        let step = STRETCH / f64::from(STEPS);
        let walked: Vec<f64> = (0..=STEPS).map(|at| off(f64::from(at) * step)).collect();
        let ends = [walked[0], walked[walked.len() - 1]];
        let back = walked
            .windows(3)
            .filter(|near| (near[1] - near[0]) * (near[2] - near[1]) <= 0.0)
            .map(|near| near[1]);
        if ends
            .into_iter()
            .chain(back)
            .any(|off| off.abs() < TURNED_BACK)
        {
            return None;
        }
        let mut met = Vec::new();
        for (at, pair) in (0u32..).zip(walked.windows(2)) {
            if (pair[0] < 0.0) == (pair[1] < 0.0) {
                continue;
            }
            let [mut low, mut high] = [at, at + 1].map(|at| f64::from(at) * step);
            for _ in 0..60 {
                let middle = (low + high) / 2.0;
                match (off(middle) < 0.0) == (pair[0] < 0.0) {
                    true => low = middle,
                    false => high = middle,
                }
            }
            met.push([low, ((pair[1] - pair[0]) / step).abs()]);
        }
        Some(met)
    }

    /// Random lines aimed within `reach` of the surface's point: how many of
    /// them cross it, how many pass clear of it, and what is wrong of the
    /// roots found near the origin or far from it.
    pub(crate) fn asked(&self, random: &mut Random, lines: usize, reach: f64) -> Asked {
        let mut asked = Asked::default();
        let laid = axis_drawn(random);
        for _ in 0..lines {
            let along = direction(random);
            let aimed = laid[0] + direction(random) * random.between(0.0, reach);
            let line = [aimed - along * STRETCH / 2.0, along];
            let Some(met) = self.met(laid, line) else {
                continue;
            };
            match met.is_empty() {
                true => asked.clear += 1,
                false => asked.crossing += 1,
            }
            for place in places(random, laid[1]) {
                let [there, line] = [laid, line].map(|laid| place.laid(laid));
                let stands = place.by.length() + STRETCH;
                let found: Vec<f64> = (self.roots)(there, line)
                    .into_iter()
                    .filter(|root| (0.0..=STRETCH).contains(root))
                    .collect();
                let same = found.len() == met.len()
                    && (found.iter().zip(&met)).all(|(root, [at, steep])| {
                        (root - at).abs() * steep <= STRAY * f64::EPSILON * stands
                    });
                if !same {
                    let met: Vec<f64> = met.iter().map(|[at, _]| *at).collect();
                    asked.wrong.push(format!(
                        "{} away, the surface about {there:?} meets {line:?} at {met:?}, not at \
                         {found:?}",
                        place.by.length()
                    ));
                }
            }
        }
        asked
    }

    /// Lines square to the normal at `touch`, a place `(h, ρ)` of the meridian
    /// the surface bends away from on every side, `out` its normal there: a
    /// line clearly inside is met twice, one clearly outside never, and one
    /// within a few roundings of the surface as either, but nowhere else than
    /// about its touch.
    pub(crate) fn touched(&self, random: &mut Random, touch: DVec2, out: DVec2) -> Asked {
        let mut asked = Asked::default();
        let laid = axis_drawn(random);
        let [point, axis] = laid;
        let radial = axis.any_orthonormal_vector();
        let radial = DQuat::from_axis_angle(axis, random.between(0.0, TAU)) * radial;
        let at = point + axis * touch.x + radial * touch.y;
        let normal = axis * out.x + radial * out.y;
        let around = axis.cross(radial);
        let along = DQuat::from_axis_angle(normal, random.between(-1.2, 1.2)) * around;
        let before = random.between(5.0, 20.0);
        for place in places(random, axis) {
            let rounding = f64::EPSILON * (place.by.length() + STRETCH);
            let certain = CERTAIN * (rounding + f64::EPSILON * before * before);
            let strays = [
                (-certain, 2..=2),
                (-4.0 * rounding, 0..=2),
                (0.0, 0..=2),
                (4.0 * rounding, 0..=2),
                (certain, 0..=0),
            ];
            for (stray, times) in strays {
                let line = [at + normal * stray - along * before, along];
                let [there, line] = [laid, line].map(|laid| place.laid(laid));
                let found = (self.roots)(there, line);
                let about = found.iter().all(|root| (root - before).abs() <= 1e-3);
                if !times.contains(&found.len()) || !about {
                    asked.wrong.push(format!(
                        "{} away, the surface about {there:?} meets {line:?}, {stray} off its \
                         touch at {before}, at {found:?}",
                        place.by.length()
                    ));
                }
            }
        }
        asked
    }
}

#[derive(Default)]
pub(crate) struct Asked {
    pub crossing: usize,
    pub clear: usize,
    pub wrong: Vec<String>,
}

impl Asked {
    pub(crate) fn and(mut self, other: Asked) -> Asked {
        self.crossing += other.crossing;
        self.clear += other.clear;
        self.wrong.extend(other.wrong);
        self
    }

    pub(crate) fn holds(&self) {
        let shown = self.wrong.iter().take(3).cloned().collect::<Vec<_>>();
        assert!(
            self.wrong.is_empty(),
            "{} wrong, the first of them:\n{}",
            self.wrong.len(),
            shown.join("\n")
        );
    }
}
