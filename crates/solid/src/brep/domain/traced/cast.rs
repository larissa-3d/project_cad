//! A curve cast on a surface: its shadow, found once and proven as it is found
//! (#1415).
//!
//! The curve is cut into polynomials, at its own knots and where its shadow
//! crosses a knot of the patch, and the shadow of each piece is the polynomial
//! through the feet of a few of its points, halved until it stands under the
//! curve. That it does is proven, not sampled. On a patch, the place under the
//! shadow is itself a polynomial of the way along, so its difference to the
//! curve is one, over a positive one, and no longer than the longest of its
//! poles ([`under`]). On an analytic surface, which no polynomial writes, it is
//! measured at more places than the equation of the surface has zeros along
//! the curve: a curve that leaves a plane or a quadric between two of them
//! leaves it at one of them too. How far it slides along the surface from its
//! shadow is read at those places alone.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

use crate::brep::Declined;
use crate::brep::curve::Curve;
use crate::brep::knots::Net;
use crate::brep::surface::{SplineSurface, Surface};
use crate::brep::trace::{Cast, PLACES, Run, Trace};

use places::{POLES, share};
use strands::strands;
use under::under;

mod places;
mod strands;
mod under;

/// What share of the tolerance a shadow may stand off the feet it is drawn
/// through by: what an area is off by, along the whole edge.
const TIGHT: f64 = 2e-4;

/// How many roundings of a place and of a parameter a shadow may be off by besides.
const ROUNDINGS: f64 = 16.0;

/// How much a cast may take at most, in poles read: those of the edge and of a
/// piece of the patch for each piece tried, and the latter again for each box
/// looked at where a foot is searched for all over the patch. What reading one
/// takes grows with the degree: under half a second in all on a cubic patch, a
/// second and a half on one of the highest.
const WORK: usize = 1 << 18;

/// A piece of the curve still to be cast: its poles from the origin of the
/// cast, and where it starts and ends along the trace.
type Left = (Net<DVec4>, [f64; 2]);

/// The curve cast on the surface, from its parameter `from` to `to`:
/// [`Declined::Unsupported`] where it leaves the surface by more than `eps`, or
/// is of a kind not cast, [`Declined::Unproven`] where neither that nor the
/// contrary is told.
pub(super) fn traced(
    curve: &Curve,
    surface: &Surface,
    from: f64,
    to: f64,
    eps: f64,
) -> Result<Trace, Declined> {
    if to < from {
        return Ok(traced(curve, surface, to, from, eps)?.reversed());
    }
    let origin = match surface {
        Surface::Spline(patch) => patch.pieces().origin,
        _ => curve.point(from),
    };
    let read = match surface {
        Surface::Spline(patch) => patch.pieces().held[0].net.poles.len(),
        _ => 0,
    };
    let ground = match surface {
        Surface::Spline(patch) => Ground::Patch(patch),
        Surface::Plane(_) => Ground::Wall(surface, false),
        Surface::Cylinder(_) | Surface::Cone(_) | Surface::Elliptic(_) => {
            Ground::Wall(surface, true)
        }
        Surface::Sphere(_) | Surface::Torus(_) => return Err(Declined::Unsupported),
    };
    let mut left = strands(curve, from, to, origin).ok_or(Declined::Unsupported)?;
    left.reverse();
    let mut caster = Caster {
        ground,
        origin,
        eps,
        last: None,
        off: 0.0,
        read,
        work: WORK,
    };
    let mut runs = Vec::new();
    while caster.work > 0 {
        let Some(piece) = left.pop() else {
            return Ok(Trace::Cast(Arc::new(Cast {
                turns: turns(&runs),
                origin,
                runs,
                off: caster.off,
            })));
        };
        caster.took(piece.0.poles.len() + read);
        match caster.cast(&piece)? {
            Ok(path) => {
                caster.last = Some(path[PLACES - 1]);
                let (edge, ends) = piece;
                runs.push(Run { ends, edge, path });
            }
            Err(share) => left.extend(parted(piece, share).into_iter().rev()),
        }
    }
    Err(Declined::Unproven)
}

fn parted((net, ends): Left, share: f64) -> [Left; 2] {
    let [before, after] = net.parted(0, share);
    let middle = ends[0] + (ends[1] - ends[0]) * share;
    [(before, [ends[0], middle]), (after, [middle, ends[1]])]
}

/// What a curve is cast on: a patch, or an analytic surface and whether its
/// first parameter is an angle.
enum Ground<'a> {
    Patch(&'a SplineSurface),
    Wall(&'a Surface, bool),
}

struct Caster<'a> {
    ground: Ground<'a>,
    origin: DVec3,
    eps: f64,
    /// The last foot found, which the next is sought from.
    last: Option<DVec2>,
    /// The furthest the curve is known to stand from its shadow.
    off: f64,
    /// The poles of a piece of the patch.
    read: usize,
    /// What is left of [`WORK`].
    work: usize,
}

