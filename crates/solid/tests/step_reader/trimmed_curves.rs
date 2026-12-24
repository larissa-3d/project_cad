//! Solids whose curves are written as stretches of others: a plate whose
//! edges, or the curves its walls are raised from, are trimmed curves, or
//! whose straight edges are polylines, and a pin turned from trimmed curves.

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::DVec3;

use super::hand_written::{Angle, Draft, flag};

/// How one trimmed curve is written over the curve it trims.
#[derive(Clone, Copy, Debug)]
pub struct Trimmed {
    /// Whether it runs the way of the curve it trims.
    pub with: bool,
    pub by: By,
}

/// What a trimmed curve is trimmed by at its two ends.
#[derive(Clone, Copy, Debug)]
pub enum By {
    Points,
    Parameters(Counted),
    /// A parameter at each end, the first counted one way and the last another.
    ParametersCountedApart([Counted; 2]),
    /// A point and a parameter at each end.
    Both(Counted),
    PointThenParameter(Counted),
    ParameterThenPoint(Counted),
}

/// Where the parameters along a curve that is itself trimmed are counted from:
/// along a line or a circle the two are one.
#[derive(Clone, Copy, Debug)]
pub enum Counted {
    /// From the first trim of the curve trimmed, the way that curve runs.
    FromItsFirstTrim,
    /// As the line or the circle underneath counts its own.
    AlongTheCurveUnderneath,
}

/// Curves trimmed two to four times over, by points but for one under the
/// outermost, trimmed by points and parameters, with the rank of that one:
/// nothing is counted from where it starts.
pub fn started_for_nothing() -> Vec<(Vec<Trimmed>, usize)> {
    let mut chains = Vec::new();
    for deep in 2..=4 {
        for rank in 0..deep - 1 {
            for with in [true, false] {
                let by_points = Trimmed {
                    with: true,
                    by: By::Points,
                };
                let mut chain = vec![by_points; deep];
                chain[rank] = Trimmed {
                    with,
                    by: By::Both(Counted::FromItsFirstTrim),
                };
                chains.push((chain, rank));
            }
        }
    }
    chains
}

