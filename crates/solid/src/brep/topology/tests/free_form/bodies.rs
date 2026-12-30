//! Bodies holding a free form, listed by hand as a file would describe them,
//! each with what it measures worked out beside it: no step makes one yet.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use glam::{DVec2, DVec3};

use crate::brep::curve::{Circle, Curve};
use crate::brep::listing::Listing;
use crate::brep::surface::{Cylinder, Surface};
pub(crate) use chart::{Chart, Weighted};
pub(crate) use draft::{Draft, face_of, laid};
pub(crate) use humps::{humped, humps};
pub(crate) use ridge::{CREST, LONG, ridged};
pub(crate) use rule::integral;

pub(crate) mod block;
mod chart;
pub(crate) mod comb;
mod draft;
mod humps;
pub(crate) mod post;
mod ridge;
mod rule;
pub(crate) mod told;

/// What covers a slab, 30 by 20 and 10 high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cover {
    /// A biquadratic patch over the top, its middle pole 5 higher and so its
    /// middle 1.25, and one under the floor as much lower.
    Bulging,
    /// A flat patch at the top, which its parameters run over unevenly:
    /// `x = 30 (0.3 u + 0.7 u²)` and `y = 20 (0.6 v + 0.4 v²)`.
    Flat,
}

/// Which part of the slab is kept of what a slanted cut leaves, the cut
/// running from `(6, 0)` to `(16, 20)`: short of the middle, or past it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Whole,
    Short,
    Past,
}

/// Where the cut stands at `t`, from nought to one across the slab.
pub(crate) fn on_the_cut(t: f64) -> DVec2 {
    DVec2::new(6.0 + 10.0 * t, 20.0 * t)
}

/// How high the bulge stands over the border of the slab it covers.
pub(crate) fn rise(at: DVec2) -> f64 {
    let [u, v] = [at.x / 30.0, at.y / 20.0];
    20.0 * u * (1.0 - u) * v * (1.0 - v)
}

/// A slab's patch covering it, lying from `(0, 0)` to `(30, 20)`.
pub(crate) fn covering(cover: Cover, level: f64, up: f64, chart: &Chart, origin: DVec3) -> Surface {
    let one = vec![(1.0, 0, 0)];
    match cover {
        Cover::Bulging => {
            let high = 20.0 * up;
            let z = vec![
                (level, 0, 0),
                (high, 1, 1),
                (-high, 1, 2),
                (-high, 2, 1),
                (high, 2, 2),
            ];
            let terms = [vec![(30.0, 1, 0)], vec![(20.0, 0, 1)], z, one];
            chart.polynomial([2, 2], &terms, origin)
        }
        Cover::Flat => {
            let terms = [
                vec![(9.0, 1, 0), (21.0, 2, 0)],
                vec![(12.0, 0, 1), (8.0, 0, 2)],
                vec![(level, 0, 0)],
                one,
            ];
            chart.polynomial([2, 2], &terms, origin)
        }
    }
}

/// Where a cover's patch reads the place of it over `at`.
pub(crate) fn read_at(cover: Cover, at: DVec2, chart: &Chart) -> DVec2 {
    let [x, y] = [at.x / 30.0, at.y / 20.0];
    let root = |first: f64, second: f64, value: f64| {
        2.0 * value / (first + (first * first + 4.0 * second * value).sqrt())
    };
    chart.at(match cover {
        Cover::Bulging => DVec2::new(x, y),
        Cover::Flat => DVec2::new(root(0.3, 0.7, x), root(0.6, 0.4, y)),
    })
}

/// The top of a slab, by its rank in the listing, and its floor.
pub(crate) const TOP: usize = 0;
pub(crate) const FLOOR: usize = 1;
/// The side the cut leaves, of a slab cut.
pub(crate) const CUT: usize = 2;

/// The curve the cut runs along on a bulge, over uneven knots:
/// `z = level + up · 20 (0.2 + t/3)(0.8 − t/3) t (1 − t)`.
fn cut_along(level: f64, up: f64) -> Weighted {
    let high = 20.0 * up;
    Weighted::along(
        4,
        [
            vec![(6.0, 0), (10.0, 1)],
            vec![(20.0, 1)],
            vec![
                (level, 0),
                (high * 0.16, 1),
                (high * 0.04, 2),
                (-high * 14.0 / 45.0, 3),
                (high / 9.0, 4),
            ],
        ],
        &[(0.35, 1), (0.9, 2)],
    )
}

