//! A corner three edges of one step meet at, two of one sense and the odd one
//! of the other (#829), named or one of the two left out and left sharp
//! (#846): the foot corner of a block standing on another, two
//! concave feet and the convex upright above them, and its mirror, the top
//! of an L's inner corner, two convex top edges and the concave upright below
//! them. A cut and a fill laid in turn there meet in nothing, so the two
//! others go round the outline the odd edge leaves, as the kind says. Among
//! flats the odd edge is laid first, as it is laid alone, stopping flush on
//! the face the two others share; the two others then follow the outline it
//! left, as they would in a later step, the edge where the odd edge's face
//! meets that face laid with them — the foot of a chamfer's flat, filled
//! among the feet, or the top of a fill's flat, cut among the top edges —
//! and mitred with them, as #801 lays it. Among rounds a foot corner is
//! filled up to where the upright's round leaves the feet, every edge is then
//! laid against that as alone, and a piece of torus replaces what the filling
//! left, as [`super::torus`] lays it; the top of an L's inner corner, the
//! mirror, is propped, laid, cleared and closed by a piece of torus cut out.
//! Where the convex odd edge leans on the face the two others share past
//! the sketch's noise — a pyramid's hip above its two feet on the plate it
//! stands on (#944) — no piece of torus touches that face: the two others
//! are laid first, each stopping short of the odd edge's round on a flat end
//! of its own, and the odd edge then on what they leave, as [`leaning`] lays
//! it; a step mixing such a corner with one that does not lean, or holding
//! one with a foot left sharp, is declined before any torus is tried.
//! An odd edge whose other end closes a corner of one sense with edges of
//! the list, an upright with its block's top edges, is laid with them, that
//! corner closed as #699 closes it. Either way each named edge's face is
//! numbered by its rank, and every patch — a flat no name finds, a piece of
//! torus, a corner closed on the way — past them by its corner's ranks. An
//! odd edge odd at both its ends, a post's upright between a floor plate and
//! a ceiling plate (#847), goes round at each as at one: the feet under the
//! ceiling go round it from above, the mirror. An odd edge whose other end
//! meets an edge of the list any other way is declined. Where one
//! of the two others is left sharp, the flat along the odd edge's face goes
//! round it only up to the plane square to that edge where its wall begins,
//! held there — a fill's in the air, a cut's dug into the top —, its end a
//! face of its own numbered after the patches; a fillet's piece of torus runs round the whole arc there, and
//! stops on that plane at a flat end section of its own, numbered as the
//! chamfer's end is.

mod edge;
mod leaning;

use std::collections::BTreeMap;

use glam::DVec3;

use super::Wedge;
use super::pairs::Pair;
use super::step::{Kind, Step};
use crate::body::exact::Exact;
use crate::brep::crossing::NEAR;
use crate::brep::{self, Curve, Declined, EdgeName, Scale};

/// A corner of mixed sense: where it stands, its edges' ranks in the list,
/// from the lowest — the third [`NONE`] where one of its edges is left out —
/// the rank of its odd edge and the way that edge runs from it, the numbers
/// of the face its two others share, which the odd edge stops flush on there,
/// and, where one of those two is left out and left sharp (#846), the way it
/// runs from the corner.
pub(super) struct Odd {
    pub at: DVec3,
    pub ranks: [usize; 3],
    pub lone: usize,
    pub up: DVec3,
    pub on: Vec<u32>,
    pub sharp: Option<DVec3>,
}

/// The rank a corner of mixed sense gives the edge it leaves out: past every
/// rank, so that its corner is numbered by its two named edges' ranks.
pub(super) const NONE: usize = usize::MAX;

/// What a kind lays round the odd edge of a corner of mixed sense.
#[derive(Clone, Copy)]
pub(in crate::body::exact) enum Around {
    /// The odd edge laid first, alone, then the others with the edge where
    /// the face it laid meets the face they share, an edge of their sense: a
    /// chamfer's flat, whose edge there is straight — its foot, or its top.
    Edge,
    /// The corner filled up to the planes through the odd edge's round's axis
    /// square to the others, every edge then laid against it, and what the
    /// filling left replaced by a piece of torus about that axis, as
    /// [`Exact::through_a_torus`] lays it: a fillet's round, whose edge there
    /// is curved. At a concave odd edge, the mirror: the corner propped, every
    /// edge laid, the sector cut away and a piece of torus cut out about the
    /// fill's axis. Where every corner's odd edge is convex and leans on the
    /// face its two others share, the two others laid first instead, each
    /// held short of its round, as [`Exact::short_of_the_round`] lays them.
    Torus,
}

