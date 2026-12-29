//! A free-form surface against surfaces known without it: a cylinder, a sphere
//! and a torus written as rational patches, each answering in closed form, and
//! polynomials, whose poles over any knots are their blossoms.
//!
//! Closes #1406 — its second criterion's points and normals only; the
//! distances are answered in `tests/nearest.rs` and what is refused in
//! `tests/refused.rs`.
//! - Points and normals of a cylinder, a sphere and a torus written as rational
//!   patches agree with the closed forms to 1e-12 —
//!   `points_normals_and_tangents_of_the_three_round_patches_are_the_closed_forms`

use std::f64::consts::{FRAC_PI_2, FRAC_PI_3};
use std::sync::Arc;

use glam::{DVec2, DVec3, DVec4};

use super::*;
use crate::brep::knots::tests::{blossom, clamped, inserted, running_on, windows};
use crate::brep::surface::Surface;

mod long;
mod nearest;
mod refused;
mod rounded;
mod scaled;

/// How near a closed form a patch within a few tens of the origin stands.
const CLOSE: f64 = 1e-12;

/// The same 3 m out, where one bit of a coordinate is half a CLOSE.
const FAR: f64 = 2e-11;

/// Where a round patch stands: its axis along `z`, its angles from `x`.
#[derive(Clone, Copy, Debug)]
struct Stand {
    origin: DVec3,
    x: DVec3,
    y: DVec3,
    z: DVec3,
    close: f64,
}

impl Stand {
    fn at(&self, place: DVec3) -> DVec3 {
        self.origin + self.along(place)
    }

    fn along(&self, way: DVec3) -> DVec3 {
        self.x * way.x + self.y * way.y + self.z * way.z
    }
}

const UPRIGHT: Stand = Stand {
    origin: DVec3::ZERO,
    x: DVec3::X,
    y: DVec3::Y,
    z: DVec3::Z,
    close: CLOSE,
};

fn stands() -> [Stand; 2] {
    let z = DVec3::new(1.0, -2.0, 2.0) / 3.0;
    let x = DVec3::new(2.0, 2.0, 1.0) / 3.0;
    let leaning = Stand {
        origin: DVec3::new(3000.0, -3000.0, 3000.0),
        x,
        y: z.cross(x),
        z,
        close: FAR,
    };
    [UPRIGHT, leaning]
}

/// Arcs of one circle end to end, each turning by `step`, from the angle
/// `from` on, one between every two of `knots`: a rational quadratic, its inner
/// knots of full multiplicity where the circle is as smooth as anywhere.
#[derive(Clone, Debug)]
struct Arcs {
    from: f64,
    step: f64,
    knots: Vec<f64>,
}

impl Arcs {
    fn count(&self) -> usize {
        self.knots.len() - 1
    }

    /// The poles on the circle of radius one, each with its weight.
    fn poles(&self) -> Vec<(DVec2, f64)> {
        let half = self.step / 2.0;
        (0..=2 * self.count())
            .map(|rank| {
                let way = DVec2::from_angle(self.from + half * rank as f64);
                if rank % 2 == 0 {
                    (way, 1.0)
                } else {
                    (way / half.cos(), half.cos())
                }
            })
            .collect()
    }

    fn written(&self) -> Vec<(f64, usize)> {
        let last = self.count();
        (self.knots.iter().enumerate())
            .map(|(rank, &knot)| (knot, if rank == 0 || rank == last { 3 } else { 2 }))
            .collect()
    }

    /// The angle at `at`, and how fast it turns there.
    fn angle(&self, at: f64) -> (f64, f64) {
        let arc = (0..self.count())
            .rfind(|&arc| self.knots[arc] <= at)
            .unwrap_or(0);
        let width = self.knots[arc + 1] - self.knots[arc];
        let across = (self.step / 4.0).tan();
        let along = (2.0 * (at - self.knots[arc]) / width - 1.0) * across;
        (
            self.from + self.step * (arc as f64 + 0.5) + 2.0 * along.atan(),
            4.0 * across / (width * (1.0 + along * along)),
        )
    }

    /// Every knot, and places between them.
    fn places(&self) -> Vec<f64> {
        (self.knots.windows(2))
            .flat_map(|ends| [0.0, 0.21, 0.5, 0.83].map(|t| ends[0] + (ends[1] - ends[0]) * t))
            .chain(self.knots.last().copied())
            .collect()
    }
}

