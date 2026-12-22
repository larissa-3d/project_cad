//! The rulings two parallel walls meet along, read round an elliptic one:
//! from the angles of it at which their distance turns, a touch where a
//! foot stands within the tolerance of the other wall and the two are taken
//! to touch there, a crossing halved for between two feet whose gaps part in
//! sign.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::Ruled;
use crate::brep::curve::Line;
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, EllipticCylinder};

/// Halvings of a crossing's bracket: past the fifty-three bits of a double
/// the midpoint stands on an end, and the search stops there.
const HALVINGS: usize = 1100;

/// How many equal steps a stretch between two feet is read at, against an
/// elliptic wall: the widest gap is flat at its top, and a sixteenth of the
/// stretch misses it by a few in a thousand.
const STRETCH_READS: usize = 16;

/// The wall an elliptic one is measured against.
#[derive(Clone, Copy)]
pub(super) enum Other<'a> {
    Round(&'a Cylinder),
    Oval(&'a EllipticCylinder),
}

impl Other<'_> {
    /// How far `point` stands outside the wall, negative inside.
    fn gap(self, point: DVec3) -> f64 {
        match self {
            Other::Round(round) => round.distance(point),
            Other::Oval(wall) => wall.distance(point),
        }
    }

    /// Above nought outside the wall, below inside: the distance for a
    /// circular wall, the section's own equation for an elliptic one.
    fn side(self, point: DVec3) -> f64 {
        match self {
            Other::Round(round) => round.distance(point),
            Other::Oval(wall) => {
                let from = point - wall.origin;
                let (x, y) = (from.dot(wall.u) / wall.major, from.dot(wall.v) / wall.minor);
                (x - 1.0) * (x + 1.0) + y * y
            }
        }
    }

    /// The point of the wall nearest `point`.
    fn nearest(self, point: DVec3) -> DVec3 {
        match self {
            Other::Round(round) => {
                let from = point - round.origin;
                let foot = round.origin + round.axis * round.axis.dot(from);
                foot + (point - foot).normalize_or_zero() * round.radius
            }
            Other::Oval(wall) => wall.nearest(point),
        }
    }
}

/// The rulings two walls meet along, the feet of the normal they share at
/// each touch — on the wall the pair is read round, and on the other — and
/// the least gap between them at the feet of the normals.
pub(super) struct Met {
    pub(super) rulings: Vec<Ruled>,
    pub(super) feet: Vec<[DVec3; 2]>,
    pub(super) nearest: f64,
}

/// Which of the feet standing within the tolerance two walls touch at.
#[derive(Clone, Copy)]
pub(super) enum Touching<'a> {
    /// Every one, as two walls of a body do (decision 2).
    Everywhere,
    /// Those a circle on the wall read against touches the other at
    /// (decision 4): where a surface the circle lies on was decided to touch
    /// that wall, which this says of the line halfway between the two, and
    /// elsewhere where the circle does not cross it (`Walk::crosses`).
    OfACircle(&'a dyn Fn(&Line) -> bool),
}

/// The walk round `walked`: the angles of it at which its distance to `other`
/// turns, in order, and how far outside `other` it stands at each. The feet
/// are counted on past the last, round the wall again.
struct Walk<'a> {
    walked: &'a EllipticCylinder,
    other: Other<'a>,
    angles: Vec<f64>,
    gaps: Vec<f64>,
    eps: f64,
}

impl Walk<'_> {
    fn point(&self, theta: f64) -> DVec3 {
        self.walked.point(DVec2::new(theta, 0.0))
    }

    fn turned(&self, index: usize) -> (usize, f64) {
        let count = self.angles.len();
        let at = index % count;
        (at, self.angles[at] + TAU * (index / count) as f64)
    }

    fn within(&self, index: usize) -> bool {
        self.gaps[self.turned(index).0].abs() <= self.eps
    }

    /// The crossing between the foot `index` and the next.
    fn crossed_after(&self, index: usize) -> Option<Line> {
        let [(at, from), (next, to)] = [self.turned(index), self.turned(index + 1)];
        let outside = self.gaps[at] > 0.0;
        (outside != (self.gaps[next] > 0.0)).then(|| {
            let theta = crossing([from, to], outside, |theta| {
                self.other.side(self.point(theta))
            });
            Line::through(self.point(theta), self.walked.axis)
        })
    }

    /// The feet of the normal the two walls share at the foot `at`.
    fn feet(&self, at: usize) -> [DVec3; 2] {
        let here = self.point(self.angles[at]);
        [here, self.other.nearest(here)]
    }

    /// The line halfway between the two walls there.
    fn between(&self, [here, there]: [DVec3; 2]) -> Line {
        Line::through((here + there) / 2.0, self.walked.axis)
    }

    /// Whether a circle on `other` crosses `walked` where it passes the foot
    /// `at` within the tolerance. That passage is read whole, over the feet
    /// next to this one that stand within the tolerance too: beside the
    /// ellipse's own circle of curvature it holds up to three, and the
    /// crossings may stand past the others. The circle only touches where
    /// there is none on either side, or one on each within twice the
    /// tolerance of the other. One alone is a crossing a touch would hide.
    fn crosses(&self, at: usize) -> bool {
        let count = self.angles.len();
        let foot = at + count;
        let before = (at..foot)
            .rev()
            .take_while(|&index| self.within(index + 1))
            .find_map(|index| self.crossed_after(index));
        let after = (foot..foot + count)
            .take_while(|&index| self.within(index))
            .find_map(|index| self.crossed_after(index));
        match (before, after) {
            (None, None) => false,
            (Some(one), Some(next)) => one.origin.distance(next.origin) / 2.0 > self.eps,
            _ => true,
        }
    }

    fn touches(&self, at: usize, touching: Touching) -> bool {
        self.within(at)
            && match touching {
                Touching::Everywhere => true,
                Touching::OfACircle(decided) => {
                    decided(&self.between(self.feet(at))) || !self.crosses(at)
                }
            }
    }
}

