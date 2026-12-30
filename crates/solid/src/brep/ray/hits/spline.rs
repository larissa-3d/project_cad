//! Where a line meets a free form.
//!
//! Seen along the line, a piece of the patch is a polynomial in the plane, over
//! its weight, and the line one point of it. The poles bound the piece, so it is
//! dropped where a line of that plane has them all on one side and the point on
//! the other. Where every difference of two poles one way turns to the same
//! side of every one the other way, no two places of the piece are seen at one
//! point: the crossing Newton's method finds is the only one. Any other piece
//! is halved, and one seen no larger than the tolerance that neither settles is
//! a doubt, never a line that misses: the line touches the patch there, or runs
//! along it.

use glam::{DVec2, DVec3, DVec4, Vec3Swizzles, Vec4Swizzles};

use super::Hits;
use crate::brep::knots::{Net, Piece, halves, placed};
use crate::brep::surface::SplineSurface;

/// How many steps Newton's method takes at most.
const STEPS: usize = 24;

/// Under what sine between the two ways of a piece they are one to rounding.
const ALIKE: f64 = 1e-12;

/// How many times over the rounding of a place two of them may stand apart and
/// be one: the bits lost in cutting a piece and halving it.
const ROUNDINGS: f64 = 64.0;

/// The pieces and the parts of them looked at are taken off those `left`, and
/// the line is a doubt once none is.
pub(in crate::brep::ray) fn on_spline(
    patch: &SplineSurface,
    origin: DVec3,
    direction: DVec3,
    eps: f64,
    left: &mut usize,
) -> Hits {
    let pieces = patch.pieces();
    let from = origin - pieces.origin;
    let room = ROUNDINGS * (pieces.rounding + f64::EPSILON * from.length());
    let (x, y) = direction.any_orthonormal_pair();
    let mut found: Vec<(f64, DVec3, DVec2)> = Vec::new();
    let seen = |pole: DVec4| {
        let off = pole.xyz() - from * pole.w;
        DVec3::new(x.dot(off), y.dot(off), pole.w)
    };
    let met = (pieces.held.iter()).filter(|piece| !is_passed(piece, from, direction, room));
    for piece in met {
        let mut boxes = vec![(piece.net.map(seen), piece.spans)];
        while let Some((net, spans)) = boxes.pop() {
            match left.checked_sub(1) {
                Some(fewer) => *left = fewer,
                None => return Hits::Along,
            }
            if is_aside(&net, room) {
                continue;
            }
            let runs = [net.run(0), net.run(1)];
            if let Some(share) = only(&net, &runs, room) {
                let at = DVec2::from(placed(spans, share));
                found.push((
                    (patch.point(at) - origin).dot(direction),
                    patch.normal(at),
                    at,
                ));
                continue;
            }
            if is_a_place(&net, eps) {
                return Hits::Along;
            }
            let long = |way: usize| {
                let poles = runs[way].poles.iter();
                poles.fold(0.0, |most: f64, run| most.max(run.xy().length()))
            };
            let way = usize::from(long(1) > long(0));
            boxes.extend(net.halved(way).into_iter().zip(halves(spans, way)));
        }
    }
    found.sort_by(|one, other| one.0.total_cmp(&other.0));
    // On a knot line, or where a piece was halved, both sides find it.
    found.dedup_by(|one, other| {
        let through = |normal: DVec3| normal.dot(direction) > 0.0;
        one.0 - other.0 <= eps && through(one.1) == through(other.1)
    });
    Hits::Many(found)
}

/// Whether the line misses the box of a piece by more than `room`.
fn is_passed(piece: &Piece, from: DVec3, direction: DVec3, room: f64) -> bool {
    let one = (piece.hull[0] - room - from) / direction;
    let other = (piece.hull[1] + room - from) / direction;
    one.min(other).max_element() > one.max(other).min_element()
}

/// Whether all the poles are seen further than `room` to one side of the line:
/// along either way of the piece, where the sides of a small one run.
fn is_aside(net: &Net<DVec3>, room: f64) -> bool {
    let [rows, columns] = net.counts;
    let corner = |row: usize, column: usize| {
        let pole = net.poles[row * columns + column];
        pole.xy() / pole.z
    };
    let [first, second, third, last] = [
        corner(0, 0),
        corner(0, columns - 1),
        corner(rows - 1, 0),
        corner(rows - 1, columns - 1),
    ];
    let ways = [
        (third - first + last - second).perp(),
        (second - first + last - third).perp(),
        first + second + third + last,
    ];
    (ways.into_iter().filter_map(DVec2::try_normalize)).any(|way| {
        let past =
            |sign: f64| (net.poles.iter()).all(|pole| sign * way.dot(pole.xy()) > room * pole.z);
        past(1.0) || past(-1.0)
    })
}

/// Where the piece is seen at the line, from nought to one each way, where it
/// is proven to be at one place only.
fn only(net: &Net<DVec3>, runs: &[Net<DVec3>; 2], room: f64) -> Option<[f64; 2]> {
    let turns = |sign: f64| {
        runs[0].poles.iter().all(|one| {
            runs[1].poles.iter().all(|other| {
                let [one, other] = [one.xy(), other.xy()];
                sign * one.perp_dot(other) > ALIKE * one.length() * other.length()
            })
        })
    };
    if !turns(1.0) && !turns(-1.0) {
        return None;
    }
    let mut at = DVec2::splat(0.5);
    for _ in 0..STEPS {
        let here = net.at(at.to_array()).xy();
        let [first, second] = runs.each_ref().map(|run| run.at(at.to_array()).xy());
        let step = DVec2::new(second.perp_dot(here), here.perp_dot(first)) / first.perp_dot(second);
        // A step past the piece is held to its size, so that one that turns
        // back is not lost.
        at = (at + step).clamp(DVec2::splat(-1.0), DVec2::splat(2.0));
        if step.abs().max_element() < 1e-15 {
            break;
        }
    }
    let at = at.clamp(DVec2::ZERO, DVec2::ONE).to_array();
    let seen = net.at(at);
    (seen.xy().length() <= 8.0 * room * seen.z).then_some(at)
}

/// Whether the piece is seen no larger than `eps`.
fn is_a_place(net: &Net<DVec3>, eps: f64) -> bool {
    let places = || net.poles.iter().map(|pole| pole.xy() / pole.z);
    let low = places().fold(DVec2::INFINITY, DVec2::min);
    let high = places().fold(DVec2::NEG_INFINITY, DVec2::max);
    (high - low).length() <= eps
}
