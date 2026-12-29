//! How far a curve strays from the point halfway along a stretch of it: a
//! bound (`stray.rs`), held here against the curve itself, sampled densely and
//! climbed to its furthest point (#1403). Every kind of pair the bound is
//! asked of is drawn at random, walls all but parallel and spikes along a
//! cone's ruling among them, near the origin and 3 m from it.

use glam::{DVec2, DVec3};

use super::super::*;
use crate::brep::curve::Wall;
use crate::brep::surface::{Cone, Cylinder, EllipticCylinder, Plane, Sphere, Torus};
use crate::soundness::Random;

/// How many pairs of each kind are drawn at each place.
const PAIRS: usize = 150;
/// How many even steps a stretch is sampled at.
const STEPS: usize = 200;
/// What the points of a curve are read to, at 3 m.
const ROUNDING: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    ConeByCylinder,
    ConeByCone,
    ConeByOval,
    Spike,
    Cylinders,
    CylinderByOval,
    Ovals,
    CylinderByBall,
    RingByBore,
    RingBySlant,
}

const KINDS: [Kind; 10] = [
    Kind::ConeByCylinder,
    Kind::ConeByCone,
    Kind::ConeByOval,
    Kind::Spike,
    Kind::Cylinders,
    Kind::CylinderByOval,
    Kind::Ovals,
    Kind::CylinderByBall,
    Kind::RingByBore,
    Kind::RingBySlant,
];

/// Near the origin, and 3 m from it.
const PLACES: [DVec3; 2] = [DVec3::ZERO, DVec3::new(1800.0, -1900.0, 1450.0)];

struct Drawn {
    random: Random,
    place: DVec3,
}

impl Drawn {
    fn from(&mut self, low: f64, high: f64) -> f64 {
        self.random.between(low, high)
    }

    /// A size between two powers of ten, as likely in each.
    fn power(&mut self, low: f64, high: f64) -> f64 {
        10f64.powf(self.from(low, high))
    }

    fn about(&mut self, reach: f64) -> DVec3 {
        let [x, y, z] = [0; 3].map(|_| self.from(-reach, reach));
        DVec3::new(x, y, z)
    }

    fn near(&mut self, reach: f64) -> DVec3 {
        self.place + self.about(reach)
    }

    /// A direction leaning off `axis` by an angle between a thousandth of a
    /// radian and a right angle and more.
    fn leaning(&mut self, axis: DVec3) -> DVec3 {
        (axis + self.about(1.0) * self.power(-3.0, 0.5)).normalize()
    }

    fn cone(&mut self, axis: DVec3) -> Cone {
        let slope = DVec2::from_angle(self.from(0.02, 1.3));
        Cone::through(self.near(2.0), axis, [DVec2::ZERO, slope])
    }

    fn cylinder(&mut self, axis: DVec3) -> Cylinder {
        Cylinder::about(self.near(1.5), axis, self.from(0.2, 2.0))
    }

    fn oval(&mut self, axis: DVec3) -> EllipticCylinder {
        let first = axis.any_orthonormal_vector() * self.from(1.0, 2.0);
        EllipticCylinder::about(self.near(1.5), axis, first, self.from(0.3, 0.9))
    }

    /// A cone and a cylinder holding its apex, leaning by 0.003 to 0.04 off
    /// the ruling it runs along.
    fn spike(&mut self) -> [Wall; 2] {
        let along = self.about(1.0).normalize();
        let side = along.any_orthonormal_vector();
        let [lean, half_angle] = [self.power(-2.5, -1.4), self.from(0.3, 1.1)];
        let radius = self.power(-1.5, 0.0);
        let turned = |angle: f64| along * angle.cos() + side * angle.sin();
        let axis = turned(lean + half_angle);
        let apex = self.near(2.0);
        let foot = apex + side * radius * self.from(-0.9, 0.9);
        let slope = DVec2::from_angle(half_angle);
        [
            Wall::Cone(Cone::through(apex, axis, [DVec2::ZERO, slope])),
            Wall::Cylinder(Cylinder::about(foot, along, radius)),
        ]
    }

