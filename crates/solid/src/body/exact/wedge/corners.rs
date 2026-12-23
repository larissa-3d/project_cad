//! Edges of one step that meet at a corner: which corners a step takes, and
//! the corners three or more of its edges meet at. At a convex corner (#699)
//! each cut is carried past the corner along its edge's line, and two flats or
//! two rounds trim each other in a mitre there. Beside an edge of the other sense
//! left out of the list (#801) — two cuts beside a concave edge, two fills
//! beside a convex one — each stops flush and the two run on past the corner
//! into a mitre. Two concave edges beside a third concave one, at a pocket's
//! bottom corner, are each trimmed flush and meet in a valley, and the three
//! there are closed as three convex ones are, the closing joined. The three
//! at a corner of mixed sense — a standing block's foot corner, two concave
//! feet and the convex upright above them, or the top of an L's inner corner,
//! two convex top edges and the concave upright below them — are gone round
//! the upright (#829), and so are a foot and the upright above it, the other
//! foot left out and left sharp, and the mirror, a top edge at an L's inner
//! corner and the upright below it, the other top edge left sharp (#846). Any
//! other corner is declined. Four or more convex edges at a corner, every
//! edge ending there named — a pyramid's apex — are closed as three are
//! (#804). An edge ending alone at a convex corner, of three edges or more,
//! is carried past it, its face ending across the faces round it (#943), and
//! so are some of the edges ending at a convex corner of four or more, not
//! all, mitred where they meet and nothing closing the corner (#942): two of
//! them, chamfered or rounded, and three or more chamfered.

use std::collections::BTreeMap;

use glam::DVec3;

use super::Wedge;
use crate::brep::{self, Curve, Declined, EdgeId, Scale, VertexId};

/// A corner two edges of a step meet at beside a third that is not convex
/// with them, and the two edges' ranks in the list, the lower first.
pub(super) type Beside = (VertexId, [usize; 2]);

/// Every corner two of `edges` meet at taken or declined, and those not
/// convex handed back: three edges ending there, the two of the list straight
/// between flat faces that meet the same way, and the third, left out of it,
/// between faces that meet the other way — two meeting outwards beside one
/// meeting inwards at the inner corner of an L or a pocket's rim above an
/// upright, two meeting inwards beside one meeting outwards at the feet of a
/// block standing on another — or, the two meeting inwards, inwards too, at
/// a pocket's bottom corner, which takes its three edges too, closed as
/// [`closed`] reads it; and three of them ending at a corner of mixed
/// sense, two meeting one way and the third the other — a standing block's
/// foot corner, two feet meeting inwards and the upright above them outwards,
/// or the top of an L's inner corner, two top edges meeting outwards and the
/// upright below them inwards — gone round that third edge as [`super::odd`]
/// lays it; and two of them of opposite sense, the third left out and left
/// sharp — a foot and the upright above it at a standing block's foot
/// corner, or a top edge and the upright below it at the top of an L's inner
/// corner — as [`sharp`] reads it. Every other corner two of them meet at is
/// to be convex: each edge ending there straight between two flat faces that
/// meet outwards,
/// whatever those faces hold past the corner. Declined `Unsupported` where
/// one is none of these.
pub(super) fn admit(body: &brep::Body, edges: &[EdgeId]) -> Result<Vec<Beside>, Declined> {
    let meeting = |edge, inwards| Wedge::faced(body, edge).is_ok_and(|w| w.inwards == inwards);
    let mut beside = Vec::new();
    for (corner, ranks) in ranked(body, edges)
        .into_iter()
        .filter(|(_, ranks)| ranks.len() > 1)
    {
        let ending: Vec<EdgeId> = ending(body, corner).collect();
        if ending.iter().all(|&edge| meeting(edge, false)) {
            continue;
        }
        let left_out = |edge: &&EdgeId| !ranks.iter().any(|&rank| edges[rank] == **edge);
        match (ranks.as_slice(), ending.len()) {
            (&[one, other], 3)
                if [false, true].into_iter().any(|inwards| {
                    meeting(edges[one], inwards)
                        && meeting(edges[other], inwards)
                        && (ending.iter().filter(left_out))
                            .all(|&edge| meeting(edge, !inwards) || inwards && meeting(edge, true))
                }) =>
            {
                beside.push((corner, [one, other]));
            }
            (&[_, _, _], 3)
                if (ending.iter()).all(|&edge| meeting(edge, true) || meeting(edge, false)) => {}
            (&[one, other], 3) if sharp_at(body, corner, [edges[one], edges[other]]).is_some() => {}
            _ => return Err(Declined::Unsupported),
        }
    }
    Ok(beside)
}

