//! What a use of an edge read by its shadow (#1415) adds to the integral over
//! its face, and the 1-form of a face on a free form.
//!
//! A patch has no closed form, and its 1-form is an integral of its own: by
//! Green's theorem again, `−(∫ g dv) du` along the shadow, `g` what a unit of
//! its parameters adds and the inner integral up the second one from where the
//! patch starts. A shadow that keeps its first parameter adds nothing.
//!
//! Both are read piece by piece between the knots of the patch and of the edge,
//! over each of which all is smooth, by the eight-point rule on a whole panel
//! held against its two halves: where the two agree to [`AGREED`] the halves
//! are off by some 2^16 times less, the rule being of the sixteenth order.
//! Where they still do not after [`HALVINGS`], there is no figure.

use glam::{DVec2, DVec3};

use super::Integrand;
use super::closing::{Reading, Run, across};
use super::quadrature::GAUSS_LEGENDRE;
use crate::brep::surface::{SplineSurface, Surface};
use crate::brep::trace::Cast;

/// How near the rule on a panel and on its two halves agree, over what the
/// panel adds.
const AGREED: f64 = 1e-10;

/// What rounding leaves between them, over the largest terms the figure is the
/// difference of.
const ROUNDED: f64 = 1e-13;

const HALVINGS: usize = 24;

/// `∫ f` from `from` to `to`, `f` giving besides its value how large the terms
/// it is made of are; no number where it does not settle.
fn settled(from: f64, to: f64, f: &impl Fn(f64) -> DVec2) -> DVec2 {
    // The value, its terms, and the value taken without its sign.
    let rule = |[start, end]: [f64; 2]| {
        let (middle, half) = ((start + end) / 2.0, (end - start) / 2.0);
        (GAUSS_LEGENDRE.iter())
            .flat_map(|&(node, weight)| [-node, node].map(|node| (node, weight)))
            .map(|(node, weight)| {
                let read = f(middle + node * half);
                read.extend(read.x.abs()) * weight
            })
            .sum::<DVec3>()
            * half
    };
    let mut total = DVec2::ZERO;
    let mut left = vec![([from, to], rule([from, to]), 0)];
    while let Some(([start, end], whole, depth)) = left.pop() {
        let middle = (start + end) / 2.0;
        let panels = [[start, middle], [middle, end]];
        let halves = panels.map(rule);
        let sum = halves[0] + halves[1];
        if (sum.x - whole.x).abs() <= AGREED * sum.z.abs() + ROUNDED * sum.y.abs() {
            total += sum.truncate();
        } else if depth < HALVINGS {
            left.extend([0, 1].map(|half| (panels[half], halves[half], depth + 1)));
        } else {
            return DVec2::NAN;
        }
    }
    total
}

/// The 1-form of a patch at `at`, run past at `pace`, and how large its terms
/// are.
pub(super) fn form(patch: &SplineSurface, integrand: Integrand, at: DVec2, pace: DVec2) -> DVec2 {
    if pace.x == 0.0 {
        return DVec2::ZERO;
    }
    let unit = |up: f64| {
        let here = DVec2::new(at.x, up);
        let [first, second] = patch.tangents(here);
        let turned = first.cross(second);
        match integrand {
            Integrand::Flux => {
                let point = patch.point(here);
                DVec2::new(point.dot(turned), point.length() * turned.length())
            }
            Integrand::Area => DVec2::splat(turned.length()),
        }
    };
    (patch.pieces().ends[1].windows(2))
        .take_while(|span| span[0] < at.y)
        .map(|span| settled(span[0], span[1].min(at.y), &unit))
        .sum::<DVec2>()
        * DVec2::new(-pace.x, pace.x.abs())
}

impl Reading<'_> {
    /// What the edge adds: the 1-form along its shadow and, to a flux, the
    /// strip from the edge across to it, so that however far the two stand
    /// apart the faces either side of the edge close on one line.
    pub(super) fn under(&self, cast: &Cast) -> f64 {
        (cast.runs.iter())
            .map(|run| {
                let read = |share: f64| {
                    let [at, pace, _] = run.shadow(share);
                    let [round, up] = self.surface.tangents(at);
                    let foot: Run = [self.surface.point(at), round * pace.x + up * pace.y];
                    let [stands, speed] = run.stands(share);
                    let edge: Run = [stands + cast.origin, speed];
                    let large = edge[0].length() * speed.length();
                    let own = match self.surface {
                        Surface::Spline(patch) => form(patch, self.integrand, at, pace),
                        wall => DVec2::new(
                            (self.integrand).density(wall, self.anchor, foot[0], foot[1]),
                            large,
                        ),
                    };
                    own + match self.integrand {
                        Integrand::Flux => DVec2::new(across(edge, foot), large * edge[0].length()),
                        Integrand::Area => DVec2::ZERO,
                    }
                };
                settled(0.0, 1.0, &read).x
            })
            .sum()
    }
}