    /// A ring, and a cylinder through its tube square to its axis or a plane
    /// through its centre at a slant.
    fn ring(&mut self, bored: bool) -> [Wall; 2] {
        let axis = self.about(1.0).normalize();
        let centre = self.near(1.0);
        let [far, tube] = [5.0, self.from(0.5, 4.8)];
        let ring = Torus::through(
            centre,
            axis,
            DVec2::new(0.0, far),
            tube,
            DVec2::new(0.0, far + tube),
        );
        let out = axis.any_orthonormal_vector();
        let other = if bored {
            let radius = tube * self.from(0.05, 0.9);
            let room = tube - radius;
            let [off, up] = [self.from(-0.7, 0.7) * room, self.from(-0.7, 0.7) * room];
            let foot = centre + out * (far + off) + axis * up;
            Wall::Cylinder(Cylinder::about(foot, axis.cross(out), radius))
        } else {
            let steepest = (tube / far).acos();
            let lean = std::f64::consts::FRAC_PI_2 - self.from(0.02, 0.98) * steepest;
            let normal = out * lean.cos() + axis * lean.sin();
            Wall::Plane(Plane::through(centre, normal).0)
        };
        [other, Wall::Torus(ring)]
    }

    fn pair(&mut self, kind: Kind) -> [Wall; 2] {
        let axis = self.about(1.0).normalize();
        let other = self.leaning(axis);
        match kind {
            Kind::ConeByCylinder => [
                Wall::Cone(self.cone(axis)),
                Wall::Cylinder(self.cylinder(other)),
            ],
            Kind::ConeByCone => [Wall::Cone(self.cone(axis)), Wall::Cone(self.cone(other))],
            Kind::ConeByOval => [
                Wall::Cone(self.cone(axis)),
                Wall::Elliptic(self.oval(other)),
            ],
            Kind::Spike => self.spike(),
            Kind::Cylinders => [
                Wall::Cylinder(self.cylinder(axis)),
                Wall::Cylinder(self.cylinder(other)),
            ],
            Kind::CylinderByOval => [
                Wall::Cylinder(self.cylinder(axis)),
                Wall::Elliptic(self.oval(other)),
            ],
            Kind::Ovals => [
                Wall::Elliptic(self.oval(axis)),
                Wall::Elliptic(self.oval(other)),
            ],
            Kind::CylinderByBall => {
                let ball = Sphere::through(self.near(1.5), DVec3::Z, 0.0, self.from(0.5, 3.0));
                [Wall::Cylinder(self.cylinder(axis)), Wall::Sphere(ball)]
            }
            Kind::RingByBore => self.ring(true),
            Kind::RingBySlant => self.ring(false),
        }
    }
}

fn scale_at(place: DVec3) -> Scale {
    Scale::of(place.length() + 10.0)
}

/// Curves of `kind` at `place`, `pairs` pairs drawn.
fn curves(kind: Kind, place: DVec3, pairs: usize) -> Vec<Meet> {
    let mut drawn = Drawn {
        random: Random::seeded(1403 + kind as u64),
        place,
    };
    let found: Vec<Meet> = (0..pairs)
        .flat_map(|_| {
            let [one, other] = drawn.pair(kind);
            Meeting::of(&one, &other, scale_at(place)).components
        })
        .filter(|meet| meet.period().is_some())
        .collect();
    assert!(found.len() >= pairs / 4, "{kind:?}: {} curves", found.len());
    found
}

/// How far the curve stands at most from its point halfway: the furthest of
/// even samples, then climbed to between its two neighbours.
fn furthest(meet: &Meet, [from, to]: [f64; 2]) -> f64 {
    let middle = meet.point((from + to) / 2.0);
    let off = |t: f64| meet.point(t).distance(middle);
    let step = (to - from) / STEPS as f64;
    let (at, most) = (0..=STEPS)
        .map(|rank| from + step * rank as f64)
        .map(|t| (t, off(t)))
        .max_by(|one, other| one.1.total_cmp(&other.1))
        .expect("a stretch has samples");
    let [mut low, mut high] = [(at - step).max(from), (at + step).min(to)];
    let mut found = most;
    for _ in 0..24 {
        let third = (high - low) / 3.0;
        let [one, other] = [low + third, high - third].map(|t| (t, off(t)));
        found = found.max(one.1).max(other.1);
        if one.1 < other.1 {
            low = one.0;
        } else {
            high = other.0;
        }
    }
    found
}