/// The slab, `origin` moving all of it.
pub(crate) fn slab(cover: Cover, part: Part, chart: &Chart, origin: DVec3) -> Listing {
    let [start, end] = [0.0, 1.0].map(on_the_cut);
    let far = DVec2::new(30.0, 20.0);
    let ring = match part {
        Part::Whole => [
            DVec2::ZERO,
            DVec2::new(30.0, 0.0),
            far,
            DVec2::new(0.0, 20.0),
        ],
        Part::Short => [start, end, DVec2::new(0.0, 20.0), DVec2::ZERO],
        Part::Past => [end, start, DVec2::new(30.0, 0.0), far],
    };
    let corners: Vec<DVec3> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at.extend(z) + origin))
        .collect();
    let mut draft = Draft::of(&corners);
    if cover == Cover::Bulging && part != Part::Whole {
        let ends = |low: usize| {
            if part == Part::Short {
                [low, low + 1]
            } else {
                [low + 1, low]
            }
        };
        draft.curve(ends(4), cut_along(10.0, 1.0).curve(origin), [0.0, 1.0]);
        draft.curve(ends(0), cut_along(0.0, -1.0).curve(origin), [0.0, 1.0]);
    }
    let top = covering(cover, 10.0, 1.0, chart, origin);
    draft.face(top, !chart.across, &[4, 5, 6, 7]);
    if cover == Cover::Bulging {
        let floor = covering(cover, 0.0, -1.0, chart, origin);
        draft.face(floor, chart.across, &[3, 2, 1, 0]);
    } else {
        draft.flat(&[3, 2, 1, 0]);
    }
    for side in 0..4 {
        let next = (side + 1) % 4;
        draft.flat(&[side, next, next + 4, side + 4]);
    }
    draft.listing()
}

/// The whole bulging slab, its top listed as two faces on one patch, either
/// side of the cut: the first two of the seven.
pub(crate) fn parted_on_top(chart: &Chart) -> Listing {
    let [start, end] = [0.0, 1.0].map(|t| on_the_cut(t).extend(10.0));
    let ring = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]].map(DVec2::from);
    let mut corners: Vec<DVec3> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at.extend(z)))
        .collect();
    corners.extend([start, end]);
    let mut draft = Draft::of(&corners);
    draft.curve([8, 9], cut_along(10.0, 1.0).curve(DVec3::ZERO), [0.0, 1.0]);
    let top = covering(Cover::Bulging, 10.0, 1.0, chart, DVec3::ZERO);
    draft.face(top.clone(), !chart.across, &[4, 8, 9, 7]);
    draft.face(top, !chart.across, &[8, 5, 6, 9]);
    let floor = covering(Cover::Bulging, 0.0, -1.0, chart, DVec3::ZERO);
    draft.face(floor, chart.across, &[3, 2, 1, 0]);
    draft.flat(&[0, 1, 5, 8, 4]);
    draft.flat(&[1, 2, 6, 5]);
    draft.flat(&[2, 3, 7, 9, 6]);
    draft.flat(&[3, 0, 4, 7]);
    draft.listing()
}

/// A cube of 40 under a rational dome, its middle pole 10 higher and twice as
/// heavy, which is its first face.
pub(crate) fn domed(chart: &Chart, origin: DVec3) -> Listing {
    let ring = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]].map(DVec2::from);
    let corners: Vec<DVec3> = [0.0, 40.0]
        .into_iter()
        .flat_map(|z| ring.map(|at| at.extend(z) + origin))
        .collect();
    let bump = |factor: f64| {
        [(1, 1, 1.0), (1, 2, -1.0), (2, 1, -1.0), (2, 2, 1.0)]
            .map(|(i, j, sign)| (4.0 * factor * sign, i, j))
            .to_vec()
    };
    let terms = [
        [vec![(40.0, 1, 0)], bump(20.0)].concat(),
        [vec![(40.0, 0, 1)], bump(20.0)].concat(),
        [vec![(40.0, 0, 0)], bump(60.0)].concat(),
        [vec![(1.0, 0, 0)], bump(1.0)].concat(),
    ];
    let mut draft = Draft::of(&corners);
    let dome = chart.polynomial([2, 2], &terms, origin);
    draft.face(dome, !chart.across, &[4, 5, 6, 7]);
    draft.flat(&[3, 2, 1, 0]);
    for side in 0..4 {
        let next = (side + 1) % 4;
        draft.flat(&[side, next, next + 4, side + 4]);
    }
    draft.listing()
}

/// The arc of radius 4 that rounds the box's long edge, on its near end.
fn round() -> Weighted {
    let pole = |y: f64, z: f64, w: f64| (DVec3::new(0.0, y, z) * w).extend(w);
    Weighted {
        degree: 2,
        poles: vec![
            pole(20.0, 6.0, 1.0),
            pole(20.0, 10.0, FRAC_1_SQRT_2),
            pole(16.0, 10.0, 1.0),
        ],
        knots: vec![(0.0, 3), (1.0, 3)],
    }
}