/// A corner two edges of a step of opposite sense meet at, its third edge,
/// left out of the list, of the sense of one of them (#846): where it stands,
/// the two edges' ranks in the list, from the lower, and that third edge,
/// left sharp.
pub(super) type Sharp = (DVec3, [usize; 2], EdgeId);

/// The corners [`Sharp`] reads among those two of `edges` meet at, from the
/// lowest ranks.
pub(super) fn sharp(body: &brep::Body, edges: &[EdgeId]) -> Vec<Sharp> {
    let mut corners: Vec<Sharp> = ranked(body, edges)
        .into_iter()
        .filter_map(|(corner, ranks)| match ranks[..] {
            [one, other] => sharp_at(body, corner, [edges[one], edges[other]])
                .map(|third| (body.vertex(corner).point, [one, other], third)),
            _ => None,
        })
        .collect();
    corners.sort_by_key(|&(_, ranks, _)| ranks);
    corners
}

/// The third edge ending at `corner` where `pair` end there too, the three
/// straight between flat faces and the two of opposite sense, the third then
/// meeting as one of them does, beside the other: a foot of a block standing
/// on another and the upright above it, the other foot left sharp, or a top
/// edge at an L's inner corner and the upright below it, the other top edge
/// left sharp. None at any other corner.
fn sharp_at(body: &brep::Body, corner: VertexId, pair: [EdgeId; 2]) -> Option<EdgeId> {
    let inwards = |edge: EdgeId| Wedge::faced(body, edge).ok().map(|wedge| wedge.inwards);
    let ending: Vec<EdgeId> = ending(body, corner).collect();
    let [one, other] = pair.map(inwards);
    let third = (ending.len() == 3)
        .then(|| ending.iter().copied().find(|edge| !pair.contains(edge)))
        .flatten()?;
    (one? != other? && inwards(third).is_some()).then_some(third)
}

/// A corner three or more edges of a step meet at, every edge ending there
/// one of them: where it stands, the edges' ranks in the list, from the
/// lowest, and the way each runs from the corner to its other end.
pub(super) type Closed = (DVec3, Vec<usize>, Vec<DVec3>);

/// The corners three or more of `edges` meet at, each where it stands, with
/// the edges' ranks in the list, from the lowest, and the way each edge runs
/// from the corner to its other end, in the order of those ranks: by the
/// lowest, then the next. A corner where another edge ends too, some of its
/// edges named and not all, is left out where `opens_partly_named` holds,
/// each edge laid in turn and nothing closing it — three chamfered at a
/// convex vertex of four or more (#942) — and declined `Unsupported`
/// otherwise.
pub(super) fn closed(
    body: &brep::Body,
    edges: &[EdgeId],
    opens_partly_named: bool,
) -> Result<Vec<Closed>, Declined> {
    let every = |corner: VertexId, ranks: &[usize]| ending(body, corner).count() == ranks.len();
    let mut corners = ranked(body, edges)
        .into_iter()
        .filter(|(corner, ranks)| ranks.len() > 2 && (!opens_partly_named || every(*corner, ranks)))
        .map(|(corner, ranks)| {
            if !every(corner, &ranks) {
                return Err(Declined::Unsupported);
            }
            let at = body.vertex(corner).point;
            let way = |&rank: &usize| away(body, edges[rank], at).unwrap_or(DVec3::ZERO);
            let along = ranks.iter().map(way).collect();
            Ok((at, ranks, along))
        })
        .collect::<Result<Vec<_>, Declined>>()?;
    corners.sort_by(|(_, one, _), (_, other, _)| one.cmp(other));
    Ok(corners)
}

/// The way a straight edge runs from the corner at `at`, one of its ends, to
/// its other end: from the one to the other or, where a corner stands off the
/// edge's own line and that way leans off it (#1290), along the line. The
/// edge's faces hold the line, not the corner, and the round laid on them runs
/// along it: a plane square to a leaning way would cut the round in an
/// ellipse, where the piece of sphere closing the corner needs its circle.
/// Half a billionth is what `relation.rs` tells two ways apart by at no slack.
pub(super) fn away(body: &brep::Body, edge: EdgeId, at: DVec3) -> Option<DVec3> {
    let stretch = body.edge(edge);
    let far = (stretch.ends.into_iter().flatten())
        .map(|end| body.vertex(end).point)
        .max_by(|one, other| one.distance(at).total_cmp(&other.distance(at)))?;
    let between = (far - at).normalize();
    match body.curve(stretch.curve) {
        Curve::Line(line) if line.direction.cross(between).length() > Scale::RELATIVE / 2.0 => {
            Some(line.direction * line.direction.dot(between).signum())
        }
        _ => Some(between),
    }
}

