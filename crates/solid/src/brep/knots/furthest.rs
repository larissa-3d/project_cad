//! The place of a free form furthest along a direction, among those a face
//! holds, and the proof that no other goes further.

use glam::{DVec2, DVec3, Vec4Swizzles};

use super::nearest::{boxes_by_poles, halves, placed};
use super::quotient::Quotient;
use super::{HAIR, Piece};

/// Which places of a free form are looked at.
pub trait Bounded {
    fn holds(&self, at: DVec2) -> bool;
    /// Whether the border runs through the box, or may.
    fn parts(&self, spans: [[f64; 2]; 2]) -> bool;
}

/// Every one of them.
pub struct Whole;

impl Bounded for Whole {
    fn holds(&self, _: DVec2) -> bool {
        true
    }

    fn parts(&self, _: [[f64; 2]; 2]) -> bool {
        false
    }
}

/// The place of `pieces` that goes furthest along `direction`, where it goes
/// further than `beat` by more than a [`HAIR`] and `bounded` holds it: a point
/// no place held goes a hair past. The border is not looked at, what goes
/// furthest there being asked of `beat`.
///
/// A box is dropped where its poles go no further than the best found, where it
/// bends back too little to climb there, or where it stands whole out of what is
/// held; otherwise it is halved. One that climbs one way all over goes furthest
/// on the side it climbs to. Within a piece, or on a knot line it climbs along,
/// a place that climbs is no summit and the box is dropped; on a knot line the
/// other side may fall away too, a ridge blunter than a crease, so that side is
/// looked at alone, then its end where it climbs along it, a corner of four
/// pieces. Where
/// there are too many to tell, the point given is one no place goes past, held
/// or not: what is read off it is too wide and never short.
pub fn furthest(
    pieces: &[Piece],
    direction: DVec3,
    beat: f64,
    bounded: &impl Bounded,
) -> Option<DVec3> {
    let mut lowest = -beat;
    let mut found = None;
    let mut seen = 0;
    let border = [0, 1].map(|way| {
        let ends = pieces.iter().map(|piece| piece.spans[way]);
        ends.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], ends| {
            [low.min(ends[0]), high.max(ends[1])]
        })
    });
    let most = (pieces.first()).map_or(0, |piece| boxes_by_poles(piece.net.poles.len()));
    for piece in pieces {
        let mut left = vec![(piece.net.clone(), piece.spans)];
        while let Some((net, spans)) = left.pop() {
            seen += 1;
            if seen > most {
                return past_all(pieces, direction);
            }
            let quotient =
                Quotient::of(net.map(|pole| DVec2::new(-direction.dot(pole.xyz()), pole.w)));
            if quotient.is_past(lowest - HAIR) {
                continue;
            }
            if let Some((way, side)) = quotient.falls_to() {
                let at = spans[way][side];
                if at == piece.spans[way][side] && at != border[way][side] {
                    let mut line = spans;
                    line[way] = [at; 2];
                    left.push((net.side(way, side == 1), line));
                }
                continue;
            }
            let low = quotient.lowest();
            let at = placed(spans, low);
            let place = net.at(low);
            let point = place.xyz() / place.w;
            if bounded.holds(DVec2::from(at)) {
                if -direction.dot(point) < lowest {
                    lowest = -direction.dot(point);
                    found = Some(point);
                }
            } else if !bounded.parts(spans) {
                continue;
            }
            let limit = lowest - HAIR;
            if net.poles.len() == 1 || quotient.is_past(limit) || quotient.rises_past(limit, low) {
                continue;
            }
            let way = quotient.steepest(limit);
            left.extend(net.halved(way).into_iter().zip(halves(spans, way)));
        }
    }
    found
}

fn past_all(pieces: &[Piece], direction: DVec3) -> Option<DVec3> {
    (pieces.iter().flat_map(|piece| &piece.net.poles))
        .map(|pole| pole.xyz() / pole.w)
        .max_by(|one, other| direction.dot(*one).total_cmp(&direction.dot(*other)))
}
