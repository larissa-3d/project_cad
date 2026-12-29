//! The place of a free form furthest along a direction, among those a face
//! holds, and the proof that no other goes further.

use glam::{DVec2, DVec3, Vec4Swizzles};

use super::nearest::{BOXES, halves, placed};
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
/// A box is dropped where its poles go no further than the best found, where
/// it slopes one way all over, where it bends back too little to climb there,
/// or where it stands whole out of what is held; otherwise it is halved. Where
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
    for piece in pieces {
        let mut left = vec![(piece.net.clone(), piece.spans)];
        while let Some((net, spans)) = left.pop() {
            seen += 1;
            if seen > BOXES {
                return past_all(pieces, direction);
            }
            let quotient =
                Quotient::of(net.map(|pole| DVec2::new(-direction.dot(pole.xyz()), pole.w)));
            if quotient.is_past(lowest - HAIR) || quotient.is_sloped() {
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
            if quotient.is_past(limit) || quotient.rises_past(limit, low) {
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
