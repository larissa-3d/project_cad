//! The place of a free form nearest a point, and the proof that no other is
//! nearer.

use glam::{DVec2, DVec3, Vec4Swizzles};

use super::quotient::Quotient;
use super::{HAIR, Piece, Pieces};

/// How many boxes a search looks at before it gives up, up to degree seven
/// each way.
pub const BOXES: usize = 1 << 14;

/// The poles of a piece of degree seven each way.
const LIGHT: usize = 64;

/// How many boxes of `poles` poles a search looks at that takes as much for
/// each as they have, and no longer in all than one of [`LIGHT`] ones.
pub fn boxes_by_poles(poles: usize) -> usize {
    BOXES.min(BOXES * LIGHT / poles)
}

/// The same of a search that multiplies the poles of each box two by two.
pub fn boxes_by_products(poles: usize) -> usize {
    BOXES.min(BOXES * LIGHT * LIGHT / (poles * poles))
}

/// Where a free form comes nearest a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub at: DVec2,
    pub point: DVec3,
    pub distance: f64,
}

impl Pieces {
    /// As [`nearest`], from the origin of the world.
    pub fn nearest(&self, point: DVec3, within: f64, boxes: &mut usize) -> (Option<Foot>, bool) {
        let (foot, proven) = nearest(&self.held, point - self.origin, within, boxes);
        let placed = foot.map(|foot| Foot {
            point: foot.point + self.origin,
            ..foot
        });
        (placed, proven)
    }

    /// The parameters of the nearest foot found, proven or not.
    pub fn parameters(&self, point: DVec3) -> DVec2 {
        (self.nearest(point, f64::INFINITY, &mut self.boxes()).0)
            .map_or(DVec2::ZERO, |foot| foot.at)
    }
}

/// The nearest foot found of `point`, and whether it is proven: that no place
/// of `pieces` is nearer than it by a [`HAIR`], nor than `within`.
///
/// Over a box, the square of the distance less that of the one to beat is a
/// polynomial over a positive one. Its poles bound it, and so does its value
/// at the foot with its slope there and its least bend; a box neither bound
/// clears is halved. Those looked at are taken off `boxes`, and there is no proof
/// once none is left.
pub fn nearest(
    pieces: &[Piece],
    point: DVec3,
    within: f64,
    boxes: &mut usize,
) -> (Option<Foot>, bool) {
    let mut ordered: Vec<(f64, &Piece)> = (pieces.iter())
        .map(|piece| {
            (
                point.distance(point.clamp(piece.hull[0], piece.hull[1])),
                piece,
            )
        })
        .collect();
    ordered.sort_by(|one, other| one.0.total_cmp(&other.0));

    let mut best: Option<Foot> = None;
    for (away, piece) in ordered {
        if away > to_beat(best, within) {
            break;
        }
        let from = piece
            .net
            .map(|pole| (pole.xyz() - point * pole.w).extend(pole.w));
        let mut left = vec![(from, piece.spans)];
        while let Some((net, spans)) = left.pop() {
            if *boxes == 0 {
                return (best, false);
            }
            *boxes -= 1;
            let square = Quotient::of(net.times(&net, |one, other| {
                DVec2::new(one.xyz().dot(other.xyz()), one.w * other.w)
            }));
            if square.is_past(squared(to_beat(best, within))) {
                continue;
            }
            let low = square.lowest();
            let at = placed(spans, low);
            let foot = piece.point(at);
            let distance = foot.distance(point);
            if best.is_none_or(|best| distance < best.distance) {
                best = Some(Foot {
                    at: DVec2::from(at),
                    point: foot,
                    distance,
                });
            }
            let limit = to_beat(best, within);
            if limit <= 0.0 {
                return (best, true);
            }
            let limit = squared(limit);
            if square.is_past(limit) || square.rises_past(limit, low) {
                continue;
            }
            let way = square.most_bent(limit);
            left.extend(net.halved(way).into_iter().zip(halves(spans, way)));
        }
    }
    (best, true)
}

/// How near a place has to stand to be looked for still.
fn to_beat(best: Option<Foot>, within: f64) -> f64 {
    best.map_or(within + HAIR, |best| {
        (within + HAIR).min(best.distance - HAIR)
    })
}

fn squared(length: f64) -> f64 {
    length * length
}

/// The parameters `low` of the way across `spans`.
pub fn placed(spans: [[f64; 2]; 2], low: [f64; 2]) -> [f64; 2] {
    [0, 1].map(|way| spans[way][0] * (1.0 - low[way]) + spans[way][1] * low[way])
}

/// The two halves of `spans` along `way`.
pub fn halves(spans: [[f64; 2]; 2], way: usize) -> [[[f64; 2]; 2]; 2] {
    let middle = (spans[way][0] + spans[way][1]) / 2.0;
    let mut halves = [spans; 2];
    halves[0][way][1] = middle;
    halves[1][way][0] = middle;
    halves
}