/// What turns about the axis: a ruling at `radius`, `height` long, or arcs of
/// `radius` about a place `ring` off the axis.
#[derive(Clone, Debug)]
enum Meridian {
    Ruling { radius: f64, height: f64 },
    Round { ring: f64, radius: f64, arcs: Arcs },
}

/// A patch turned about an axis, its closed form beside it: its first
/// parameter turns about the axis, its second runs along the meridian, and its
/// normal points away from the matter a wall or a ball of that shape holds.
#[derive(Clone, Debug)]
struct Turned {
    what: &'static str,
    round: Arcs,
    meridian: Meridian,
}

impl Turned {
    /// The meridian's place and speed as `(ρ, z)` at `v`, and the angle of its
    /// normal off the radius there.
    fn meridian(&self, v: f64) -> (DVec2, DVec2, f64) {
        match &self.meridian {
            Meridian::Ruling { radius, height } => (
                DVec2::new(*radius, height * v),
                DVec2::new(0.0, *height),
                0.0,
            ),
            Meridian::Round { ring, radius, arcs } => {
                let (phi, speed) = arcs.angle(v);
                let way = DVec2::from_angle(phi);
                (
                    DVec2::new(*ring, 0.0) + way * *radius,
                    way.perp() * (*radius * speed),
                    phi,
                )
            }
        }
    }

    fn places(&self) -> Vec<DVec2> {
        let along = match &self.meridian {
            Meridian::Ruling { .. } => vec![0.0, 0.3, 1.0],
            Meridian::Round { arcs, .. } => arcs.places(),
        };
        (self.round.places().iter())
            .flat_map(|&u| along.iter().map(move |&v| DVec2::new(u, v)))
            .collect()
    }

    fn point(&self, at: DVec2, stand: &Stand) -> DVec3 {
        let radial = DVec2::from_angle(self.round.angle(at.x).0);
        let (place, _, _) = self.meridian(at.y);
        stand.at((radial * place.x).extend(place.y))
    }

    fn normal(&self, at: DVec2, stand: &Stand) -> DVec3 {
        let radial = DVec2::from_angle(self.round.angle(at.x).0);
        let (sin, cos) = self.meridian(at.y).2.sin_cos();
        stand.along((radial * cos).extend(sin))
    }

    fn tangents(&self, at: DVec2, stand: &Stand) -> [DVec3; 2] {
        let (theta, turning) = self.round.angle(at.x);
        let radial = DVec2::from_angle(theta);
        let (place, speed, _) = self.meridian(at.y);
        [
            stand.along((radial.perp() * (place.x * turning)).extend(0.0)),
            stand.along((radial * speed.x).extend(speed.y)),
        ]
    }

    fn written(&self, stand: &Stand) -> WrittenSurface {
        let (profile, degree, knots) = match &self.meridian {
            Meridian::Ruling { radius, height } => (
                vec![
                    (DVec2::new(*radius, 0.0), 1.0),
                    (DVec2::new(*radius, *height), 1.0),
                ],
                1,
                vec![(0.0, 2), (1.0, 2)],
            ),
            Meridian::Round { ring, radius, arcs } => (
                (arcs.poles().into_iter())
                    .map(|(way, weight)| (DVec2::new(*ring, 0.0) + way * *radius, weight))
                    .collect(),
                2,
                arcs.written(),
            ),
        };
        let round = self.round.poles();
        let pairs =
            || (round.iter()).flat_map(|&around| profile.iter().map(move |&along| (around, along)));
        WrittenSurface {
            degrees: [2, degree],
            counts: [round.len(), profile.len()],
            poles: pairs()
                .map(|((way, _), (place, _))| stand.at((way * place.x).extend(place.y)))
                .collect(),
            weights: Some(pairs().map(|((_, one), (_, other))| one * other).collect()),
            knots: [self.round.written(), knots],
        }
    }

    fn held(&self, stand: &Stand) -> Surface {
        Surface::Spline(held(self.written(stand)))
    }
}

fn held(written: WrittenSurface) -> SplineSurface {
    SplineSurface::try_from(written).expect("the patch is held")
}

