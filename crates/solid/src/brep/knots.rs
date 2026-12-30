//! A spline cut at its knots into polynomial pieces, which the free-form curve
//! and the free-form surface are read through. Everything is held weighted,
//! `(wx, wy, wz, w)`, from the first pole rather than from the origin, so that
//! a part 3 m away reads as well as one beside it. A curve is a surface that
//! does not run its second way.

pub mod bent;
mod furthest;
mod near;
mod nearest;
mod net;
mod quotient;

use std::fmt;

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

pub use furthest::{Bounded, Whole, furthest};
pub use near::solved;
pub use nearest::{BOXES, Foot, boxes_by_products, halves, nearest, placed};
use net::shares_and_under;
pub use net::{Net, Pole, binomials};

/// How near two places of a free form are one, in millimetres.
pub const HAIR: f64 = 1e-9;

/// The highest degree read, a file's own limit in most programs that write one.
pub const HIGHEST: usize = 25;

/// Why a free form is not held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// The counts disagree, the degree is past 25, the knots do not grow or
    /// leave no range, a number is not one, or a weight is not above nought.
    Malformed,
    /// A curve of no length, or a patch of no area.
    Empty,
    /// The normal turns at a knot line, or cannot be told not to.
    Creased,
    /// The two ways of the patch run along each other somewhere.
    Folded,
    /// Two opposite sides are one.
    Closed,
    /// A side is a single point.
    Pointed,
}

/// The case's own name, which `serde` asks for: what a reader is told is the
/// interface's to say.
impl fmt::Display for Broken {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, to)
    }
}

/// One polynomial piece.
#[derive(Debug)]
pub struct Piece {
    pub spans: [[f64; 2]; 2],
    pub net: Net<DVec4>,
    /// The box the poles stand in, and so the piece.
    pub hull: [DVec3; 2],
}

impl Piece {
    pub fn of(spans: [[f64; 2]; 2], net: Net<DVec4>) -> Piece {
        let places = || net.poles.iter().map(|pole| pole.xyz() / pole.w);
        let hull = [
            places().fold(DVec3::INFINITY, DVec3::min),
            places().fold(DVec3::NEG_INFINITY, DVec3::max),
        ];
        Piece { spans, net, hull }
    }

    /// The parameters `at` within the piece, from nought to one.
    fn within(&self, at: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|way| {
            let [from, to] = self.spans[way];
            (at[way] - from) / (to - from)
        })
    }

    pub fn point(&self, at: [f64; 2]) -> DVec3 {
        let place = self.net.at(self.within(at));
        place.xyz() / place.w
    }
}

/// A spline as its pieces, row by row.
#[derive(Debug)]
pub struct Pieces {
    /// The first pole, which every piece is told from.
    pub origin: DVec3,
    /// Where the pieces start each way, and where the last one ends.
    pub ends: [Vec<f64>; 2],
    pub held: Vec<Piece>,
    /// How fast each piece runs each way, by the parameter as it was written.
    pub runs: [Vec<Net<DVec4>>; 2],
    /// The furthest a pole stands from the first.
    pub reach: f64,
    /// How far rounding takes a pole from where it was meant, over its weight,
    /// or the difference of two over both of theirs. A coordinate is written to
    /// a bit of its own size, however near the first pole it stands, and
    /// reading it loses a few bits of its distance to that one.
    pub rounding: f64,
}

/// What bounds the rounding of each piece's two runs, cut as they are: the
/// length of their poles, as [`Pieces::long`] tells it, and the weights of the
/// two each is the difference of, added.
pub type Slack = [Vec<Net<DVec2>>; 2];

/// What is written of a spline, its two ways side by side.
pub struct Written<'a> {
    pub degrees: [usize; 2],
    pub counts: [usize; 2],
    pub poles: &'a [DVec3],
    pub weights: Option<&'a [f64]>,
    pub knots: [&'a [(f64, usize)]; 2],
}

impl Pieces {
    /// Every pole, weight, degree and knot answers for the others, or the
    /// spline is [`Broken::Malformed`].
    pub fn of(written: &Written) -> Result<(Pieces, Slack), Broken> {
        Pieces::read(written).ok_or(Broken::Malformed)
    }

