//! What a patch has to be for the rest of the kernel to rest on it. Each rule
//! is held by poles, never by places tried: what cannot be proven is refused.

use std::collections::VecDeque;

use glam::{DVec2, DVec4, Vec4Swizzles};

use crate::brep::knots::{BOXES, Broken, Net, Piece, Pieces, Slack, extent, long, nearest};

/// By how much the normal may turn at a knot line, in radians.
const TURN: f64 = 1e-6;

/// How many times a piece is halved each way before a fold or a crease no
/// bound rules out is taken for one.
const HALVINGS: usize = 12;

pub fn checked(pieces: &Pieces, slack: &Slack) -> Result<(), Broken> {
    let columns = pieces.ends[1].len() - 1;
    let mut area = 0.0;
    let [mut folded, mut creased] = [false; 2];
    // The far sides of the normals of the last row of pieces: the piece above
    // comes first, the one before last.
    let mut past: VecDeque<[Net<DVec4>; 2]> = VecDeque::new();
    for (rank, piece) in pieces.held.iter().enumerate() {
        let normal = normal(pieces, slack, rank);
        area += covered(piece, &normal);
        if folded {
            continue;
        }
        let near = [
            past.front().filter(|_| rank >= columns),
            past.back().filter(|_| rank % columns != 0),
        ];
        creased = creased
            || (near.into_iter().enumerate()).any(|(way, near)| {
                near.is_some_and(|near| !is_smooth(&near[way], &normal.side(way, false)))
            });
        if past.len() == columns {
            past.pop_front();
        }
        past.push_back([0, 1].map(|way| normal.side(way, true)));
        folded = !is_spread(normal);
    }
    let hair = pieces.hair();
    if area <= hair * pieces.extent() {
        return Err(Broken::Empty);
    }
    let sides = sides(pieces);
    if is_pointed(&sides, hair) {
        return Err(Broken::Pointed);
    }
    if folded {
        return Err(Broken::Folded);
    }
    if creased {
        return Err(Broken::Creased);
    }
    if is_closed(&sides, hair) {
        return Err(Broken::Closed);
    }
    Ok(())
}

/// What [`checked`] says of the sides, two places being one within `hair`.
pub fn open(pieces: &Pieces, hair: f64) -> Result<(), Broken> {
    let sides = sides(pieces);
    if is_pointed(&sides, hair) {
        Err(Broken::Pointed)
    } else if is_closed(&sides, hair) {
        Err(Broken::Closed)
    } else {
        Ok(())
    }
}

/// The first side and the last of each way.
type Sides = [[Vec<Piece>; 2]; 2];

fn sides(pieces: &Pieces) -> Sides {
    [0, 1].map(|way| [false, true].map(|last| side(pieces, way, last)))
}

fn is_pointed(sides: &Sides, hair: f64) -> bool {
    sides.iter().flatten().any(|side| extent(side) <= hair)
}

fn is_closed(sides: &Sides, hair: f64) -> bool {
    let along = |one: &[Piece], other: &[Piece]| is_along(one, other, hair);
    (sides.iter()).any(|[first, last]| along(first, last) || along(last, first))
}

