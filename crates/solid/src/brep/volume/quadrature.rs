//! How an integral along a stretch of a curve is read, one way for the volume,
//! the area, the shares of the faces and a length alike.
//!
//! By the eight-point Gauss–Legendre rule, in panels laid from the curve alone
//! where what turns it fast is known ([`panels_on`]). Not on the curve a cone
//! meets another wall along: its parameter turns with the angle about the cone's
//! axis, and where the curve passes a hair from the apex that angle turns
//! nearly half way round within the hair. The rest of the curve, all its length,
//! is then run through in two slivers of the parameter as narrow as that hair is
//! to the wall, wherever the angle puts them. There each panel is cut in two until
//! the rule on it and on its halves agree ([`settled`], #1419).

use std::f64::consts::{PI, TAU};

use crate::brep::curve::Curve;
use crate::brep::surface::Surface;

/// `∫ f` along the stretch of `curve` from `from` to `to`, `f` read at its
/// parameter: on the 1-form of a `surface`, or on anything else read off the
/// curve. No number where it does not settle.
pub(in crate::brep) fn integrated(
    curve: &Curve,
    from: f64,
    to: f64,
    surface: Option<&Surface>,
    f: impl Fn(f64) -> f64,
) -> f64 {
    match (curve, surface) {
        (Curve::Meet(meet), _) if meet.is_along_rulings() => {
            let [first, middle] = [from, (from + to) / 2.0].map(|t| curve.point(t));
            let carried = ROUNDED * first.length() / first.distance(middle);
            settled(from, to, AGREED.max(carried), f)
        }
        (_, Some(surface)) => gauss(panels_on(curve, from, to, surface), f),
        (_, None) => gauss(panels(curve, from, to), f),
    }
}

/// How near the rule on a panel and on its two halves agree, over what `f`
/// adds along the whole stretch taken without its sign. The halves are kept,
/// whose own error is some 2^16 times less, the rule being of the sixteenth
/// order. The bound does not shrink with the panel, so that where `f` is
/// rounding, or breaks at a node of the curve, the panels stop once they are
/// too short for it to count.
const AGREED: f64 = 1e-12;

/// How many roundings of the distance to the origin, over how far the curve
/// runs, they are let off by where that is more: no figure read off its places
/// carries what is under it, and metres away halving on would read rounding.
const ROUNDED: f64 = 16.0 * f64::EPSILON;

/// The panels a stretch is first cut in, and how many may be cut in two in all:
/// four times and more what the worst curve known asks for, that of a hole
/// whose rim passes 1e-8 mm from a cone's point. An ordinary one asks for some
/// two hundred at most, which `volume/tests/cuts.rs` holds (#1419).
const FIRST: u32 = 16;
const CUTS: u32 = 1 << 14;

/// `∫ f` from `from` to `to`, each panel halved until it settles; no number
/// where that takes more than [`CUTS`], as for a free-form face not told.
fn settled(from: f64, to: f64, agreed: f64, f: impl Fn(f64) -> f64) -> f64 {
    // The integral, and that of `f` taken without its sign.
    let rule = |[start, end]: [f64; 2]| {
        let (middle, half) = ((start + end) / 2.0, (end - start) / 2.0);
        let mut read = [0.0; 2];
        for (node, weight) in GAUSS_LEGENDRE {
            for side in [-1.0, 1.0] {
                let term = weight * half * f(middle + side * node * half);
                read = [read[0] + term, read[1] + term.abs()];
            }
        }
        read
    };
    let width = (to - from) / f64::from(FIRST);
    let mut left: Vec<([f64; 2], [f64; 2])> = (0..FIRST)
        .map(|panel| [panel, panel + 1].map(|end| from + width * f64::from(end)))
        .map(|panel| (panel, rule(panel)))
        .collect();
    let mut size: f64 = left.iter().map(|(_, [_, size])| size).sum();
    let mut total = 0.0;
    let mut cut = 0;
    while let Some(([start, end], whole)) = left.pop() {
        let middle = (start + end) / 2.0;
        let panels = [[start, middle], [middle, end]];
        let halves = panels.map(rule);
        let sum = halves[0][0] + halves[1][0];
        size += halves[0][1] + halves[1][1] - whole[1];
        if (sum - whole[0]).abs() <= agreed * size {
            total += sum;
        } else if cut < CUTS {
            cut += 1;
            left.extend([0, 1].map(|half| (panels[half], halves[half])));
        } else {
            return f64::NAN;
        }
    }
    total
}

/// `∫ f` over `panels`, by the eight-point Gauss–Legendre rule on each.
pub(in crate::brep) fn gauss(panels: Vec<[f64; 2]>, f: impl Fn(f64) -> f64) -> f64 {
    let mut total = 0.0;
    for [start, end] in panels {
        let (middle, width) = ((start + end) / 2.0, end - start);
        for (node, weight) in GAUSS_LEGENDRE {
            for side in [-1.0, 1.0] {
                total += weight * f(middle + side * node * width / 2.0) * width / 2.0;
            }
        }
    }
    total
}