/// How the curves of the edges of [`a_plate`] are written.
#[derive(Clone, Copy, Debug)]
pub enum Edges<'a> {
    /// The whole line or circle each edge runs along.
    Whole,
    /// That line or circle trimmed, and the trimmed curve trimmed again, the
    /// innermost first. The last one ends `past` beyond its edge's end, in the
    /// line's vectors of 2.5 mm or in radians round the circle, and the one it
    /// trims runs beyond it at both ends.
    Trimmed { chain: &'a [Trimmed], past: f64 },
    /// The round edges so, and each straight one the whole line it runs along.
    RoundsTrimmed { chain: &'a [Trimmed], past: f64 },
    /// Each straight edge a polyline through the points standing at `shares`
    /// of the way along it, those between its ends `aside` of it in turn on
    /// one side and on the other.
    Polylines { shares: &'a [f64], aside: f64 },
}

/// How the walls of [`a_plate`] are written.
#[derive(Clone, Copy, Debug)]
pub enum Walls<'a> {
    /// Planes and cylinders.
    Analytic,
    /// The line under each flat one and the circle under each round one,
    /// trimmed as [`Edges::Trimmed`] is and ending where its wall does, raised.
    Raised {
        flat: &'a [Trimmed],
        round: &'a [Trimmed],
    },
}

/// A line from one point to another, or the quarter of a circle about `center`
/// from `from` to `to`, anticlockwise about `axis` from the angle `starts`
/// past X.
#[derive(Clone, Copy)]
struct Piece {
    from: DVec3,
    to: DVec3,
    round: Option<Round>,
}

#[derive(Clone, Copy)]
struct Round {
    center: DVec3,
    axis: DVec3,
    starts: f64,
}

impl By {
    /// Where the parameter of its first trim is counted from, or its last's.
    fn counted(self, last: bool) -> Counted {
        match self {
            By::Points => Counted::FromItsFirstTrim,
            By::ParametersCountedApart(counted) => counted[usize::from(last)],
            By::Parameters(counted)
            | By::Both(counted)
            | By::PointThenParameter(counted)
            | By::ParameterThenPoint(counted) => counted,
        }
    }
}

impl Piece {
    fn lifted(self, up: DVec3) -> Piece {
        Piece {
            from: self.from + up,
            to: self.to + up,
            round: self.round.map(|round| Round {
                center: round.center + up,
                ..round
            }),
        }
    }
}

/// The plate 10 thick over 0 to 30 by 0 to 20, its far end a half round of
/// radius 10 in two quarters that meet at its tip, (40, 10), its angles
/// written in `unit`.
pub fn a_plate(edges: Edges, walls: Walls, unit: Angle) -> String {
    let mut draft = Draft::new();
    draft.unit_of_angle = unit;
    let up = DVec3::Z * 10.0;
    let corners = [
        (0.0, 0.0),
        (30.0, 0.0),
        (40.0, 10.0),
        (30.0, 20.0),
        (0.0, 20.0),
    ]
    .map(|(x, y)| DVec3::new(x, y, 0.0));
    let quarter = |starts: f64| {
        Some(Round {
            center: DVec3::new(30.0, 10.0, 0.0),
            axis: DVec3::Z,
            starts,
        })
    };
    let rounds = [None, quarter(-FRAC_PI_2), quarter(0.0), None, None];
    let next = |side: usize| (side + 1) % 5;
    let sides = [0, 1, 2, 3, 4].map(|side| Piece {
        from: corners[side],
        to: corners[next(side)],
        round: rounds[side],
    });

    let low = corners.map(|corner| draft.vertex(corner));
    let high = corners.map(|corner| draft.vertex(corner + up));
    let under = [0, 1, 2, 3, 4].map(|side| {
        let ends = [low[side], low[next(side)]];
        draft.edge(ends, sides[side], edges)
    });
    let over = [0, 1, 2, 3, 4].map(|side| {
        let ends = [high[side], high[next(side)]];
        draft.edge(ends, sides[side].lifted(up), edges)
    });
    let uprights = [0, 1, 2, 3, 4].map(|side| {
        let standing = Piece {
            from: corners[side],
            to: corners[side] + up,
            round: None,
        };
        draft.edge([low[side], high[side]], standing, edges)
    });

    let (foot, head) = (draft.level_plane(DVec3::ZERO), draft.level_plane(up));
    let beneath: Vec<(usize, bool)> = under.iter().rev().map(|&edge| (edge, false)).collect();
    let above: Vec<(usize, bool)> = over.iter().map(|&edge| (edge, true)).collect();
    let mut faces = vec![
        draft.face(foot, false, &[&beneath]),
        draft.face(head, true, &[&above]),
    ];
    for side in 0..5 {
        let (wall, same_sense) = match (walls, sides[side].round) {
            (Walls::Raised { flat, round }, turned) => {
                let chain = if turned.is_some() { round } else { flat };
                let (curve, with) = draft.trimmed(sides[side], chain, 0.0);
                let direction = draft.direction(DVec3::Z);
                let vector = draft.add(format!("VECTOR('',#{direction},10.)"));
                let raised = draft.add(format!(
                    "SURFACE_OF_LINEAR_EXTRUSION('',#{curve},#{vector})"
                ));
                (raised, with)
            }
            (Walls::Analytic, Some(round)) => (draft.upright_cylinder(round.center, 10.0), true),
            (Walls::Analytic, None) => {
                let way = (sides[side].to - sides[side].from).normalize();
                let placement = draft.placement(sides[side].from, way.cross(DVec3::Z), way);
                (draft.add(format!("PLANE('',#{placement})")), true)
            }
        };
        let around = [
            (under[side], true),
            (uprights[next(side)], true),
            (over[side], false),
            (uprights[side], false),
        ];
        faces.push(draft.face(wall, same_sense, &[&around]));
    }
    draft.file(&faces)
}

/// What closes the pin of [`a_pin_turned_from_trimmed_curves`] above its rim.
#[derive(Clone, Copy, Debug)]
pub enum Tip {
    /// Half a ball of radius 5.
    Round,
    /// A cone 5 high.
    Pointed,
}

/// The pin of radius 5 standing on the ground to height 10 under its `tip`,
/// its side and its tip each a line or a quarter of a circle turned about Z,
/// trimmed as [`Edges::Trimmed`] is by the side's chain and by the tip's.
pub fn a_pin_turned_from_trimmed_curves(tip: Tip, chains: [&[Trimmed]; 2]) -> String {
    let mut draft = Draft::new();
    let up = |height: f64| DVec3::Z * height;
    let rim = DVec3::new(5.0, 0.0, 10.0);
    let (floor, brim) = (draft.circle(up(0.0), 5.0), draft.circle(up(10.0), 5.0));
    let side = Piece {
        from: DVec3::X * 5.0,
        to: rim,
        round: None,
    };
    let tip = Piece {
        from: rim,
        to: up(15.0),
        round: match tip {
            Tip::Round => Some(Round {
                center: up(10.0),
                axis: DVec3::NEG_Y,
                starts: 0.0,
            }),
            Tip::Pointed => None,
        },
    };
    let (origin, direction) = (draft.point(DVec3::ZERO), draft.direction(DVec3::Z));
    let axis = draft.add(format!("AXIS1_PLACEMENT('',#{origin},#{direction})"));
    let [side, tip] = [(side, chains[0]), (tip, chains[1])].map(|(piece, chain)| {
        let (curve, with) = draft.trimmed(piece, chain, 0.0);
        let turned = draft.add(format!("SURFACE_OF_REVOLUTION('',#{curve},#{axis})"));
        (turned, with)
    });
    let ground = draft.level_plane(DVec3::ZERO);
    let faces = [
        draft.face(ground, false, &[&[(floor, false)]]),
        draft.face(side.0, side.1, &[&[(floor, true)], &[(brim, false)]]),
        draft.face(tip.0, tip.1, &[&[(brim, true)]]),
    ];
    draft.file(&faces)
}

impl Draft {
    /// The edge along `piece` between two vertices, its curve as `edges` says.
    fn edge(&mut self, [start, end]: [usize; 2], piece: Piece, edges: Edges) -> usize {
        let (curve, with) = match edges {
            Edges::Trimmed { chain, past } => self.trimmed(piece, chain, past),
            Edges::RoundsTrimmed { chain, past } if piece.round.is_some() => {
                self.trimmed(piece, chain, past)
            }
            Edges::Polylines { shares, aside } if piece.round.is_none() => {
                (self.polyline(piece, shares, aside), shares[0] == 0.0)
            }
            Edges::Whole | Edges::RoundsTrimmed { .. } | Edges::Polylines { .. } => {
                self.trimmed(piece, &[], 0.0)
            }
        };
        self.add(format!(
            "EDGE_CURVE('',#{start},#{end},#{curve},{})",
            flag(with)
        ))
    }

    fn polyline(&mut self, piece: Piece, shares: &[f64], aside: f64) -> usize {
        let square = (piece.to - piece.from).normalize().any_orthonormal_vector();
        let points: Vec<String> = (shares.iter().enumerate())
            .map(|(rank, &share)| {
                let off = match (share, rank % 2) {
                    (0.0 | 1.0, _) => 0.0,
                    (_, 0) => aside,
                    _ => -aside,
                };
                let at = piece.from.lerp(piece.to, share) + square * off;
                format!("#{}", self.point(at))
            })
            .collect();
        self.add(format!("POLYLINE('',({}))", points.join(",")))
    }

    /// The line or the circle of `piece`, trimmed by each of `chain` in turn,
    /// and whether what that makes runs the way of `piece`. A line starts 5 mm
    /// past where `piece` does, along a vector of 2.5 mm.
    fn trimmed(&mut self, piece: Piece, chain: &[Trimmed], past: f64) -> (usize, bool) {
        let (mut curve, [low, high]) = match piece.round {
            None => {
                let along = piece.to - piece.from;
                let way = along.normalize();
                let (origin, direction) = (self.point(piece.from + way * 5.0), self.direction(way));
                let vector = self.add(format!("VECTOR('',#{direction},2.5)"));
                let line = self.add(format!("LINE('',#{origin},#{vector})"));
                (line, [-2.0, (along.length() - 5.0) / 2.5])
            }
            Some(round) => {
                let placement = self.placement(round.center, round.axis, DVec3::X);
                let radius = piece.from.distance(round.center);
                let circle = self.add(format!("CIRCLE('',#{placement},{radius:?})"));
                (circle, [round.starts, round.starts + FRAC_PI_2])
            }
        };
        let at = |along: f64| match piece.round {
            None => piece.from + (piece.to - piece.from).normalize() * (along * 2.5 + 5.0),
            Some(round) => {
                let radius = piece.from.distance(round.center);
                let (sin, cos) = along.sin_cos();
                round.center + (DVec3::X * cos + round.axis.cross(DVec3::X) * sin) * radius
            }
        };
        let (mut starts, mut way) = (0.0, 1.0);
        let further = (1.0 / chain.len() as f64).min(0.25);
        for (rank, trimmed) in chain.iter().enumerate() {
            let beyond = (chain.len() - 1 - rank) as f64 * further;
            let runs = if trimmed.with { way } else { -way };
            let past = if beyond > 0.0 { 0.0 } else { past };
            let [from, to] = if runs > 0.0 {
                [low - beyond, high + beyond + past]
            } else {
                [high + beyond, low - beyond - past]
            };
            let [first, second] = [(from, false), (to, true)].map(|(place, last)| {
                let counted = trimmed.by.counted(last);
                let underneath = rank == 0 || matches!(counted, Counted::AlongTheCurveUnderneath);
                let parameter = match (piece.round, underneath) {
                    (None, true) => place,
                    (None, false) => (place - starts) * way,
                    (Some(_), true) => place.rem_euclid(TAU) * self.unit_of_angle.in_a_radian(),
                    (Some(_), false) => (place - starts) * way * self.unit_of_angle.in_a_radian(),
                };
                let value = format!("PARAMETER_VALUE({parameter:?})");
                match (trimmed.by, last) {
                    (By::Parameters(_) | By::ParametersCountedApart(_), _)
                    | (By::PointThenParameter(_), true)
                    | (By::ParameterThenPoint(_), false) => value,
                    (By::Both(_), _) => format!("#{},{value}", self.point(at(place))),
                    _ => format!("#{}", self.point(at(place))),
                }
            });
            let preferred = match trimmed.by {
                By::Points => "CARTESIAN",
                _ => "PARAMETER",
            };
            curve = self.add(format!(
                "TRIMMED_CURVE('',#{curve},({first}),({second}),{},.{preferred}.)",
                flag(trimmed.with)
            ));
            (starts, way) = (from, runs);
        }
        (curve, way > 0.0)
    }
}