/// A box of 30 by 20 by 10, one long edge of it rounded at 4: the round its
/// first face, on a rational patch where there is a chart and on a cylinder
/// where there is none, and the two ends after it; the arcs of the ends as
/// circles, or as `written` splines.
pub(crate) fn rounded(chart: Option<&Chart>, written: bool, origin: DVec3) -> Listing {
    let end = [
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 6.0],
        [16.0, 10.0],
        [0.0, 10.0],
    ];
    let corners: Vec<DVec3> = [0.0, 30.0]
        .into_iter()
        .flat_map(|x| end.map(|[y, z]| DVec3::new(x, y, z) + origin))
        .collect();
    let mut draft = Draft::of(&corners);
    for (first, x) in [(0, 0.0), (5, 30.0)] {
        let away = origin + DVec3::X * x;
        if written {
            draft.curve([first + 2, first + 3], round().curve(away), [0.0, 1.0]);
        } else {
            let circle = Circle::about(away + DVec3::new(0.0, 16.0, 6.0), DVec3::X, 4.0);
            let from = circle.parameter(corners[first + 2]);
            draft.curve(
                [first + 2, first + 3],
                Curve::Circle(circle),
                [from, from + FRAC_PI_2],
            );
        }
    }
    let (surface, outward) = match chart {
        Some(chart) => (
            chart.swept(&round(), DVec3::X * 30.0, origin),
            !chart.across,
        ),
        None => {
            let axis = origin + DVec3::new(0.0, 16.0, 6.0);
            (
                Surface::Cylinder(Cylinder::about(axis, DVec3::X, 4.0)),
                true,
            )
        }
    };
    draft.face(surface, outward, &[2, 3, 8, 7]);
    draft.flat(&[4, 3, 2, 1, 0]);
    draft.flat(&[5, 6, 7, 8, 9]);
    draft.flat(&[0, 1, 6, 5]);
    draft.flat(&[1, 2, 7, 6]);
    draft.flat(&[3, 4, 9, 8]);
    draft.flat(&[4, 0, 5, 9]);
    draft.listing()
}

/// The border of the wavy post's section: two parabolas end to end, in line
/// where they join and run through at two speeds.
pub(crate) const WAVE: [[[f64; 2]; 3]; 2] = [
    [[30.0, 0.0], [34.0, 4.0], [31.0, 8.0]],
    [[31.0, 8.0], [28.75, 11.0], [30.0, 20.0]],
];

/// How high the wavy post's roof stands over `at`.
pub(crate) fn roof(at: DVec2) -> f64 {
    10.0 + 0.1 * at.x + 0.05 * at.y
}

/// The wave, each pole as high as `high` says.
fn wave(high: impl Fn(DVec2) -> f64) -> Weighted {
    let [first, second] = WAVE.map(|piece| piece.map(DVec2::from));
    Weighted {
        degree: 2,
        poles: [first[0], first[1], first[2], second[1], second[2]]
            .map(|at| at.extend(high(at)).extend(1.0))
            .to_vec(),
        knots: vec![(0.0, 3), (0.3, 2), (1.0, 3)],
    }
}

/// A post from the ground to a sloping roof, one of its four walls a patch the
/// wave sweeps, which stands past the roof: the wall its first face, its floor
/// and its roof the next two.
pub(crate) fn wavy(chart: &Chart, origin: DVec3) -> Listing {
    let ring = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]].map(DVec2::from);
    let corners: Vec<DVec3> = (ring.map(|at| at.extend(0.0)).into_iter())
        .chain(ring.map(|at| at.extend(roof(at))))
        .map(|corner| corner + origin)
        .collect();
    let mut draft = Draft::of(&corners);
    draft.curve([1, 2], wave(|_| 0.0).curve(origin), [0.0, 1.0]);
    draft.curve([5, 6], wave(roof).curve(origin), [0.0, 1.0]);
    let wall = chart.swept(&wave(|_| 0.0), DVec3::Z * 20.0, origin);
    draft.face(wall, !chart.across, &[1, 2, 6, 5]);
    draft.flat(&[3, 2, 1, 0]);
    draft.flat(&[4, 5, 6, 7]);
    draft.flat(&[0, 1, 5, 4]);
    draft.flat(&[2, 3, 7, 6]);
    draft.flat(&[3, 0, 4, 7]);
    draft.listing()
}