/// The rulings `walked` meets `other` along, from the angles of `walked`
/// at which their distance turns, in order round it, touching at the feet
/// `touching` says; none where the two stand within decision 8's hair of
/// each other at every one of those angles.
pub(super) fn met(
    walked: &EllipticCylinder,
    other: Other,
    angles: Vec<f64>,
    scale: Scale,
    touching: Touching,
) -> Option<Met> {
    let eps = scale.eps();
    let gaps: Vec<f64> = angles
        .iter()
        .map(|&theta| other.gap(walked.point(DVec2::new(theta, 0.0))))
        .collect();
    if widest(walked, other, &angles, &gaps) <= Scale::HAIR * eps {
        return None;
    }
    let walk = Walk {
        walked,
        other,
        angles,
        gaps,
        eps,
    };
    let count = walk.angles.len();
    let touched: Vec<bool> = (0..count).map(|at| walk.touches(at, touching)).collect();
    let start = touched.iter().position(|touches| !touches)?;
    let mut found = Met {
        rulings: Vec::new(),
        feet: Vec::new(),
        nearest: walk
            .gaps
            .iter()
            .map(|gap| gap.abs())
            .fold(f64::INFINITY, f64::min),
    };
    let mut index = start;
    while index < start + count {
        let (at, _) = walk.turned(index);
        if touched[at] {
            let mut nearest = at;
            while index < start + count && touched[walk.turned(index).0] {
                let (run, _) = walk.turned(index);
                if walk.gaps[run].abs() < walk.gaps[nearest].abs() {
                    nearest = run;
                }
                index += 1;
            }
            let feet = walk.feet(nearest);
            found.rulings.push(Ruled {
                line: walk.between(feet),
                touching: true,
            });
            found.feet.push(feet);
            continue;
        }
        if !touched[walk.turned(index + 1).0]
            && let Some(line) = walk.crossed_after(index)
        {
            found.rulings.push(Ruled {
                line,
                touching: false,
            });
        }
        index += 1;
    }
    Some(found)
}

/// How far apart two walls stand at most. Against a circular wall, at the
/// feet of the normals, where the distance turns. Against an elliptic one,
/// the feet were found through the map that makes it round, which keeps
/// where the two cross but not how far apart they stand: the same ellipse
/// turned a hair stands furthest from itself a quarter of the way between
/// two feet, a fifth further than at either (5585704198). There the
/// distance is read again along each stretch between two feet.
fn widest(walked: &EllipticCylinder, other: Other, angles: &[f64], gaps: &[f64]) -> f64 {
    let at_feet = gaps.iter().map(|gap| gap.abs()).fold(0.0, f64::max);
    if matches!(other, Other::Round(_)) {
        return at_feet;
    }
    let count = angles.len();
    (0..count)
        .flat_map(|index| {
            let from = angles[index];
            let to = angles.get(index + 1).copied().unwrap_or(angles[0] + TAU);
            (1..STRETCH_READS)
                .map(move |step| from + (to - from) * step as f64 / STRETCH_READS as f64)
        })
        .map(|theta| other.gap(walked.point(DVec2::new(theta, 0.0))).abs())
        .fold(at_feet, f64::max)
}

/// The angle in `bracket` where `side` changes sign, by halving: above
/// nought at its low end when `outside`, below it otherwise.
fn crossing([mut low, mut high]: [f64; 2], outside: bool, side: impl Fn(f64) -> f64) -> f64 {
    let mut middle = (low + high) / 2.0;
    for _ in 0..HALVINGS {
        middle = (low + high) / 2.0;
        if middle <= low || middle >= high {
            break;
        }
        let value = side(middle);
        if value == 0.0 {
            break;
        }
        if (value > 0.0) == outside {
            low = middle;
        } else {
            high = middle;
        }
    }
    middle
}
