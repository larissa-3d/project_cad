//! Whether a patch comes within a tolerance of every place of a flat triangle or
//! of a chord, however its parameters run (#1432). A patch whose speed jumps at
//! a knot, or whose poles weigh unlike, carries the straight lines of its
//! parameters far aside along itself without leaving the plane: what stands over
//! a triangle is then not what its own parameters hold, and is looked for.
//!
//! # What is proven
//!
//! Take a box of the parameters, `way` the normal of the patch in it, and all of
//! it seen along `way`. The four sides of the box are seen each past the flat, on
//! its own side of it: their poles say so, read square to the line between its
//! ends. The four ways out turn round once, so the sides go once round every place
//! of the flat, and the box has a place over each, along `way`. The poles of the
//! box say how far, at most, it stands from the plane of the flat. Where a side
//! falls short of the flat by a little, as along the border of the patch, the line
//! round the box is moved out by that little, which is added.
//!
//! The box is only guessed at, round the feet of the corners. One too small is
//! told by its sides, and one that says too much is parted with the flat.

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

use super::Bends;
use crate::brep::knots::Net;
use crate::brep::knots::bent::{part, ranks, shares};

/// How many times a flat is parted in four at most.
const PARTED: usize = 2;

/// How far past the feet of a flat its box goes, as a share of the flat.
const PAST: f64 = 0.1;

/// Under what cosine the plane of a flat is seen too much from its edge: it is
/// then read off the plane along its longest side that is seen best.
const SEEN: f64 = 0.1;

/// How many steps a foot is looked for in, how many times one is halved, and what
/// share of the tolerance one must come nearer by for another to be worth it.
const STEPS: usize = 16;
const HALVED: usize = 8;
const NEARER: f64 = 1e-3;