/// The panels a stretch is integrated over, from `from` to `to`.
///
/// Equal ones in general. The curve two perpendicular cylinders meet along
/// reaches an end of its span at every multiple of π, where one of its roots
/// vanishes, or nearly: a bore a hair from touching a wall leaves a waist
/// there, which the curve turns through within the square root of that hair
/// of its parameter, much narrower than any equal panel. Its stretch is cut
/// at those places, and each piece in panels halving towards both of its
/// ends, down to far below any waist the kernel keeps apart from a touch.
/// An oval a plane cuts a ring along (#624) is cut too where it runs most
/// steeply: leaning a hair past the planes that cut the ring along two
/// circles, it swings about the axis within a sliver of its parameter, and
/// a ring cut so was two hundredths off half its volume. A free-form curve is
/// never asked for here: it is read by its shadow, between its knots
/// (`spline.rs`).
pub(super) fn panels(curve: &Curve, from: f64, to: f64) -> Vec<[f64; 2]> {
    const EQUAL: usize = 64;
    let meet = match curve {
        Curve::Meet(meet) => meet,
        Curve::Line(_) | Curve::Circle(_) | Curve::Conic(_) | Curve::Spline(_) => {
            let width = (to - from) / EQUAL as f64;
            return (0..EQUAL)
                .map(|panel| [panel, panel + 1].map(|end| from + width * end as f64))
                .collect();
        }
    };
    let (low, high) = (from.min(to), from.max(to));
    let mut inner = every(PI, 0.0, low, high);
    inner.extend(
        meet.steep()
            .into_iter()
            .flat_map(|t| every(TAU, t, low, high)),
    );
    inner.sort_by(f64::total_cmp);
    inner.dedup();
    halved(from, to, inner)
}

/// The panels a stretch of `curve` on `surface` is integrated over: on a
/// sphere, a circle of another axis is cut where it comes nearest each
/// pole, and each piece halved towards both of its ends as the curve two
/// walls meet along is (#805). The angle about the axis turns fastest
/// there, by half a turn within as much of the circle's own parameter as the
/// circle passes from the pole, and over equal panels a ball cut at a slant
/// a twentieth of a unit from its pole was two hundred-thousandths off its
/// volume.
pub(super) fn panels_on(curve: &Curve, from: f64, to: f64, surface: &Surface) -> Vec<[f64; 2]> {
    let (circle, sphere) = match (curve, surface) {
        (Curve::Circle(circle), Surface::Sphere(sphere)) => (circle, sphere),
        (Curve::Line(_) | Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_), _)
        | (
            _,
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Torus(_)
            | Surface::Spline(_),
        ) => return panels(curve, from, to),
    };
    let (low, high) = (from.min(to), from.max(to));
    let mut inner: Vec<f64> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| {
            let pole = sphere.middle() + sphere.axis * (side * sphere.radius) - circle.center;
            let nearest = pole.dot(circle.v).atan2(pole.dot(circle.u));
            every(TAU, nearest, low, high)
        })
        .collect();
    inner.sort_by(f64::total_cmp);
    inner.dedup();
    halved(from, to, inner)
}

/// Every place `at` plus a whole number of `period`s strictly between `low`
/// and `high`, in order.
fn every(period: f64, at: f64, low: f64, high: f64) -> Vec<f64> {
    let first = ((low - at) / period).floor() as i64 + 1;
    (first..)
        .map(|turns| at + period * turns as f64)
        .take_while(|place| *place < high)
        .collect()
}

/// Panels from `from` to `to`, cut at `inner`, in order between them, and
/// halving towards both ends of each piece.
fn halved(from: f64, to: f64, inner: Vec<f64>) -> Vec<[f64; 2]> {
    const HALVINGS: i32 = 40;
    let mut cuts = vec![from];
    cuts.extend(inner);
    cuts.push(to);
    let last = cuts.len() - 1;
    if to < from {
        cuts[1..last].reverse();
    }
    let mut panels = Vec::new();
    for piece in cuts.windows(2) {
        let (start, half) = (piece[0], (piece[1] - piece[0]) / 2.0);
        let mut places: Vec<f64> = (0..=HALVINGS)
            .rev()
            .map(|halving| start + half * 0.5f64.powi(halving))
            .collect();
        places.extend((1..=HALVINGS).map(|halving| piece[1] - half * 0.5f64.powi(halving)));
        places.insert(0, start);
        places.push(piece[1]);
        panels.extend(places.windows(2).map(|pair| [pair[0], pair[1]]));
    }
    panels
}

/// The positive nodes of the eight-point rule on `[-1, 1]`, with their weights.
pub(in crate::brep) const GAUSS_LEGENDRE: [(f64, f64); 4] = [
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
];