impl Caster<'_> {
    fn took(&mut self, poles: usize) {
        self.work = self.work.saturating_sub(poles);
    }

    /// The poles of the shadow of a whole piece, or at which share of it to cut
    /// it first.
    fn cast(&mut self, (net, _): &Left) -> Result<Result<[DVec2; PLACES], f64>, Declined> {
        let mut feet = [DVec2::ZERO; PLACES];
        let mut near = self.last;
        let mut off: f64 = 0.0;
        for (rank, foot) in feet.iter_mut().enumerate() {
            let point = place(net, share(rank, PLACES)) + self.origin;
            // Where the last piece ended, to the bit: a gap between the two
            // would be an edge the face is not closed by.
            *foot = match self.last {
                Some(last) if rank == 0 => last,
                _ => self.foot(point, near)?,
            };
            off = off.max(self.point(*foot).distance(point));
            near = Some(*foot);
        }
        if let Some(share) = self.crossing(net, &feet) {
            // Finding where takes some twice what trying the piece does.
            self.took(2 * self.read);
            return Ok(Err(share));
        }
        let round = matches!(self.ground, Ground::Wall(_, true));
        if round
            && feet
                .windows(2)
                .any(|two| (two[1].x - two[0].x).abs() > FRAC_PI_2)
        {
            return Ok(Err(0.5));
        }
        let path = self.path(&feet);
        let held = |gap: &f64| *gap <= off + self.room(feet[PLACES / 2]);
        let proven = match self.ground {
            // Most pieces to be halved are seen to be between the feet, for less
            // than the bound costs.
            Ground::Patch(patch) => (Some(self.measured(net, &path, 2 * PLACES - 1)))
                .filter(held)
                .and_then(|_| under(patch, self.eps, net, &path)),
            Ground::Wall(..) => {
                Some(self.measured(net, &path, (2 * net.counts[0]).max(2 * PLACES) + 1))
            }
        };
        match proven.filter(held) {
            Some(proven) => {
                self.off = self.off.max(proven);
                Ok(Ok(path))
            }
            None => Ok(Err(0.5)),
        }
    }

    fn point(&self, at: DVec2) -> DVec3 {
        match self.ground {
            Ground::Patch(patch) => patch.point(at),
            Ground::Wall(wall, _) => wall.point(at),
        }
    }

    /// The foot of `point`, sought beside the last one found and all over where
    /// there is none there.
    fn foot(&mut self, point: DVec3, last: Option<DVec2>) -> Result<DVec2, Declined> {
        let foot = match self.ground {
            Ground::Patch(patch) => {
                let beside = last.map(|last| self.settled(patch, patch.near(point, last)));
                if let Some(foot) = beside.filter(|foot| self.is_on(*foot, point)) {
                    return Ok(foot);
                }
                let allowed = patch.pieces().boxes().min(self.work / self.read);
                let mut left = allowed;
                let foot = patch.nearest_in(point, self.eps, &mut left)?;
                self.took((allowed - left) * self.read);
                foot.map(|foot| self.settled(patch, patch.near(point, foot.at)))
            }
            Ground::Wall(wall, round) => {
                let mut foot = wall.parameters(point);
                if let Some(last) = last.filter(|_| round) {
                    foot.x += TAU * ((last.x - foot.x) / TAU).round();
                }
                Some(foot)
            }
        };
        foot.filter(|foot| self.is_on(*foot, point))
            .ok_or(Declined::Unsupported)
    }

    fn is_on(&self, foot: DVec2, point: DVec3) -> bool {
        self.point(foot).distance(point) <= self.eps
    }

    /// A foot laid on the knot it stands a hair from, so that an edge along the
    /// border is seen to run along it.
    fn settled(&self, patch: &SplineSurface, foot: DVec2) -> DVec2 {
        let hair = self.hair(foot);
        DVec2::from([0, 1].map(|way| {
            let knots = &patch.pieces().ends[way];
            let after = knots.partition_point(|&knot| knot < foot[way]);
            (knots[after.saturating_sub(1)..].iter().take(2))
                .find(|&&knot| (knot - foot[way]).abs() <= hair[way])
                .copied()
                .unwrap_or(foot[way])
        }))
    }

    /// How far a shadow may stand off the feet it is drawn through, near `at`:
    /// [`TIGHT`], and a few times what the place there and the parameters
    /// themselves round to: far from the origin the one is more, over knots far
    /// from nought and close together the other.
    fn room(&self, at: DVec2) -> f64 {
        self.lost(at).0
    }

    /// How much of each parameter is lost in that.
    fn hair(&self, at: DVec2) -> DVec2 {
        let (room, lengths) = self.lost(at);
        room / ROUNDINGS / lengths
    }

    /// The room there, and how long a move of each parameter is.
    fn lost(&self, at: DVec2) -> (f64, DVec2) {
        let [place, first, second] = match self.ground {
            Ground::Patch(patch) => patch.pieces().at(at.to_array()),
            Ground::Wall(wall, _) => {
                let [first, second] = wall.tangents(at);
                [wall.point(at), first, second]
            }
        };
        let lengths = DVec2::new(first.length(), second.length());
        let grain = f64::EPSILON * (place.length() + at.abs().dot(lengths));
        (TIGHT * self.eps + ROUNDINGS * grain, lengths)
    }

    /// Where the shadow first passes a knot of the patch between two feet, its
    /// pieces being polynomials on either side of it alone.
    fn crossing(&self, net: &Net<DVec4>, feet: &[DVec2; PLACES]) -> Option<f64> {
        let Ground::Patch(patch) = self.ground else {
            return None;
        };
        let passed = |rank: usize, way: usize| {
            let [low, high] = [
                feet[rank][way].min(feet[rank + 1][way]),
                feet[rank][way].max(feet[rank + 1][way]),
            ];
            let knots = &patch.pieces().ends[way];
            let after = knots.partition_point(|&knot| knot <= low);
            knots.get(after).copied().filter(|&knot| knot < high)
        };
        let passes = |rank: usize, way: usize, knot: f64| {
            let [mut low, mut high] = [rank, rank + 1].map(|rank| share(rank, PLACES));
            let before = feet[rank][way] < knot;
            loop {
                let middle = (low + high) / 2.0;
                if middle <= low || middle >= high {
                    return middle;
                }
                let foot = patch.near(place(net, middle) + self.origin, feet[rank]);
                if (foot[way] < knot) == before {
                    low = middle;
                } else {
                    high = middle;
                }
            }
        };
        // A foot standing on a knot between two feet either side of it is where
        // the shadow passes it.
        let stands = |rank: usize, way: usize| {
            let on = patch.pieces().ends[way].contains(&feet[rank][way]);
            on && (feet[rank - 1][way] - feet[rank][way]) * (feet[rank + 1][way] - feet[rank][way])
                < 0.0
        };
        (0..PLACES - 1).find_map(|rank| {
            if rank > 0 && (stands(rank, 0) || stands(rank, 1)) {
                return Some(share(rank, PLACES));
            }
            (0..2)
                .filter_map(|way| passed(rank, way).map(|knot| passes(rank, way, knot)))
                .reduce(f64::min)
        })
    }

    /// The polynomial through the feet; straight along one parameter where the
    /// feet stand along it to a hair, so that nothing turns back there by a
    /// rounding.
    fn path(&self, feet: &[DVec2; PLACES]) -> [DVec2; PLACES] {
        let hair = self.hair(feet[0]);
        let mut path = POLES.map(|row| {
            (row.iter().zip(feet))
                .map(|(&share, &foot)| foot * share)
                .sum::<DVec2>()
        });
        [path[0], path[PLACES - 1]] = [feet[0], feet[PLACES - 1]];
        for way in 0..2 {
            if feet
                .iter()
                .all(|foot| (foot[way] - feet[0][way]).abs() <= hair[way])
            {
                path.iter_mut().for_each(|pole| pole[way] = feet[0][way]);
            }
        }
        path
    }

    /// The furthest a piece of the curve stands from its shadow, at so many
    /// `places` along it: on an analytic surface, more than twice its degree.
    fn measured(&self, net: &Net<DVec4>, path: &[DVec2; PLACES], places: usize) -> f64 {
        let run = Run {
            ends: [0.0, 1.0],
            edge: net.clone(),
            path: *path,
        };
        (0..places)
            .map(|rank| {
                let share = share(rank, places);
                let foot = self.point(run.shadow(share)[0]);
                foot.distance(run.stands(share)[0] + self.origin)
            })
            .fold(0.0, f64::max)
    }
}