/// Three quarters of a turn, its knots uneven.
fn three_quarters() -> Arcs {
    Arcs {
        from: -0.4,
        step: FRAC_PI_2,
        knots: vec![0.0, 0.3, 2.3, 3.0],
    }
}

/// A wall of radius 10, 25 high.
fn cylinder() -> Turned {
    Turned {
        what: "the cylinder",
        round: three_quarters(),
        meridian: Meridian::Ruling {
            radius: 10.0,
            height: 25.0,
        },
    }
}

/// A ball of radius 10, from 60 degrees under its equator to 60 over it.
fn sphere() -> Turned {
    Turned {
        what: "the sphere",
        round: three_quarters(),
        meridian: Meridian::Round {
            ring: 0.0,
            radius: 10.0,
            arcs: Arcs {
                from: -FRAC_PI_3,
                step: FRAC_PI_3,
                knots: vec![-1.0, 0.0, 0.4],
            },
        },
    }
}

/// A tube of radius 6 about a ring of radius 20, open on three quarters of it.
fn torus() -> Turned {
    Turned {
        what: "the torus",
        round: three_quarters(),
        meridian: Meridian::Round {
            ring: 20.0,
            radius: 6.0,
            arcs: Arcs {
                from: 0.5,
                step: FRAC_PI_2,
                knots: vec![0.0, 1.0, 1.5, 4.0],
            },
        },
    }
}

/// The patch read the other way across: its first parameter for its second.
fn crossed(written: &WrittenSurface) -> WrittenSurface {
    let [rows, columns] = written.counts;
    let ranks: Vec<usize> = (0..columns)
        .flat_map(|column| (0..rows).map(move |row| row * columns + column))
        .collect();
    let [first, second] = written.knots.clone();
    WrittenSurface {
        degrees: [written.degrees[1], written.degrees[0]],
        counts: [columns, rows],
        poles: ranks.iter().map(|&rank| written.poles[rank]).collect(),
        weights: (written.weights.as_ref())
            .map(|weights| ranks.iter().map(|&rank| weights[rank]).collect()),
        knots: [second, first],
    }
}

/// The patch, `at` written once more among the knots of its second parameter.
fn knotted(written: &WrittenSurface, at: f64) -> WrittenSurface {
    let weights = (written.weights.clone()).unwrap_or(vec![1.0; written.poles.len()]);
    let weighted: Vec<DVec4> = (written.poles.iter().zip(weights))
        .map(|(pole, weight)| (*pole * weight).extend(weight))
        .collect();
    let [_, columns] = written.counts;
    let mut knots = Vec::new();
    let mut poles = Vec::new();
    for row in weighted.chunks(columns) {
        let (longer, with) = inserted(row, written.degrees[1], &written.knots[1], at);
        poles.extend(longer);
        knots = with;
    }
    WrittenSurface {
        counts: [written.counts[0], columns + 1],
        weights: (written.weights.is_some()).then(|| poles.iter().map(|pole| pole.w).collect()),
        poles: poles.iter().map(|pole| pole.truncate() / pole.w).collect(),
        knots: [written.knots[0].clone(), knots],
        ..written.clone()
    }
}

