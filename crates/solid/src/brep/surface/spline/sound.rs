//! What a patch has to be for the rest of the kernel to rest on it. Each rule
//! is held by poles, never by places tried: what cannot be proven is refused.

use glam::{DVec3, DVec4, Vec4Swizzles};

use crate::brep::knots::{Broken, HAIR, Net, Piece, Pieces, extent, nearest};

/// By how much the normal may turn at a knot line, in radians.
const TURN: f64 = 1e-6;

/// How many times a piece is halved each way before a fold or a crease no
/// bound rules out is taken for one.
const HALVINGS: usize = 12;

pub fn checked(pieces: &Pieces) -> Result<(), Broken> {
    let normals: Vec<Net<DVec3>> = (0..pieces.held.len())
        .map(|rank| normal(pieces, rank))
        .collect();
    if area(pieces, &normals) <= HAIR * pieces.extent() {
        return Err(Broken::Empty);
    }
    let sides = [0, 1].map(|way| [false, true].map(|last| side(pieces, way, last)));
    if sides.iter().flatten().any(|side| extent(side) <= HAIR) {
        return Err(Broken::Pointed);
    }
    if !normals.iter().cloned().all(is_spread) {
        return Err(Broken::Folded);
    }
    if !is_smooth(pieces, &normals) {
        return Err(Broken::Creased);
    }
    if (sides.iter()).any(|[first, last]| is_along(first, last) || is_along(last, first)) {
        return Err(Broken::Closed);
    }
    Ok(())
}

/// `Su x Sv` on a piece, times the cube of its weight, which leaves a
/// polynomial.
fn normal(pieces: &Pieces, rank: usize) -> Net<DVec3> {
    let place = &pieces.held[rank].net;
    let [first, second] = [0, 1].map(|way| &pieces.runs[way][rank]);
    let cross = |one: DVec4, other: DVec4| one.xyz().cross(other.xyz());
    let turned = place.times(&first.times(second, cross), |place, turned| {
        turned * place.w
    });
    let across = first.times(&place.times(second, cross), |run, turned| turned * -run.w);
    let along = second.times(&first.times(place, cross), |run, turned| turned * -run.w);
    let poles = turned.poles.iter().zip(&across.poles).zip(&along.poles);
    Net {
        counts: turned.counts,
        poles: poles
            .map(|((&one, &two), &three)| one + two + three)
            .collect(),
    }
}

/// No less than the area of the patch.
fn area(pieces: &Pieces, normals: &[Net<DVec3>]) -> f64 {
    (pieces.held.iter().zip(normals))
        .map(|(piece, normal)| {
            let lightest =
                (piece.net.poles.iter()).fold(f64::INFINITY, |least, pole| least.min(pole.w));
            let longest =
                (normal.poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.length()));
            let [first, second] = piece.spans.map(|[from, to]| to - from);
            longest / lightest.powi(3) * first * second
        })
        .sum()
}

/// Whether the normal is nought nowhere: every pole of each part of it stands
/// on one side of a plane.
fn is_spread(normal: Net<DVec3>) -> bool {
    normal.holds(2 * HALVINGS, |net| {
        let way: DVec3 = net.poles.iter().sum();
        (net.poles.iter().all(|pole| pole.dot(way) > 0.0)).then_some(true)
    })
}

/// Whether the normal turns by less than [`TURN`] all along every inner knot
/// line. The sine and the cosine between the two normals there, over one
/// weight, are polynomials along the line, so the first stays under a share of
/// the second wherever each of its poles does.
fn is_smooth(pieces: &Pieces, normals: &[Net<DVec3>]) -> bool {
    let columns = pieces.ends[1].len() - 1;
    let turns = |way: usize, before: &Net<DVec3>, after: &Net<DVec3>| {
        let [before, after] = [before.side(way, true), after.side(way, false)];
        before.times(&after, |one, other| one.cross(other).extend(one.dot(other)))
    };
    let small = |pole: &DVec4| pole.xyz().length() <= TURN * pole.w;
    (0..normals.len()).all(|rank| {
        let next = [
            (rank + columns < normals.len()).then_some(rank + columns),
            ((rank + 1) % columns != 0).then_some(rank + 1),
        ];
        (next.into_iter().enumerate()).all(|(way, next)| {
            next.is_none_or(|next| {
                turns(way, &normals[rank], &normals[next]).holds(HALVINGS, |net| {
                    let ends = [net.poles.first(), net.poles.last()];
                    if net.poles.iter().all(small) {
                        Some(true)
                    } else if ends.into_iter().flatten().all(small) {
                        None
                    } else {
                        Some(false)
                    }
                })
            })
        })
    })
}

/// The pieces' own sides along one side of the patch.
fn side(pieces: &Pieces, way: usize, last: bool) -> Vec<Piece> {
    let edge = if last { pieces.ends[way].len() - 2 } else { 0 };
    let columns = pieces.ends[1].len() - 1;
    (pieces.held.iter().enumerate())
        .filter(|(rank, _)| [rank / columns, rank % columns][way] == edge)
        .map(|(_, piece)| Piece::of(piece.spans, piece.net.side(way, last)))
        .collect()
}

/// Whether one side runs along the other. One place of it off the other is
/// proof that it does not, so a side that does is never taken for open.
fn is_along(side: &[Piece], other: &[Piece]) -> bool {
    (side.iter()).all(|piece| {
        [0.0, 0.31, 0.77].into_iter().all(|share| {
            let place = piece.net.at([share; 2]);
            let point = place.xyz() / place.w;
            let (foot, proven) = nearest(other, point, HAIR);
            !proven || foot.is_some_and(|foot| foot.distance <= HAIR)
        })
    })
}
