//! The outline of a run in the plane of its flat face, and how a point stands
//! to it: how deep under that face, and how far back from the walls, both of
//! which tell the matter a blend takes off from the rest.

use std::f64::consts::FRAC_PI_2;

use glam::{DVec2, DVec3};

use super::TangentRun;
use crate::body::exact::wedge::too_short;
use crate::brep::{self, Curve, Scale};

/// The outline as [`Piece`]s, end to end, in the plane through `origin` along
/// `u` and `v`, the matter on their left; `up` is where the flat face faces.
pub(super) struct Outline {
    origin: DVec3,
    u: DVec3,
    v: DVec3,
    pub up: DVec3,
    pieces: Vec<Piece>,
}

/// A line of the outline, or a stretch of an arc turning a quarter at most.
struct Piece {
    from: DVec2,
    to: DVec2,
    round: Option<Round>,
}

struct Round {
    centre: DVec2,
    radius: f64,
    /// How far the stretch turns, to the left where positive: the matter is
    /// then within the arc.
    turn: f64,
}

impl Outline {
    pub fn of(body: &brep::Body, run: &TangentRun) -> Outline {
        let (u, v) = run.up.any_orthonormal_pair();
        let mut outline = Outline {
            origin: body.vertex(run.corners[0].vertex).point,
            u,
            v,
            up: run.up,
            pieces: Vec::new(),
        };
        for (rank, side) in run.sides.iter().enumerate() {
            let next = &run.corners[(rank + 1) % run.corners.len()];
            let [from, to] = [run.corners[rank].vertex, next.vertex]
                .map(|end| outline.flat(body.vertex(end).point));
            let edge = body.edge(side.edge);
            let Curve::Circle(circle) = body.curve(edge.curve) else {
                let round = None;
                outline.pieces.push(Piece { from, to, round });
                continue;
            };
            let way = if side.forward { 1.0 } else { -1.0 };
            let whole = (edge.to - edge.from) * way * circle.axis.dot(run.up).signum();
            let count = (whole.abs() / FRAC_PI_2).ceil().max(1.0);
            let centre = outline.flat(circle.center);
            let turn = whole / count;
            let at = |step: f64| centre + DVec2::from_angle(turn * step).rotate(from - centre);
            outline.pieces.extend((0..count as usize).map(|step| Piece {
                from: at(step as f64),
                to: at(step as f64 + 1.0),
                round: Some(Round {
                    centre,
                    radius: circle.radius,
                    turn,
                }),
            }));
        }
        outline
    }

    fn flat(&self, point: DVec3) -> DVec2 {
        let from = point - self.origin;
        DVec2::new(from.dot(self.u), from.dot(self.v))
    }

    /// How deep under the flat face a point stands.
    pub fn depth(&self, point: DVec3) -> f64 {
        (self.origin - point).dot(self.up)
    }

    /// How far back from the outline a point stands on the matter's side, and
    /// less than nought on the other.
    pub fn back(&self, point: DVec3) -> f64 {
        let at = self.flat(point);
        (self.pieces.iter().map(|piece| piece.off(at)))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .map_or(
                f64::NEG_INFINITY,
                |(off, inside)| {
                    if inside { off } else { -off }
                },
            )
    }

    /// Whether the outline set back by `value` keeps that far from all of the
    /// outline but where it was set back from, and leaves something of every
    /// arc it shortens: the set-backs then cross nowhere, since a point of two
    /// of them would bring the end of the longer nearer the foot of the other
    /// than the value.
    ///
    /// Two pieces next to each other keep that far by themselves: they are
    /// tangent, turn a quarter at most each, and no arc the matter is within
    /// is narrower than the value, so that a disc of that radius touching one
    /// of them from the matter's side does not reach into the other.
    pub fn has_room(&self, value: f64, scale: Scale) -> bool {
        let count = self.pieces.len();
        let left = |round: &Round| round.turn < 0.0 || !too_short(round.radius - value, scale);
        (self.pieces.iter()).all(|piece| piece.round.as_ref().is_none_or(left))
            && (0..count).all(|rank| {
                (2..count - 1).all(|on| {
                    let far = &self.pieces[(rank + on) % count];
                    self.pieces[rank].keeps_off(far, value, [0.0, 1.0], scale)
                })
            })
    }
}

impl Piece {
    /// The point a share of the way along the piece, set back by `value`.
    fn set_back(&self, share: f64, value: f64) -> DVec2 {
        match &self.round {
            None => {
                let way = (self.to - self.from).normalize();
                self.from.lerp(self.to, share) + way.perp() * value
            }
            Some(round) => {
                let from = DVec2::from_angle(round.turn * share).rotate(self.from - round.centre);
                round.centre + from * (1.0 - round.turn.signum() * value / round.radius)
            }
        }
    }

    /// How far a point stands from the piece, and whether on its left.
    fn off(&self, at: DVec2) -> (f64, bool) {
        let ends = at.distance(self.from).min(at.distance(self.to));
        match &self.round {
            None => {
                let way = self.to - self.from;
                let share = (at - self.from).dot(way) / way.length_squared();
                let nearest = self.from + way * share.clamp(0.0, 1.0);
                (at.distance(nearest), way.perp_dot(at - self.from) > 0.0)
            }
            Some(round) => {
                let [from, to, at] = [self.from, self.to, at].map(|end| end - round.centre);
                let side = round.turn.signum();
                let along = from.perp_dot(at) * side >= 0.0
                    && at.perp_dot(to) * side >= 0.0
                    && at.dot(from + to) > 0.0;
                let across = at.length() - round.radius;
                let off = if along { across.abs() } else { ends };
                (off, across * side < 0.0)
            }
        }
    }

    /// Whether the piece set back by `value` stands further than it, by more
    /// than the kernel can set a cut back by, from all of `far`: between two
    /// shares of it, each half in turn where its middle stands off by less
    /// than half its length more.
    fn keeps_off(&self, far: &Piece, value: f64, [from, to]: [f64; 2], scale: Scale) -> bool {
        let middle = (from + to) / 2.0;
        let spare = far.off(self.set_back(middle, value)).0 - value;
        let length = match &self.round {
            None => self.from.distance(self.to),
            Some(round) => (round.radius - round.turn.signum() * value) * round.turn.abs(),
        };
        let reach = length * (to - from) / 2.0;
        if too_short(spare, scale) {
            return false;
        }
        !too_short(spare - reach, scale)
            || !too_short(reach, scale)
                && [[from, middle], [middle, to]]
                    .into_iter()
                    .all(|half| self.keeps_off(far, value, half, scale))
    }
}