#[test]
fn no_stretch_of_a_curve_two_walls_meet_along_strays_past_its_bound() {
    let mut faults = Vec::new();
    for kind in KINDS {
        for place in PLACES {
            let eps = scale_at(place).eps();
            let mut stretches = Random::seeded(kind as u64);
            let (mut asked, mut bounded) = (0, 0);
            for meet in curves(kind, place, PAIRS) {
                let period = meet.period().expect("a component closes on itself");
                for _ in 0..5 {
                    let from = stretches.between(0.0, period);
                    let to = from + period * 10f64.powf(stretches.between(-5.0, 0.0));
                    asked += 1;
                    let Some(stray) = meet.stray(from, to, eps) else {
                        continue;
                    };
                    bounded += 1;
                    let most = furthest(&meet, [from, to]);
                    if most > stray + ROUNDING {
                        faults.push(format!(
                            "{kind:?}, {meet:?} from {from} to {to}: {most} past {stray}"
                        ));
                    }
                }
            }
            assert!(
                2 * bounded > asked,
                "{kind:?} at {place}: {bounded} of {asked} stretches have a bound"
            );
        }
    }
    assert!(
        faults.is_empty(),
        "{} past: {:#?}",
        faults.len(),
        &faults[..faults.len().min(5)]
    );
}

/// Walls that touch, or miss a touch by a hair: where a curve crosses itself,
/// or all but does, neither wall leaves the other but slowly.
fn touching() -> Vec<(String, [Wall; 2])> {
    let post = Cylinder::about(DVec3::ZERO, DVec3::Z, 2.0);
    let mut found = Vec::new();
    for off in [0.0, 1e-9, 1e-7, 1e-5, 1e-3] {
        let bar = |axis: DVec3| Wall::Cylinder(Cylinder::about(DVec3::ZERO, axis, 2.0 - off));
        found.push((format!("equal but for {off}"), [post.into(), bar(DVec3::X)]));
        let slanted = DVec3::new(1.0, 0.0, 1.0).normalize();
        found.push((
            format!("equal but for {off}, at a slant"),
            [post.into(), bar(slanted)],
        ));
        let (sin, cos) = ((0.25f64).asin() - 0.1 + off).sin_cos();
        let slope = DVec2::from_angle(0.1);
        let pin = Cone::through(
            DVec3::new(0.0, 0.0, 8.0),
            DVec3::new(sin, 0.0, -cos),
            [DVec2::ZERO, slope],
        );
        let rod = Cylinder::about(DVec3::ZERO, DVec3::Y, 2.0);
        found.push((
            format!("a pin touching a rod but for {off}"),
            [Wall::Cone(pin), rod.into()],
        ));
    }
    found
}

/// Whether a stretch halved no more than `left` times comes to pieces that
/// each have a bound no more than `fine`.
fn comes_to(meet: &Meet, [from, to]: [f64; 2], eps: f64, fine: f64, left: usize) -> bool {
    if meet.stray(from, to, eps).is_some_and(|stray| stray <= fine) {
        return true;
    }
    let middle = (from + to) / 2.0;
    left > 0
        && [[from, middle], [middle, to]]
            .into_iter()
            .all(|half| comes_to(meet, half, eps, fine, left - 1))
}

/// How long a curve is, its period in even steps.
fn length(meet: &Meet, period: f64) -> f64 {
    let at = |rank: usize| meet.point(period * rank as f64 / STEPS as f64);
    (0..STEPS).map(|rank| at(rank).distance(at(rank + 1))).sum()
}

/// Half as many again as the most any curve here takes, a spike's 16.
const HALVINGS: usize = 24;

