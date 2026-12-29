//! The curve two perpendicular walls meet along, against a surface:
//! numeric, where lines and circles are closed forms.
//!
//! The distance to the surface is sampled round the component. Its extrema
//! are where its slope changes sign, found by halving. Between two extrema
//! the distance is monotone, so a change of sign there is one crossing, found
//! by halving. An extremum within the tolerance of the surface is a touch by
//! the rule of a line's double root (`touches`): where the curve does not
//! cross on both sides of it, where its two crossings there stand within the
//! tolerance of each other, or where a wall it runs on was decided to touch
//! the surface there. Otherwise it passes a hair through the surface, and
//! crosses it twice (#853). The sampling is fixed, so the same curve gives
//! the same bits; what it can miss is two extrema closer than one step.

use std::f64::consts::TAU;

use glam::DVec3;

use super::{Solved, Touches, touches};
use crate::brep::curve::{Meet, Wall};
use crate::brep::relation::Relation;
use crate::brep::relation::cylinders::cylinders;
use crate::brep::relation::elliptic::walls;
use crate::brep::scale::Scale;
use crate::brep::surface::Surface;

/// Samples per turn of the parameter.
const SAMPLES: usize = 512;
/// Enough halvings to bring any step down to the rounding of the parameter.
const HALVINGS: usize = 64;

pub(super) fn meet_and_surface(
    meet: &Meet,
    surface: &Surface,
    scale: Scale,
    touching: &Touches,
) -> Solved {
    if runs_on(meet, surface, scale) {
        return Solved::Along;
    }
    let Some(period) = meet.period() else {
        return Solved::At(Vec::new());
    };
    let count = SAMPLES * (period / TAU).round() as usize;
    let at = |step: usize| period * step as f64 / count as f64;
    let distance = |t: f64| surface.distance(meet.point(t));
    let slope = |t: f64| gradient(surface, meet.point(t)).dot(meet.derivative(t));

    if (0..count).all(|step| distance(at(step)).abs() <= scale.eps()) {
        return Solved::Along;
    }
    let slopes: Vec<f64> = (0..count).map(|step| slope(at(step))).collect();
    let mut extrema = Vec::new();
    for step in 0..count {
        let (here, next) = (slopes[step], slopes[(step + 1) % count]);
        if here == 0.0 {
            extrema.push(at(step));
        } else if here * next < 0.0 {
            extrema.push(halved(&slope, at(step), at(step + 1)));
        }
    }

    let crossed: Vec<Option<f64>> = (0..extrema.len())
        .map(|index| {
            let from = extrema[index];
            let to = match extrema.get(index + 1) {
                Some(&next) => next,
                None => extrema[0] + period,
            };
            (distance(from) * distance(to) < 0.0).then(|| halved(&distance, from, to))
        })
        .collect();
    let touch = |extremum: f64, either_side: [Option<f64>; 2]| {
        let point = meet.point(extremum);
        let half = match either_side {
            [Some(before), Some(after)] => meet.point(before).distance(meet.point(after)) / 2.0,
            _ => 0.0,
        };
        // The curve may come from inside the surface, so the sign of the
        // distance does not say it passes through: `half` alone does.
        let gap = -surface.distance(point).abs();
        touches(gap, half, touching.here(point, scale), scale)
    };

    let within = |t: f64| {
        let t = t.rem_euclid(period);
        if t < period { t } else { 0.0 }
    };
    let found = touches_and_crossings(&extrema, &crossed, touch)
        .into_iter()
        .map(|(t, touch)| (within(t), touch))
        .collect();
    Solved::At(found)
}

/// Where a closed curve touches a surface and where it crosses it, in turn
/// round it, each with whether it is a touch: `crossed[index]` is the
/// crossing between the extremum `index` and the next, the first after the
/// last. `touch` says whether an extremum is one, from the crossings either
/// side of it; a crossing beside a touch is that touch.
fn touches_and_crossings(
    extrema: &[f64],
    crossed: &[Option<f64>],
    touch: impl Fn(f64, [Option<f64>; 2]) -> bool,
) -> Vec<(f64, bool)> {
    let turns = extrema.len();
    let touched: Vec<bool> = (0..turns)
        .map(|index| {
            let either_side = [crossed[(index + turns - 1) % turns], crossed[index]];
            touch(extrema[index], either_side)
        })
        .collect();
    let mut found = Vec::new();
    for index in 0..turns {
        if touched[index] {
            found.push((extrema[index], true));
        } else if let Some(crossing) = crossed[index]
            && !touched[(index + 1) % turns]
        {
            found.push((crossing, false));
        }
    }
    found
}

/// Whether the surface is one of the two walls the curve runs on.
fn runs_on(meet: &Meet, surface: &Surface, scale: Scale) -> bool {
    match surface {
        Surface::Cylinder(cylinder) => [meet.first, meet.second].iter().any(|own| match own {
            Wall::Cylinder(own) => {
                matches!(cylinders(own, cylinder, scale), Relation::Same { .. })
            }
            Wall::Elliptic(_)
            | Wall::Cone(_)
            | Wall::Sphere(_)
            | Wall::Torus(_)
            | Wall::Plane(_) => false,
        }),
        Surface::Elliptic(oval) => [meet.first, meet.second].iter().any(|own| match own {
            Wall::Elliptic(own) => {
                matches!(walls(own, oval, scale), Relation::Same { .. })
            }
            Wall::Cylinder(_)
            | Wall::Cone(_)
            | Wall::Sphere(_)
            | Wall::Torus(_)
            | Wall::Plane(_) => false,
        }),
        Surface::Cone(cone) => [meet.first, meet.second]
            .iter()
            .any(|own| matches!(own, Wall::Cone(own) if own == cone)),
        Surface::Plane(_) | Surface::Sphere(_) | Surface::Torus(_) | Surface::Spline(_) => false,
    }
}

/// Which way the distance to the surface grows.
fn gradient(surface: &Surface, point: DVec3) -> DVec3 {
    match surface {
        Surface::Plane(plane) => plane.normal,
        Surface::Cylinder(cylinder) => {
            let from = point - cylinder.origin;
            (from - cylinder.axis * cylinder.axis.dot(from)).normalize_or_zero()
        }
        Surface::Cone(cone) => cone.normal(cone.parameters(point).x),
        Surface::Elliptic(wall) => wall.normal(wall.parameters(point).x),
        Surface::Sphere(sphere) => sphere.normal(sphere.parameters(point)),
        Surface::Torus(torus) => torus.normal(torus.parameters(point)),
        Surface::Spline(patch) => patch.normal(patch.parameters(point)),
    }
}

/// Where a function changing sign between `from` and `to` vanishes.
fn halved(function: &impl Fn(f64) -> f64, mut from: f64, mut to: f64) -> f64 {
    let rising = function(from) < 0.0;
    for _ in 0..HALVINGS {
        let middle = (from + to) / 2.0;
        if (function(middle) < 0.0) == rising {
            from = middle;
        } else {
            to = middle;
        }
    }
    (from + to) / 2.0
}
