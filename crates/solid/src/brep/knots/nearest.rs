//! The place of a free form nearest a point, and the proof that no other is
//! nearer.

use glam::{DVec2, DVec3, Vec4Swizzles};

use super::{HAIR, Net, Piece, Pieces};

/// How many boxes a search looks at before it gives up.
const BOXES: usize = 1 << 14;

/// How many steps Newton's method takes in a box at most.
const STEPS: usize = 24;

/// Where a free form comes nearest a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub at: DVec2,
    pub point: DVec3,
    pub distance: f64,
}

impl Pieces {
    /// As [`nearest`], from the origin of the world.
    pub fn nearest(&self, point: DVec3, within: f64) -> (Option<Foot>, bool) {
        let (foot, proven) = nearest(&self.held, point - self.origin, within);
        let placed = foot.map(|foot| Foot {
            point: foot.point + self.origin,
            ..foot
        });
        (placed, proven)
    }

    /// The parameters of the nearest foot found, proven or not.
    pub fn parameters(&self, point: DVec3) -> DVec2 {
        (self.nearest(point, f64::INFINITY).0).map_or(DVec2::ZERO, |foot| foot.at)
    }
}

/// The nearest foot found of `point`, and whether it is proven: that no place
/// of `pieces` is nearer than it by a [`HAIR`], nor than `within`.
///
/// Over a box, the square of the distance less that of the one to beat is a
/// polynomial over a positive one. Its poles bound it, and so does its value
/// at the foot with its slope there and its least bend; a box neither bound
/// clears is halved.
pub fn nearest(pieces: &[Piece], point: DVec3, within: f64) -> (Option<Foot>, bool) {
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
    let mut seen = 0;
    for (away, piece) in ordered {
        if away > to_beat(best, within) {
            break;
        }
        let from = piece
            .net
            .map(|pole| (pole.xyz() - point * pole.w).extend(pole.w));
        let mut left = vec![(from, piece.spans)];
        while let Some((net, spans)) = left.pop() {
            seen += 1;
            if seen > BOXES {
                return (best, false);
            }
            let square = Square::of(net.times(&net, |one, other| {
                DVec2::new(one.xyz().dot(other.xyz()), one.w * other.w)
            }));
            if square.is_past(to_beat(best, within)) {
                continue;
            }
            let low = square.lowest();
            let at = [0, 1].map(|way| spans[way][0] * (1.0 - low[way]) + spans[way][1] * low[way]);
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
            if square.is_past(limit) || square.rises_past(limit, low) {
                continue;
            }
            let way = square.most_bent(limit);
            let middle = (spans[way][0] + spans[way][1]) / 2.0;
            let mut halves = [spans; 2];
            halves[0][way][1] = middle;
            halves[1][way][0] = middle;
            left.extend(net.halved(way).into_iter().zip(halves));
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

/// The square of a distance over a box, as a numerator and a denominator, with
/// its first derivatives and its second `[uu, uv, vv]`.
struct Square {
    net: Net<DVec2>,
    runs: [Net<DVec2>; 2],
    bends: [Net<DVec2>; 3],
}

/// The numerator less `limit` squared times the denominator.
fn less(value: DVec2, limit: f64) -> f64 {
    value.x - limit * limit * value.y
}

impl Square {
    fn of(net: Net<DVec2>) -> Square {
        let runs = [net.run(0), net.run(1)];
        let bends = [runs[0].run(0), runs[0].run(1), runs[1].run(1)];
        Square { net, runs, bends }
    }

    fn is_past(&self, limit: f64) -> bool {
        limit.is_finite() && self.net.poles.iter().all(|&pole| less(pole, limit) >= 0.0)
    }

    /// Whether the slope at `low` and the least bend of the box hold all of it
    /// past `limit`.
    fn rises_past(&self, limit: f64, low: [f64; 2]) -> bool {
        let slopes = [0, 1].map(|way| {
            let slope = less(self.runs[way].at(low), limit);
            (-slope * low[way]).min(slope * (1.0 - low[way]))
        });
        let least = |net: &Net<DVec2>| {
            (net.poles.iter().map(|&pole| less(pole, limit)))
                .reduce(f64::min)
                .unwrap_or(0.0)
        };
        let [first, second] = [least(&self.bends[0]), least(&self.bends[2])];
        let across = largest(&self.bends[1], limit);
        let bend = (first + second) / 2.0 - ((first - second) / 2.0).hypot(across);
        less(self.net.at(low), limit) + slopes[0] + slopes[1] + bend.min(0.0) >= 0.0
    }

    /// The way halving the box tells most about it.
    fn most_bent(&self, limit: f64) -> usize {
        let [first, second] = [0, 2].map(|bend| largest(&self.bends[bend], limit));
        usize::from(second > first)
    }

    /// Where Newton's method finds the least of the box, from its middle and
    /// kept inside it. Nothing rests on its finding it: a box it fails in is
    /// halved.
    fn lowest(&self) -> [f64; 2] {
        let mut low = [0.5; 2];
        for _ in 0..STEPS {
            let here = self.net.at(low);
            let told = |net: &Net<DVec2>| {
                let value = net.at(low);
                value.x - here.x / here.y * value.y
            };
            let slopes = [0, 1].map(|way| told(&self.runs[way]));
            let [first, across, second] = [0, 1, 2].map(|bend| told(&self.bends[bend]));
            let held = [0, 1].map(|way| {
                low[way] == 0.0 && slopes[way] >= 0.0 || low[way] == 1.0 && slopes[way] <= 0.0
            });
            let turn = first * second - across * across;
            let step = if held == [false; 2] && first > 0.0 && turn > 0.0 {
                [
                    (across * slopes[1] - second * slopes[0]) / turn,
                    (across * slopes[0] - first * slopes[1]) / turn,
                ]
            } else {
                [0, 1].map(|way| {
                    let bend = [first, second][way];
                    if held[way] || slopes[way] == 0.0 {
                        0.0
                    } else if bend > 0.0 {
                        -slopes[way] / bend
                    } else {
                        -slopes[way].signum()
                    }
                })
            };
            let next = [0, 1].map(|way| (low[way] + step[way]).clamp(0.0, 1.0));
            let moved = [0, 1].map(|way| (next[way] - low[way]).abs());
            low = next;
            if moved[0].max(moved[1]) < 1e-15 {
                break;
            }
        }
        low
    }
}

fn largest(net: &Net<DVec2>, limit: f64) -> f64 {
    (net.poles.iter()).fold(0.0, |most, &pole| less(pole, limit).abs().max(most))
}