#[test]
fn a_curve_halved_over_and_over_comes_to_a_bound_as_fine_as_asked() {
    let mut drawn: Vec<(String, Meet, f64)> = Vec::new();
    for kind in KINDS {
        for place in PLACES {
            let eps = scale_at(place).eps();
            let curves = curves(kind, place, 12).into_iter();
            drawn.extend(curves.map(|meet| (format!("{kind:?} at {place}"), meet, eps)));
        }
    }
    for (what, [one, other]) in touching() {
        let scale = scale_at(DVec3::ZERO);
        let curves = Meeting::of(&one, &other, scale).components.into_iter();
        let before = drawn.len();
        drawn.extend(curves.map(|meet| (what.clone(), meet, scale.eps())));
        assert!(drawn.len() > before, "{what}: no curve");
    }
    let mut faults = Vec::new();
    for (what, meet, eps) in drawn {
        let period = meet.period().expect("a component closes on itself");
        let fine = length(&meet, period) / 32.0;
        if !comes_to(&meet, [0.0, period], eps, fine, HALVINGS) {
            faults.push(format!("{what}, {meet:?}: no bound of {fine}"));
        }
    }
    assert!(faults.is_empty(), "{} endless: {faults:#?}", faults.len());
}

/// How many times the furthest point of an ordinary stretch its bound may be.
/// A bound twice as wide costs one halving more, so within 8 a bore is told
/// apart from what it misses in no more than three halvings past the least a
/// bound could take; the widest here is under 6.
const LOOSE: f64 = 8.0;

/// Holes drilled as parts have them: square to a wall, at a slant through it
/// and off its axis, and through a cone and a ring.
fn bores() -> Vec<(&'static str, [Wall; 2])> {
    let post = Wall::Cylinder(Cylinder::about(DVec3::ZERO, DVec3::Z, 10.0));
    let drill = |foot: DVec3, axis: DVec3, radius: f64| {
        Wall::Cylinder(Cylinder::about(foot, axis.normalize(), radius))
    };
    let taper = Cone::through(
        DVec3::ZERO,
        DVec3::Z,
        [DVec2::new(0.0, 10.0), DVec2::new(20.0, 6.0)],
    );
    let ring = Torus::through(
        DVec3::ZERO,
        DVec3::Z,
        DVec2::new(0.0, 20.0),
        5.0,
        DVec2::new(0.0, 25.0),
    );
    vec![
        ("square", [post, drill(DVec3::ZERO, DVec3::X, 3.0)]),
        ("off the axis", [post, drill(DVec3::Y * 4.0, DVec3::X, 3.0)]),
        (
            "at a slant",
            [post, drill(DVec3::ZERO, DVec3::new(1.0, 0.0, 0.6), 3.0)],
        ),
        (
            "through a cone",
            [
                Wall::Cone(taper),
                drill(DVec3::new(0.0, 1.0, 8.0), DVec3::X, 2.0),
            ],
        ),
        (
            "through a ring",
            [
                drill(DVec3::new(20.0, 0.0, 1.0), DVec3::Y, 2.0),
                Wall::Torus(ring),
            ],
        ),
    ]
}

#[test]
fn an_ordinary_bore_s_bound_is_not_far_past_the_curve() {
    let scale = Scale::of(40.0);
    for (what, [one, other]) in bores() {
        let curves = Meeting::of(&one, &other, scale).components;
        assert!(!curves.is_empty(), "{what}: no curve");
        for meet in curves {
            let period = meet.period().expect("a component closes on itself");
            for count in [32, 128, 1024] {
                let step = period / f64::from(count);
                for rank in 0..count {
                    let stretch = [rank, rank + 1].map(|rank| step * f64::from(rank));
                    let stray = (meet.stray(stretch[0], stretch[1], scale.eps()))
                        .unwrap_or_else(|| panic!("{what}: no bound over {stretch:?}"));
                    let most = furthest(&meet, stretch);
                    assert!(
                        stray <= LOOSE * most,
                        "{what}: {stray} over {stretch:?}, where the curve strays by {most}"
                    );
                }
            }
        }
    }
}