    fn read(written: &Written) -> Option<(Pieces, Slack)> {
        let Written {
            degrees,
            counts,
            poles,
            weights,
            knots,
        } = *written;
        let origin = *poles.first()?;
        let unit = weights.map_or(1.0, power_under);
        let sound = counts[0].checked_mul(counts[1]) == Some(poles.len())
            && poles.iter().all(|pole| pole.is_finite())
            && weights.is_none_or(|weights| {
                weights.len() == poles.len() && weights.iter().all(|weight| weight / unit > 0.0)
            });
        if !sound {
            return None;
        }
        let laid = [
            laid_out(degrees[0], counts[0], knots[0])?,
            laid_out(degrees[1], counts[1], knots[1])?,
        ];
        let spans = [0, 1].map(|way| -> Vec<usize> {
            (degrees[way]..counts[way])
                .filter(|&at| laid[way][at] < laid[way][at + 1])
                .collect()
        });
        let ends = [0, 1].map(|way| {
            (spans[way].iter())
                .chain([&counts[way]])
                .map(|&at| laid[way][at])
                .collect::<Vec<f64>>()
        });

        let weighted = Net {
            counts,
            poles: (poles.iter().enumerate())
                .map(|(rank, &pole)| {
                    let weight = weights.map_or(1.0, |weights| weights[rank] / unit);
                    ((pole - origin) * weight).extend(weight)
                })
                .collect(),
        };
        let laid = [&laid[0][..], &laid[1][..]];
        let nets = cut(&weighted, degrees, laid, &spans);
        let furthest = |of: fn(DVec3, DVec3) -> f64| {
            (poles.iter()).fold(0.0, |most: f64, &pole| most.max(of(pole, origin)))
        };
        let reach = furthest(|pole, origin| pole.distance(origin));
        let written = furthest(|pole, _| pole.abs().max_element());
        let run = |way| slopes(&weighted, degrees, laid, &spans, way, |one, two| two - one);
        let slack = [0, 1].map(|way| {
            slopes(&weighted, degrees, laid, &spans, way, |one, two| {
                DVec2::new(long(two - one, reach), one.w + two.w)
            })
        });
        let boxes = (ends[0].windows(2))
            .flat_map(|first| ends[1].windows(2).map(move |second| [first, second]));
        let held = (boxes.zip(nets))
            .map(|(spans, net)| Piece::of(spans.map(|span| [span[0], span[1]]), net))
            .collect();
        let pieces = Pieces {
            origin,
            ends,
            held,
            runs: [run(0), run(1)],
            reach,
            rounding: f64::EPSILON * (written + 5.0 * reach),
        };
        Some((pieces, slack))
    }

    /// The point at `at` and how fast it runs each way; past the last knots,
    /// those of the border.
    pub fn at(&self, at: [f64; 2]) -> [DVec3; 3] {
        let at = [0, 1].map(|way| {
            let ends = &self.ends[way];
            at[way].clamp(ends[0], ends[ends.len() - 1])
        });
        let rank = self.rank_at(at);
        let within = self.held[rank].within(at);
        let net = &self.held[rank].net;
        let [first, second] = [0, 1].map(|way| shares_and_under(net.counts[way], within[way]));
        let place = net.weighed(&first[0], &second[0]);
        let point = place.xyz() / place.w;
        let shares = [[&first[1], &second[0]], [&first[0], &second[1]]];
        let [first, second] = [0, 1].map(|way| {
            let run = self.runs[way][rank].weighed(shares[way][0], shares[way][1]);
            (run.xyz() - point * run.w) / place.w
        });
        [self.origin + point, first, second]
    }

    /// The piece `at` is read on: of two either side of a knot, the later one.
    pub fn piece_at(&self, at: [f64; 2]) -> &Piece {
        &self.held[self.rank_at(at)]
    }

    fn rank_at(&self, at: [f64; 2]) -> usize {
        let [row, column] = [0, 1].map(|way| {
            let ends = &self.ends[way];
            ends.partition_point(|&end| end <= at[way])
                .clamp(1, ends.len() - 1)
                - 1
        });
        row * (self.ends[1].len() - 1) + column
    }

    /// How many boxes a search of them looks at.
    pub fn boxes(&self) -> usize {
        boxes_by_products(self.held[0].net.poles.len())
    }

    /// How near two places are one: a [`HAIR`], or what rounding may part them
    /// by, cut and searched for, where they stand far from the origin.
    pub fn hair(&self) -> f64 {
        HAIR.max(100.0 * self.rounding)
    }

    /// The longest line of the box everything stands in.
    pub fn extent(&self) -> f64 {
        extent(&self.held)
    }
}

/// How long a weighted place or run is, its weight counting for the `reach` of
/// the poles.
pub fn long(pole: DVec4, reach: f64) -> f64 {
    pole.xyz().extend(pole.w * reach).length()
}

/// The longest line of the box `pieces` stand in.
pub fn extent(pieces: &[Piece]) -> f64 {
    let low = (pieces.iter()).fold(DVec3::INFINITY, |low, piece| low.min(piece.hull[0]));
    let high = (pieces.iter()).fold(DVec3::NEG_INFINITY, |high, piece| high.max(piece.hull[1]));
    (high - low).length()
}