fn place(net: &Net<DVec4>, share: f64) -> DVec3 {
    let place = net.at([share, 0.0]);
    place.xyz() / place.w
}

/// Where the shadow turns back in its first parameter: each piece halved until
/// its poles only grow or only shrink.
fn turns(runs: &[Run]) -> Vec<f64> {
    let mut turns = Vec::new();
    let mut way = 0.0;
    for run in runs {
        let net = Net {
            counts: [PLACES, 1],
            poles: run.path.map(|pole| pole.x).to_vec(),
        };
        let mut left = vec![(net.run(0), run.ends)];
        while let Some((slopes, ends)) = left.pop() {
            let grows = slopes.poles.iter().any(|&slope| slope > 0.0);
            let shrinks = slopes.poles.iter().any(|&slope| slope < 0.0);
            let middle = (ends[0] + ends[1]) / 2.0;
            if grows && shrinks && middle > ends[0] && middle < ends[1] {
                let [before, after] = slopes.halved(0);
                left.push((after, [middle, ends[1]]));
                left.push((before, [ends[0], middle]));
            } else if grows != shrinks {
                let now = if grows { 1.0 } else { -1.0 };
                if way * now < 0.0 {
                    turns.push(ends[0]);
                }
                way = now;
            }
        }
    }
    turns
}