impl Bends<'_> {
    /// Whether the patch is proven to come within `within` of all of the flat on
    /// `corners`, two of them the same for a chord, which stand near the places
    /// `at` of its parameters.
    pub(in crate::brep::tessellation) fn covers(
        &self,
        corners: [DVec3; 3],
        at: [DVec2; 3],
        within: f64,
    ) -> bool {
        self.covered(corners, at, within, PARTED)
    }

    fn covered(&self, corners: [DVec3; 3], at: [DVec2; 3], within: f64, left: usize) -> bool {
        let middle = corners.iter().sum::<DVec3>() / 3.0;
        let foot = self.foot(middle, at.iter().sum::<DVec2>() / 3.0);
        if self.patch.point(foot).distance(middle) > within {
            return false;
        }
        if self.off_the_box(corners, at, foot, within) <= within {
            return true;
        }
        if left == 0 {
            return false;
        }
        let between = |one: usize, other: usize| {
            let place = (corners[one] + corners[other]) / 2.0;
            (place, self.foot(place, (at[one] + at[other]) / 2.0))
        };
        let [a, b, c] = [0, 1, 2].map(|rank| (corners[rank], at[rank]));
        let ab = between(0, 1);
        let parts = if corners[1] == corners[2] {
            vec![[a, ab, ab], [ab, b, b]]
        } else {
            let [bc, ca] = [between(1, 2), between(2, 0)];
            vec![[ab, bc, ca], [a, ab, ca], [ab, b, bc], [ca, bc, c]]
        };
        (parts.into_iter()).all(|part| {
            self.covered(
                part.map(|corner| corner.0),
                part.map(|corner| corner.1),
                within,
                left - 1,
            )
        })
    }

    /// The place of the parameters nearest `point`, near enough, from one near it.
    /// A step that does not come nearer is halved: where the patch is run at two
    /// speeds, [`SplineSurface::near`] may go to and fro over the knot for ever.
    ///
    /// [`SplineSurface::near`]: crate::brep::surface::SplineSurface::near
    fn foot(&self, point: DVec3, mut at: DVec2) -> DVec2 {
        let ends = self.patch.pieces().ends.each_ref();
        let low = DVec2::from(ends.map(|ends| ends[0]));
        let high = DVec2::from(ends.map(|ends| ends[ends.len() - 1]));
        let mut off = point - self.patch.point(at);
        for _ in 0..STEPS {
            let mut step = self.patch.pace(at, off);
            let nearer = (0..HALVED).find_map(|_| {
                let next = (at + step).clamp(low, high);
                let left = point - self.patch.point(next);
                step /= 2.0;
                (left.length() < off.length()).then_some((next, left))
            });
            let Some((next, left)) = nearer else {
                break;
            };
            let gained = off.length() - left.length();
            (at, off) = (next, left);
            if gained <= NEARER * self.tolerance {
                break;
            }
        }
        at
    }

    /// No less than how far any place of the flat is from the patch, by the box
    /// round `at`; `INFINITY` as soon as it is known to be past `within`.
    fn off_the_box(&self, corners: [DVec3; 3], at: [DVec2; 3], foot: DVec2, within: f64) -> f64 {
        let pieces = self.patch.pieces();
        let runs = self.patch.tangents(foot);
        let way = runs[0].cross(runs[1]).normalize();
        let long = (corners[1] - corners[0])
            .length()
            .max((corners[2] - corners[0]).length());
        let past = DVec2::from(runs.map(|run| PAST * long / run.length()));
        let ends = pieces.ends.each_ref();
        let low = (at[0].min(at[1]).min(at[2]) - past).max(DVec2::from(ends.map(|ends| ends[0])));
        let high = (at[0].max(at[1]).max(at[2]) + past)
            .min(DVec2::from(ends.map(|ends| ends[ends.len() - 1])));

        // Read along `plane`, a step along `way` counts for itself and one
        // within the plane of the flat for nothing.
        let plane = seen_from(corners, way);
        let read = |place: DVec3| plane.dot(place - corners[0]);
        let flat = corners.map(read);
        let [lowest, highest] = [
            flat.into_iter().fold(f64::INFINITY, f64::min),
            flat.into_iter().fold(f64::NEG_INFINITY, f64::max),
        ];
        // The sides of the box in the order they go round it, each with the way
        // out past the line between its ends.
        let round = [
            low,
            DVec2::new(high.x, low.y),
            high,
            DVec2::new(low.x, high.y),
        ]
        .map(|at| self.patch.point(at));
        let sides = [(1, false), (0, true), (1, true), (0, false)];
        let outs = [0, 1, 2, 3].map(|side| {
            let along = round[(side + 1) % 4] - round[side];
            along.cross(way).normalize()
        });
        if !(0..4).all(|side| outs[side].cross(outs[(side + 1) % 4]).dot(way) > 0.0) {
            return f64::INFINITY;
        }
        let furthest = outs.map(|out| {
            (corners.iter()).fold(f64::NEG_INFINITY, |most: f64, corner| {
                most.max(out.dot(*corner))
            })
        });
        let mut slack = [0.0f64; 4];
        let mut off = 0.0f64;
        let place = |pole: DVec4| pieces.origin + pole.xyz() / pole.w;
        for [row, column, rank] in ranks(&pieces.ends, [low, high]) {
            let piece = &pieces.held[rank];
            let net: Net<DVec4> = part(&piece.net, shares(piece, low.to_array(), high.to_array()));
            for &pole in &net.poles {
                let stands = read(place(pole));
                off = off.max(stands - lowest).max(highest - stands);
            }
            if off > within {
                return f64::INFINITY;
            }
            for (side, &(way, last)) in sides.iter().enumerate() {
                let end = pieces.ends[way][[row, column][way] + usize::from(last)];
                let is_at_the_side = if last {
                    end >= high[way]
                } else {
                    end <= low[way]
                };
                if is_at_the_side {
                    for &pole in &net.side(way, last).poles {
                        slack[side] = slack[side].max(furthest[side] - outs[side].dot(place(pole)));
                    }
                }
            }
        }
        // The least step out of two sides at once, the most of the four corners.
        let slack = (0..4).fold(0.0f64, |most, side| {
            let [one, other] = [side, (side + 1) % 4];
            let across = outs[one].dot(outs[other]);
            let square = slack[one] * slack[one] + slack[other] * slack[other]
                - 2.0 * slack[one] * slack[other] * across;
            most.max(slack[one])
                .max((square / (1.0 - across * across)).sqrt())
        });
        slack.hypot(off + (plane - way).length() * slack)
    }
}

/// The normal of the plane of a flat, as long as makes a step along `way` count
/// for itself.
fn seen_from([a, b, c]: [DVec3; 3], way: DVec3) -> DVec3 {
    let square = (b - a).cross(c - a);
    let normal = if square.dot(way).abs() > SEEN * square.length() {
        square
    } else {
        let long = [b - a, c - b, a - c]
            .into_iter()
            .max_by(|one, other| one.length().total_cmp(&other.length()))
            .and_then(DVec3::try_normalize)
            .unwrap_or_default();
        way - long * way.dot(long)
    };
    normal / normal.dot(way)
}