/// Where the three edges `wedges` reads meet, the corner between them written
/// at `at`: `at` itself or, where it stands off their lines (#1290), where the
/// two furthest from parallel cross. The odd edge's round is laid along its
/// line, and the piece of torus that goes round it, about an axis placed from
/// the corner, would not meet it from a corner off that line.
fn met(at: DVec3, wedges: [&Wedge; 3], scale: Scale) -> DVec3 {
    let [one, other] = [[0, 1], [1, 2], [2, 0]]
        .map(|pair| pair.map(|edge| wedges[edge]))
        .into_iter()
        .max_by(|one, other| across(*one).total_cmp(&across(*other)))
        .unwrap_or([wedges[0], wedges[1]]);
    let square = one.along.cross(other.along);
    let run = (other.point - one.point).cross(other.along).dot(square) / square.length_squared();
    let met = one.point + one.along * run;
    if met.distance(at) > scale.reach() * NEAR {
        met
    } else {
        at
    }
}

/// The sine of the angle between two edges.
fn across([one, other]: [&Wedge; 2]) -> f64 {
    one.along.cross(other.along).length()
}

/// The corners of mixed sense among those three of a step's edges meet at,
/// on `body`, in the order [`super::corners::closed`] reads them. Declined
/// `Unsupported` where the two others at such a corner share no face, an
/// edge is the odd one at one corner and one of the two others at another,
/// or an odd edge meets at its other end an edge of the list that is odd at
/// no corner without closing a corner of three edges of one sense with it,
/// as [`laid_first`] lays them, nor being one of the two others at a corner
/// of mixed sense that edge is odd at too — a post's upright between two
/// plates, odd at both its ends (#847). Odd edges meeting each other there,
/// the slanted edges
/// of a pyramid at its apex, and the top edges of a standing block meeting
/// its uprights at its top corners, are laid with them first.
pub(super) fn corners(body: &brep::Body, step: &Step) -> Result<Vec<Odd>, Declined> {
    let mut odd: Vec<Odd> = Vec::new();
    for (at, ranks, along) in &step.closed {
        let inwards: Vec<bool> = (ranks.iter())
            .map(|&rank| step.wedges[rank].inwards)
            .collect();
        let alike = |at: usize| inwards.iter().filter(|&&way| way == inwards[at]).count();
        let Some(lone) = (0..ranks.len()).find(|&at| alike(at) == 1) else {
            continue;
        };
        let ranks: [usize; 3] = ranks[..].try_into().map_err(|_| Declined::Unsupported)?;
        let [one, other] = [1, 2].map(|by| &step.wedges[ranks[(lone + by) % 3]]);
        let shared = (0..2)
            .find(|&side| other.faces.contains(&one.faces[side]))
            .ok_or(Declined::Unsupported)?;
        odd.push(Odd {
            at: met(*at, ranks.map(|rank| &step.wedges[rank]), body.scale()),
            ranks,
            lone: ranks[lone],
            up: along[lone],
            on: one.numbers[shared].clone(),
            sharp: None,
        });
    }
    for (at, pair, third) in super::corners::sharp(body, &step.edges) {
        let left = Wedge::faced(body, third)?;
        let [named, lone] = if step.wedges[pair[0]].inwards == left.inwards {
            pair
        } else {
            [pair[1], pair[0]]
        };
        let away = |edge| super::corners::away(body, edge, at).ok_or(Declined::Unsupported);
        let foot = &step.wedges[named];
        let shared = (0..2)
            .find(|&side| left.faces.contains(&foot.faces[side]))
            .ok_or(Declined::Unsupported)?;
        odd.push(Odd {
            at: met(at, [foot, &step.wedges[lone], &left], body.scale()),
            ranks: [pair[0], pair[1], NONE],
            lone,
            up: away(step.edges[lone])?,
            on: foot.numbers[shared].clone(),
            sharp: Some(away(third)?),
        });
    }
    let lone = |rank: usize| odd.iter().any(|corner| corner.lone == rank);
    let crossed = odd.iter().any(|corner| {
        (odd.iter()).any(|other| other.lone != corner.lone && other.ranks.contains(&corner.lone))
    });
    let closing = |one: usize, other: usize| {
        (alike(step).iter()).any(|ranks| ranks.contains(&one) && ranks.contains(&other))
    };
    let topped = odd.iter().any(|corner| {
        let round_it = |rank: usize| {
            (odd.iter()).any(|other| other.lone == corner.lone && other.ranks.contains(&rank))
        };
        (0..step.edges.len())
            .filter(|&rank| !lone(rank) && !round_it(rank))
            .filter(|&rank| !closing(corner.lone, rank))
            .any(|rank| super::corners::meet(body, [step.edges[corner.lone], step.edges[rank]]))
    });
    if crossed || topped {
        return Err(Declined::Unsupported);
    }
    Ok(odd)
}