#[test]
fn points_normals_and_tangents_of_the_three_round_patches_are_the_closed_forms() {
    for stand in stands() {
        for shape in [cylinder(), sphere(), torus()] {
            let what = shape.what;
            let patch = shape.held(&stand);
            for at in shape.places() {
                let off = patch.point(at).distance(shape.point(at, &stand));
                assert!(off < stand.close, "{what}: its point at {at} is {off} off");

                let turned = (patch.normal(at) - shape.normal(at, &stand)).length();
                assert!(turned < CLOSE, "{what}: its normal at {at} is {turned} off");

                for (tangent, expected) in patch
                    .tangents(at)
                    .into_iter()
                    .zip(shape.tangents(at, &stand))
                {
                    let off = (tangent - expected).length();
                    assert!(
                        off < 10.0 * stand.close,
                        "{what}: it runs by {tangent} at {at}, not {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_patch_read_across_is_the_same_surface_facing_the_other_way() {
    for shape in [cylinder(), sphere(), torus()] {
        let what = shape.what;
        let across = Surface::Spline(held(crossed(&shape.written(&UPRIGHT))));
        for at in shape.places() {
            let there = DVec2::new(at.y, at.x);
            let off = across.point(there).distance(shape.point(at, &UPRIGHT));
            let turned = (across.normal(there) + shape.normal(at, &UPRIGHT)).length();
            assert!(
                off < CLOSE && turned < CLOSE,
                "{what} read across, at {there}: {off} off, its normal {turned}"
            );
        }
    }
}

#[test]
fn inserting_a_knot_changes_no_point_of_a_patch() {
    for shape in [cylinder(), sphere(), torus()] {
        let what = shape.what;
        let mut written = shape.written(&UPRIGHT);
        for (across, knot) in [(false, 0.2), (true, 0.9), (false, 0.35), (true, 0.9)] {
            written = if across {
                crossed(&knotted(&crossed(&written), knot))
            } else {
                knotted(&written, knot)
            };
            let patch = Surface::Spline(held(written.clone()));
            for at in shape.places() {
                let off = patch.point(at).distance(shape.point(at, &UPRIGHT));
                assert!(
                    off < CLOSE,
                    "{what}, {knot} inserted: its point at {at} is {off} off"
                );
            }
        }
    }
}

/// `4u^p v^q + 3u^p - 2v^q + u` over a slanting ground 30 by 20, all of it
/// divided by a bilinear weight when rational.
struct Hill {
    degrees: [usize; 2],
    rational: bool,
    origin: DVec3,
}

/// A term of a polynomial: its factor, and its powers of `u` and of `v`.
type Term = (f64, usize, usize);

impl Hill {
    fn terms(&self) -> [Vec<Term>; 4] {
        let [p, q] = self.degrees;
        let weight: Vec<Term> = if self.rational {
            vec![(1.0, 0, 0), (0.3, 1, 0), (0.2, 0, 1), (0.1, 1, 1)]
        } else {
            vec![(1.0, 0, 0)]
        };
        let placed = |terms: Vec<Term>, origin: f64| {
            let moved = (weight.iter()).map(|&(factor, i, j)| (factor * origin, i, j));
            terms.into_iter().chain(moved).collect()
        };
        [
            placed(vec![(30.0, 1, 0), (3.0, 1, 1)], self.origin.x),
            placed(vec![(20.0, 0, 1), (-2.0, 1, 1)], self.origin.y),
            placed(
                vec![(4.0, p, q), (3.0, p, 0), (-2.0, 0, q), (1.0, 1, 0)],
                self.origin.z,
            ),
            weight.clone(),
        ]
    }

    fn written(&self, knots: [Vec<(f64, usize)>; 2]) -> WrittenSurface {
        let [rows, columns] = [0, 1].map(|way| windows(self.degrees[way], &knots[way]));
        let terms = self.terms();
        let poles: Vec<DVec4> = rows
            .iter()
            .flat_map(|row| columns.iter().map(move |column| (row, column)))
            .map(|(row, column)| {
                DVec4::from_array(terms.each_ref().map(|terms| {
                    (terms.iter())
                        .map(|&(factor, i, j)| factor * blossom(i, row) * blossom(j, column))
                        .sum()
                }))
            })
            .collect();
        WrittenSurface {
            degrees: self.degrees,
            counts: [rows.len(), columns.len()],
            poles: poles.iter().map(|pole| pole.truncate() / pole.w).collect(),
            weights: (self.rational).then(|| poles.iter().map(|pole| pole.w).collect()),
            knots,
        }
    }

    /// The point at `at` and its two derivatives.
    fn at(&self, at: DVec2) -> [DVec3; 3] {
        let terms = self.terms();
        let summed = |of: &dyn Fn(Term) -> f64| {
            DVec4::from_array((terms.each_ref()).map(|terms| terms.iter().map(|&t| of(t)).sum()))
        };
        let run = |x: f64, power: usize| {
            if power == 0 {
                0.0
            } else {
                power as f64 * x.powi(power as i32 - 1)
            }
        };
        let whole = summed(&|(f, i, j)| f * at.x.powi(i as i32) * at.y.powi(j as i32));
        let first = summed(&|(f, i, j)| f * run(at.x, i) * at.y.powi(j as i32));
        let second = summed(&|(f, i, j)| f * at.x.powi(i as i32) * run(at.y, j));
        let point = whole.truncate() / whole.w;
        let divided = |run: DVec4| (run.truncate() - point * run.w) / whole.w;
        [point, divided(first), divided(second)]
    }
}

#[test]
fn a_polynomial_of_any_degrees_over_any_knots_is_itself_near_the_origin_and_3_m_out() {
    let knots = |kind: usize, degree: usize| match kind {
        0 => clamped(degree, &[]),
        1 => clamped(degree, &[(0.1, 1), (0.13, 1), (0.8, 1)]),
        2 => clamped(degree, &[(0.4, degree)]),
        _ => running_on(degree),
    };
    let places = [0.0, 0.11, 0.13, 0.4, 0.6, 0.93, 1.0];
    for (origin, close) in [
        (DVec3::ZERO, CLOSE),
        (DVec3::new(3000.0, -3000.0, 3000.0), FAR),
    ] {
        for rank in 0..200 {
            let degrees = [1 + rank % 5, 1 + rank / 5 % 5];
            let rational = rank / 25 % 2 == 1;
            let hill = Hill {
                degrees,
                rational,
                origin,
            };
            for [one, other] in [[rank / 50, 1], [2, 3 - rank / 50]] {
                let written = hill.written([knots(one, degrees[0]), knots(other, degrees[1])]);
                let patch = Surface::Spline(held(written));
                let what = format!(
                    "degrees {degrees:?}, rational {rational}, knots of the kinds {one} and \
                     {other}, about {origin}"
                );
                for at in places.map(|u| places.map(|v| DVec2::new(u, v))).concat() {
                    let [point, first, second] = hill.at(at);
                    let off = patch.point(at).distance(point);
                    assert!(off < close, "{what}: its point at {at} is {off} off");

                    let normal = first.cross(second).normalize();
                    let turned = (patch.normal(at) - normal).length();
                    assert!(
                        turned < 100.0 * close,
                        "{what}: its normal {turned} at {at}"
                    );

                    let [one, other] = patch.tangents(at);
                    let off = (one - first).length().max((other - second).length());
                    assert!(off < 1e3 * close, "{what}: its tangents {off} off at {at}");
                }
            }
        }
    }
}

#[test]
fn the_tangents_of_a_strip_a_hundred_millionth_wide_are_as_right_as_beside_it() {
    let narrow = [0.5, 0.5 + 1e-8];
    for rational in [false, true] {
        let hill = Hill {
            degrees: [3, 3],
            rational,
            origin: DVec3::ZERO,
        };
        let knots = || clamped(3, &narrow.map(|knot| (knot, 1)));
        let patch = Surface::Spline(held(hill.written([knots(), knots()])));
        let places = [0.2, narrow[0], 0.5 + 0.4e-8, narrow[1], 0.9];
        for at in places.map(|u| places.map(|v| DVec2::new(u, v))).concat() {
            let [_, first, second] = hill.at(at);
            let [one, other] = patch.tangents(at);
            let off = (one - first).length().max((other - second).length());
            assert!(
                off < 1e-10,
                "rational {rational}: its tangents at {at} are {off} off"
            );
        }
    }
}

#[test]
fn a_patch_is_held_as_it_was_written_and_a_clone_of_it_copies_no_pole() {
    let written = torus().written(&stands()[1]);
    let patch = held(written.clone());
    assert_eq!(*patch.written(), written);
    assert_eq!(Surface::Spline(patch.clone()).period(), None);

    let cloned = patch.clone();
    assert!(
        Arc::ptr_eq(&cloned.0, &patch.0),
        "the clone copied its poles"
    );
    assert_eq!(cloned, patch);
    assert_eq!(held(written), patch, "written again, it is the same patch");
}

#[test]
fn two_patches_apart_in_one_pole_weight_or_knot_are_two() {
    let patch = held(torus().written(&UPRIGHT));
    let changes: [fn(&mut WrittenSurface); 3] = [
        |written| written.poles[8].z += 1e-9,
        |written| written.weights.as_mut().expect("it is rational")[8] *= 1.0 + 1e-9,
        |written| written.knots[1][3].0 = 4.000_000_1,
    ];
    for (rank, change) in changes.into_iter().enumerate() {
        let mut written = torus().written(&UPRIGHT);
        change(&mut written);
        assert_ne!(held(written), patch, "change {rank}");
    }
    assert_ne!(held(crossed(patch.written())), patch, "read across");
}