/// The power of two under the largest weight. The weights are read over it, so
/// that their cubes stay numbers, and dividing by it changes no bit of them.
fn power_under(weights: &[f64]) -> f64 {
    let largest = (weights.iter()).fold(0.0, |most: f64, &weight| most.max(weight));
    f64::from_bits(largest.to_bits() & f64::INFINITY.to_bits()).max(f64::MIN_POSITIVE)
}

/// Each knot as many times as it counts, where the knots answer for `count`
/// poles, break the spline nowhere and leave it a range.
fn laid_out(degree: usize, count: usize, knots: &[(f64, usize)]) -> Option<Vec<f64>> {
    let last = knots.len().checked_sub(1)?;
    let sound = degree <= HIGHEST
        && count > degree
        && knots.iter().all(|knot| knot.0.is_finite())
        && knots.windows(2).all(|pair| pair[0].0 < pair[1].0)
        && (knots.iter().enumerate()).all(|(rank, &(_, times))| {
            let most = if rank == 0 || rank == last {
                degree + 1
            } else {
                degree
            };
            (1..=most).contains(&times)
        })
        && knots.iter().map(|knot| knot.1).sum::<usize>() == count + degree + 1;
    let laid: Vec<f64> = (knots.iter().filter(|_| sound))
        .flat_map(|&(value, times)| std::iter::repeat_n(value, times))
        .collect();
    (sound && laid[degree] < laid[count]).then_some(laid)
}

/// The poles of every piece, each a mean of those written.
fn cut<T: Pole>(
    net: &Net<T>,
    degrees: [usize; 2],
    laid: [&[f64]; 2],
    spans: &[Vec<usize>; 2],
) -> Vec<Net<T>> {
    let columns = net.counts[1];
    (spans[0].iter())
        .flat_map(|&row| {
            let rows = Net {
                counts: [degrees[0] + 1, columns],
                poles: net.poles[(row - degrees[0]) * columns..(row + 1) * columns].to_vec(),
            };
            let strip = rows.along(0, |line| piece(line, laid[0], row));
            (spans[1].iter()).map(move |&column| {
                strip.along(1, |line| {
                    piece(&line[column - degrees[1]..=column], laid[1], column)
                })
            })
        })
        .collect()
}

/// What `of` makes of each two poles next to each other `way`, over the knots
/// between them: how fast each piece runs, where it is their difference.
/// Taken over the knots as they were written and cut afterwards: on a piece a
/// hundred millionth wide, the differences of its own poles keep half their
/// figures.
fn slopes<R: Pole>(
    net: &Net<DVec4>,
    degrees: [usize; 2],
    laid: [&[f64]; 2],
    spans: &[Vec<usize>; 2],
    way: usize,
    of: impl Fn(DVec4, DVec4) -> R,
) -> Vec<Net<R>> {
    let degree = degrees[way];
    if degree == 0 {
        return vec![Net::default(); spans[0].len() * spans[1].len()];
    }
    let run = net.along(way, |line| {
        (line.windows(2).enumerate())
            .map(|(rank, pair)| {
                let over = laid[way][rank + degree + 1] - laid[way][rank + 1];
                of(pair[0], pair[1]) * (degree as f64 / over)
            })
            .collect()
    });
    let (mut degrees, mut laid, mut spans) = (degrees, laid, spans.clone());
    degrees[way] -= 1;
    laid[way] = &laid[way][1..laid[way].len() - 1];
    spans[way].iter_mut().for_each(|span| *span -= 1);
    cut(&run, degrees, laid, &spans)
}

/// The poles of the piece between the knots `span` and `span + 1`, out of the
/// `line` of those that weigh on it: their blossom at its first end so many
/// times and at its second the others. Each share is a quotient of its own, so
/// that it is off by a few bits of itself however small it is.
fn piece<T: Pole>(line: &[T], laid: &[f64], span: usize) -> Vec<T> {
    let degree = line.len() - 1;
    (0..=degree)
        .map(|rank| {
            let mut held = line.to_vec();
            for round in 1..=degree {
                let at = laid[if round <= rank { span + 1 } else { span }];
                for pole in (round..=degree).rev() {
                    let [low, high] =
                        [pole, pole + degree + 1 - round].map(|knot| laid[span - degree + knot]);
                    let over = high - low;
                    held[pole] =
                        held[pole - 1] * ((high - at) / over) + held[pole] * ((at - low) / over);
                }
            }
            held[degree]
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