/// The corners three or more of a step's edges meet at, all of one sense, by
/// their ranks: those #699 closes, #801 at a pocket's bottom, and #804 at a
/// pyramid's apex.
fn alike(step: &Step) -> Vec<Vec<usize>> {
    (step.closed.iter())
        .map(|(_, ranks, _)| ranks.clone())
        .filter(|ranks| {
            let sense = step.wedges[ranks[0]].inwards;
            ranks.iter().all(|&rank| step.wedges[rank].inwards == sense)
        })
        .collect()
}

/// The numbers the faces closing a step's corners take, each corner by its
/// edges' ranks, from the lowest, and the number its face answers to:
/// `first` and on, in the order of those ranks, as #699 numbers its patches.
pub(super) fn ranked_patches(
    mut patches: Vec<(Vec<usize>, u32)>,
    first: u32,
) -> BTreeMap<u32, u32> {
    patches.sort_by(|(one, _), (other, _)| one.cmp(other));
    (patches.into_iter().enumerate())
        .map(|(place, (_, number))| (number, first + place as u32))
        .collect()
}

impl Exact {
    /// The body with the edges `names` find laid at `taken`, each corner of
    /// mixed sense `odd` holds gone round its odd edge as the kind's
    /// `meeting` says: by the edge of the face it laid, as
    /// [`Exact::round_the_edge`] lays it, or through a piece of torus, as
    /// [`Exact::through_a_torus`] lays it — or, where every corner's odd edge
    /// is convex and leans on the face its two others share, as
    /// [`leaning::leans`] reads it, short of its round, as
    /// [`Exact::short_of_the_round`] lays it — `step` what the names find on
    /// this body. The pairs laid as
    /// one are handed back through a piece of torus alone, where the fillet
    /// reads them; the chamfer, which goes round by that edge, reads none, and
    /// none is handed back that way. Declined `Unsupported`, where the kind
    /// goes through a piece of torus, before any is tried, where some corners
    /// lean and some do not, or a corner that leans has one of its two others
    /// left sharp; otherwise as those decline.
    pub(super) fn round_the_odd(
        &self,
        names: &[EdgeName],
        step: &Step,
        odd: &[Odd],
        taken: f64,
        kind: &Kind,
    ) -> Result<(Exact, f64, Vec<Pair>), Declined> {
        let leaning: Vec<&Odd> = (odd.iter())
            .filter(|corner| leaning::leans(corner, &step.wedges))
            .collect();
        let sharp = leaning.iter().any(|corner| corner.sharp.is_some());
        match kind.meeting.around {
            Around::Edge => (self.round_the_edge(names, step, odd, taken, kind))
                .map(|(round, taken)| (round, taken, Vec::new())),
            Around::Torus if leaning.is_empty() => {
                self.through_a_torus(names, &step.wedges, odd, taken, kind)
            }
            Around::Torus if sharp || leaning.len() < odd.len() => Err(Declined::Unsupported),
            Around::Torus => (self.short_of_the_round(names, step, odd, taken, kind))
                .map(|round| (round, taken, Vec::new())),
        }
    }

    /// The name on this body of the edge `name` found as `wedge` on a body
    /// laid on since, which may have moved both its ends: the one straight
    /// edge between the sides the name records, its every end on the line
    /// `wedge` runs along. Declined `Unsupported` where no edge or several lie
    /// there.
    pub(super) fn following(&self, name: &EdgeName, wedge: &Wedge) -> Result<EdgeName, Declined> {
        let eps = self.brep.scale().eps();
        let [one, other] = &name.between;
        let on_line = |at: DVec3| (at - wedge.point).cross(wedge.along).length() <= eps;
        let mut found = self
            .brep
            .edge_ids()
            .zip(&self.edges)
            .filter(|&(edge, found)| {
                let stretch = self.brep.edge(edge);
                let ends = stretch.ends.into_iter().flatten();
                (found.between == [one.clone(), other.clone()]
                    || found.between == [other.clone(), one.clone()])
                    && matches!(self.brep.curve(stretch.curve), Curve::Line(_))
                    && ends.map(|end| self.brep.vertex(end).point).all(on_line)
            });
        match (found.next(), found.next()) {
            (Some((_, found)), None) => Ok(found.clone()),
            _ => Err(Declined::Unsupported),
        }
    }

    /// The body with each face answering to what `moved` makes of its
    /// numbers, in whatever order it leaves them, and each piece parted
    /// from what it makes of the number it was parted from.
    pub(super) fn renamed_by(self, moved: impl Fn(u32) -> u32) -> Exact {
        let Exact {
            brep,
            next,
            pieces,
            roots,
            drawn,
            ..
        } = self;
        let roots = (roots.into_iter())
            .map(|(piece, replaced)| (piece, moved(replaced)))
            .collect();
        let renamed = Exact::of(brep.renamed_by(&moved), next, pieces, roots);
        if let Some(drawn) = drawn.into_inner() {
            let _ = renamed.drawn.set(drawn);
        }
        renamed
    }
}