/// The ranks in `edges` of the edges ending at each corner one of them ends
/// at, from the lowest.
fn ranked(body: &brep::Body, edges: &[EdgeId]) -> BTreeMap<VertexId, Vec<usize>> {
    let mut at: BTreeMap<VertexId, Vec<usize>> = BTreeMap::new();
    for (rank, &edge) in edges.iter().enumerate() {
        for end in body.edge(edge).ends.into_iter().flatten() {
            at.entry(end).or_default().push(rank);
        }
    }
    at
}

/// The straight edges, each by its two ends, ending at an end of the edge of
/// rank `rank` in `edges` where every edge ending there is straight between
/// two flat faces meeting outwards and not every one of them is in the list:
/// a convex corner, where the edge's cut, carried past it alone, keeps each
/// line of its prism up to the last face round the corner it meets, so that
/// the cut's face ends across those faces, crossing from one to the next on
/// the edge between them — at a hip's foot on a box, or at a pyramid's
/// apex, where four edges end (#943) — and carried past it with others of
/// the list, ends across what of those faces their mitres leave it: two at
/// a hip's foot, three of an apex's four hips (#942). At a corner of three
/// the others lie on the edge's own faces.
pub(super) fn crossed(body: &brep::Body, edges: &[EdgeId], rank: usize) -> Vec<[DVec3; 2]> {
    let edge = edges[rank];
    let ranks = ranked(body, edges);
    let convex = |other| Wedge::faced(body, other).is_ok_and(|wedge| !wedge.inwards);
    (body.edge(edge).ends.into_iter().flatten())
        .filter(|end| ranks[end].len() < ending(body, *end).count())
        .filter(|&end| ending(body, end).all(convex))
        .flat_map(|end| ending(body, end).filter(move |&other| other != edge))
        .filter_map(|other| body.edge(other).ends)
        .map(|ends| ends.map(|end| body.vertex(end).point))
        .collect()
}

/// Each two of `edges` ending together at a convex corner where four or
/// more edges end, not every one of them in the list, by their ranks, the
/// lower first: the earlier's cut, carried past the corner, may end on the
/// walls of the later, whose own cut takes that away (#942).
pub(super) fn sharing(body: &brep::Body, edges: &[EdgeId]) -> Vec<[usize; 2]> {
    let convex = |other| Wedge::faced(body, other).is_ok_and(|wedge| !wedge.inwards);
    let mut pairs = Vec::new();
    for (corner, ranks) in ranked(body, edges) {
        let count = ending(body, corner).count();
        if count > 3 && ranks.len() < count && ending(body, corner).all(convex) {
            for (index, &earlier) in ranks.iter().enumerate() {
                pairs.extend(ranks[index + 1..].iter().map(|&later| [earlier, later]));
            }
        }
    }
    pairs
}

/// Whether `point` lies on the straight edge from `ends[0]` to `ends[1]`,
/// within `eps`.
pub(super) fn lies_on([from, to]: [DVec3; 2], point: DVec3, eps: f64) -> bool {
    let run = to - from;
    let share = ((point - from).dot(run) / run.length_squared()).clamp(0.0, 1.0);
    (from + run * share).distance(point) <= eps
}

/// The edges that end at a corner.
fn ending(body: &brep::Body, corner: VertexId) -> impl Iterator<Item = EdgeId> + '_ {
    body.edge_ids().filter(move |&edge| {
        body.edge(edge)
            .ends
            .is_some_and(|ends| ends.contains(&corner))
    })
}

/// Whether every edge ending at `corner` is straight between two flat faces
/// meeting inwards: a pocket's bottom corner, where two fills beside the
/// third, left out, meet in a valley.
pub(super) fn hollow(body: &brep::Body, corner: VertexId) -> bool {
    ending(body, corner).all(|edge| Wedge::faced(body, edge).is_ok_and(|wedge| wedge.inwards))
}

/// Whether two edges share a corner.
pub(super) fn meet(body: &brep::Body, [one, other]: [EdgeId; 2]) -> bool {
    let ends = |edge: EdgeId| body.edge(edge).ends.into_iter().flatten();
    ends(one).any(|end| ends(other).any(|theirs| theirs == end))
}

#[cfg(test)]
mod tests;
