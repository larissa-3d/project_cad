//! A curve cast on a surface: its shadow in the surface's parameters, held as
//! polynomials beside the curve itself (#1415).

use glam::{DVec2, DVec3, DVec4, Vec4Swizzles};

use crate::brep::knots::{BOXES, Net, Piece, nearest};

/// How many poles each piece of a shadow has.
pub const PLACES: usize = 8;

/// One polynomial piece of a cast.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// Where it starts along the trace, and where it ends.
    pub ends: [f64; 2],
    /// The poles of the curve, weighted, told from the cast's origin.
    pub edge: Net<DVec4>,
    /// The poles of its shadow.
    pub path: [DVec2; PLACES],
}

/// The shadow of a curve on a surface, piece after piece: every place of it is
/// one of the surface the curve stands no further than `off` from. Found and
/// proven when it is built (`domain/traced/cast.rs`), so that nothing is
/// searched for when it is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Cast {
    pub origin: DVec3,
    pub runs: Vec<Run>,
    pub off: f64,
    /// Where the shadow turns back in its first parameter.
    pub turns: Vec<f64>,
}

impl Run {
    fn width(&self) -> f64 {
        self.ends[1] - self.ends[0]
    }

    /// The shadow a `share` of the way along the piece, with its first and its
    /// second derivatives by that share.
    pub fn shadow(&self, share: f64) -> [DVec2; 3] {
        // Told from the first pole: over knots far from nought and close
        // together, a slope read off the poles themselves is lost in their
        // rounding.
        let from = self.path[0];
        let mut held = self.path.map(|pole| pole - from);
        let degree = PLACES - 1;
        let [mut first, mut second] = [DVec2::ZERO; 2];
        for left in (1..=degree).rev() {
            if left == 2 {
                let bend = held[2] - held[1] * 2.0 + held[0];
                second = bend * (degree * (degree - 1)) as f64;
            }
            if left == 1 {
                first = (held[1] - held[0]) * degree as f64;
            }
            for at in 0..left {
                held[at] = held[at] * (1.0 - share) + held[at + 1] * share;
            }
        }
        [from + held[0], first, second]
    }

    /// The curve there, from the cast's origin, and its derivative.
    pub fn stands(&self, share: f64) -> [DVec3; 2] {
        let place = self.edge.at([share, 0.0]);
        let run = self.edge.run(0).at([share, 0.0]);
        let point = place.xyz() / place.w;
        [point, (run.xyz() - point * run.w) / place.w]
    }

    /// The box the curve stands in, from the cast's origin.
    pub fn hull(&self) -> [DVec3; 2] {
        let places = || self.edge.poles.iter().map(|pole| pole.xyz() / pole.w);
        [
            places().fold(DVec3::INFINITY, DVec3::min),
            places().fold(DVec3::NEG_INFINITY, DVec3::max),
        ]
    }

    fn reversed(&self) -> Run {
        let backwards = |ends: [f64; 2]| [1.0 - ends[1], 1.0 - ends[0]];
        let mut run = self.clone();
        run.ends = backwards(run.ends);
        run.edge.poles.reverse();
        run.path.reverse();
        run
    }
}

impl Cast {
    /// The shadow at `u`, from nought at its start to one at its end, with its
    /// first and its second derivatives.
    pub fn at(&self, u: f64) -> [DVec2; 3] {
        let after = self.runs.partition_point(|run| run.ends[1] <= u);
        let run = &self.runs[after.min(self.runs.len() - 1)];
        let width = run.width();
        let [at, first, second] = run.shadow((u - run.ends[0]) / width);
        [at, first / width, second / (width * width)]
    }

    pub fn reversed(&self) -> Cast {
        Cast {
            runs: self.runs.iter().rev().map(Run::reversed).collect(),
            turns: self.turns.iter().rev().map(|turn| 1.0 - turn).collect(),
            ..*self
        }
    }

    /// Whether `place` stands further than `room` from every piece's box.
    pub fn is_far(&self, place: DVec3, room: f64) -> bool {
        let place = place - self.origin;
        self.runs.iter().all(|run| {
            let [low, high] = run.hull();
            place.cmplt(low - room).any() || place.cmpgt(high + room).any()
        })
    }

    /// Whether the shadow runs through a box of the parameters, or may: a piece
    /// neither out of it nor in it with one end is halved.
    pub fn enters(&self, spans: [[f64; 2]; 2]) -> bool {
        const HALVINGS: usize = 24;
        let low = DVec2::new(spans[0][0], spans[1][0]);
        let high = DVec2::new(spans[0][1], spans[1][1]);
        let within = |at: DVec2| at.cmpge(low).all() && at.cmple(high).all();
        self.runs.iter().any(|run| {
            let poles = run.path.to_vec();
            let path = Net {
                counts: [PLACES, 1],
                poles,
            };
            !path.holds(HALVINGS, |net| {
                let least = net
                    .poles
                    .iter()
                    .fold(DVec2::INFINITY, |least, &pole| least.min(pole));
                let most =
                    (net.poles.iter()).fold(DVec2::NEG_INFINITY, |most, &pole| most.max(pole));
                if most.cmplt(low).any() || least.cmpgt(high).any() {
                    Some(true)
                } else if within(net.poles[0]) || within(net.poles[PLACES - 1]) {
                    Some(false)
                } else {
                    None
                }
            })
        })
    }

    /// How near the shadow comes to `at`, a move of the parameters being as
    /// long as `lengths` makes it: exact for a place near the shadow, to first
    /// order.
    pub fn distance(&self, at: DVec2, lengths: [DVec3; 2]) -> f64 {
        let pieces: Vec<Piece> = (self.runs.iter())
            .map(|run| {
                let poles = (run.path.iter())
                    .map(|&pole| {
                        let off = pole - at;
                        (lengths[0] * off.x + lengths[1] * off.y).extend(1.0)
                    })
                    .collect();
                let counts = [PLACES, 1];
                Piece::of([run.ends, [0.0, 1.0]], Net { counts, poles })
            })
            .collect();
        (nearest(&pieces, DVec3::ZERO, f64::INFINITY, &mut { BOXES }).0)
            .map_or(f64::INFINITY, |foot| foot.distance)
    }
}