/// `Su x Sv` on a piece, times the cube of its weight, which leaves a
/// polynomial; and last, no less than what rounding may have taken it off by.
///
/// It is the product of three vectors `(x, y, z, reach * w)`, over `reach`: the
/// place and its two runs. Each is off by [`Pieces::rounding`] times what it
/// weighs, and their product by the sum of what each brings to it, besides the
/// bits lost on the way.
fn normal(pieces: &Pieces, slack: &Slack, rank: usize) -> Net<DVec4> {
    let place = &pieces.held[rank].net;
    let [first, second] = [0, 1].map(|way| &pieces.runs[way][rank]);
    let cross = |one: DVec4, other: DVec4| one.xyz().cross(other.xyz());
    let turned = place.times(&first.times(second, cross), |place, turned| {
        turned * place.w
    });
    let across = first.times(&place.times(second, cross), |run, turned| turned * -run.w);
    let along = second.times(&first.times(place, cross), |run, turned| turned * -run.w);

    // How long each is, and how far off.
    let told = |net: &Net<DVec2>| net.map(|pole| DVec2::new(pole.x, pole.y * pieces.rounding));
    let both =
        |one: DVec2, other: DVec2| DVec2::new(one.x * other.x, one.x * other.y + one.y * other.x);
    let runs = told(&slack[0][rank]).times(&told(&slack[1][rank]), both);
    let stood = place.map(|pole| DVec2::new(long(pole, pieces.reach), pole.w));
    let off = told(&stood).times(&runs, both);
    let lost = bits(place.poles.len());

    let poles = (turned.poles.iter().zip(&across.poles).zip(&along.poles)).zip(&off.poles);
    Net {
        counts: turned.counts,
        poles: poles
            .map(|(((&one, &two), &three), off)| {
                (one + two + three).extend((off.y + lost * off.x) / pieces.reach)
            })
            .collect(),
    }
}

/// No less than what rounding takes, over their size, from the normals of a
/// piece of `poles` poles cut, multiplied, summed and halved as they are here,
/// in degrees up to three times its own: 69 (p + q) + 32 + 3 (p + 1) (q + 1) at
/// most, counted one operation after the other.
fn bits(poles: usize) -> f64 {
    (75 * poles) as f64 * f64::EPSILON
}

/// No less than the area of a piece.
fn covered(piece: &Piece, normal: &Net<DVec4>) -> f64 {
    let lightest = (piece.net.poles.iter()).fold(f64::INFINITY, |least, pole| least.min(pole.w));
    let longest = (normal.poles.iter()).fold(0.0, |most: f64, pole| most.max(pole.xyz().length()));
    let [first, second] = piece.spans.map(|[from, to]| to - from);
    longest / lightest.powi(3) * first * second
}

/// Whether the normal is nought nowhere: every pole of each part of it stands
/// on one side of a plane, further from it than rounding can have taken it.
fn is_spread(normal: Net<DVec4>) -> bool {
    normal.holds(2 * HALVINGS, |net| {
        let way = net.poles.iter().sum::<DVec4>().xyz();
        let long = way.length();
        (net.poles
            .iter()
            .all(|pole| pole.xyz().dot(way) > pole.w * long))
        .then_some(true)
    })
}

/// Whether the normal turns by less than [`TURN`] all along a knot line, from
/// what it is `before` it to what it is `after`. The sine and the cosine
/// between the two, over one weight, are polynomials along the line, so the
/// first stays under a share of the second wherever each of its poles does,
/// what rounding may hide counted against it.
fn is_smooth(before: &Net<DVec4>, after: &Net<DVec4>) -> bool {
    let lost = bits(before.poles.len());
    let turns = before.times(after, |one, other| {
        let [turned, onto] = [one.xyz(), other.xyz()];
        let [long, wide] = [turned.length(), onto.length()];
        let off = one.w * (wide + other.w) + long * other.w + lost * long * wide;
        (turned.cross(onto)).extend(TURN * turned.dot(onto) - 2.0 * off)
    });
    let small = |pole: &DVec4| pole.xyz().length() <= pole.w;
    turns.holds(HALVINGS, |net| {
        let ends = [net.poles.first(), net.poles.last()];
        if net.poles.iter().all(small) {
            Some(true)
        } else if ends.into_iter().flatten().all(small) {
            None
        } else {
            Some(false)
        }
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
fn is_along(side: &[Piece], other: &[Piece], hair: f64) -> bool {
    (side.iter()).all(|piece| {
        [0.0, 0.31, 0.77].into_iter().all(|share| {
            let place = piece.net.at([share; 2]);
            let point = place.xyz() / place.w;
            let (foot, proven) = nearest(other, point, hair, &mut { BOXES });
            !proven || foot.is_some_and(|foot| foot.distance <= hair)
        })
    })
}
