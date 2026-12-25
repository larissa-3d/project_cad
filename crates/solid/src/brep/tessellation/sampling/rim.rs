//! Where the rim of a pipe is sampled: a circle a bend ends on, which is a
//! meridian of the bend's ring, and which the face beyond it is laid out
//! along too (#1311).
//!
//! An edge is sampled once for the faces either side of it, and each of them
//! can be laid out only where the edge has a sample at the places that face's
//! own chart asks for. A ring asks for its rows, the levels of its faces and
//! the cut of its chart ([`round`]). A straight pipe is cut open at an angle
//! of its own grid, and so is a cone, or a ball or a flare's ring the circle is
//! no meridian of ([`circle`]); a second bend asks for the rows, the levels and
//! the cut of a ring of its own. Each reads its angles from the axes of its
//! own chart, and two of them share a place only where those happen to line
//! up, as they do on a pipe square to the axes: sampled for the first ring
//! alone, a bent pipe turned in space had a face with nowhere to be cut open.
//!
//! So such a rim takes the places of every face it bounds. Of two places
//! within the kernel's tolerance of each other one is kept: a ring's rather
//! than a wall's, since the rows of a ring are read back from their samples
//! and told from the points between them, and of two rings the same one's all
//! along the rim. A plane asks for no place, and a rim between one bend and
//! planes alone stands on the bend's rows and nothing else.
//!
//! Only the rounds bounding the edge are asked. A ring elsewhere on the body
//! the circle happens to be a meridian of — the bend it once ended, cut away
//! along that stretch — lays no face along it, and its rows are no place the
//! faces there are cut at.
//!
//! [`circle`]: super::circle
//! [`round`]: super::round

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

use glam::DVec3;

use super::cone::{Grid, Spun};
use super::round::{levels_along, on_meridian};
use crate::brep::curve::Circle;
use crate::brep::surface::Surface;
use crate::brep::topology::{Body, Edge, EdgeId, SurfaceId};

/// The points between the ends of the edge `id`, along `circle`, in the way
/// the edge runs: `on_its_wall`'s, where it is a meridian of no sphere and no
/// torus it bounds; else the places of each it is a meridian of, and
/// `on_its_wall`'s besides where it bounds a face of another surface than
/// those and planes.
pub(super) fn of_edge(
    body: &Body,
    (id, circle): (EdgeId, &Circle),
    grids: &BTreeMap<SurfaceId, Grid>,
    on_its_wall: impl FnOnce() -> Vec<DVec3>,
) -> Vec<DVec3> {
    let eps = body.scale().eps();
    let edge = body.edge(id);
    let mut rounds: Vec<_> = grids
        .iter()
        .filter_map(|(surface, grid)| match grid.spun {
            Spun::Round(round) if round.meridian(circle, eps) => Some((*surface, round, grid.rows)),
            Spun::Round(_) | Spun::Cone(_) => None,
        })
        .collect();
    if rounds.is_empty() {
        return on_its_wall();
    }
    let mut others: BTreeSet<SurfaceId> = (body.uses(id).into_iter())
        .map(|(face, _)| body.face(face).surface)
        .collect();
    rounds.retain(|(surface, ..)| others.remove(surface));
    let mut asked: Vec<Vec<DVec3>> = (rounds.iter())
        .map(|(surface, round, rows)| {
            let levels = levels_along(body, *surface, edge, round, eps);
            on_meridian(circle, edge, round, *rows, &levels, eps)
        })
        .collect();
    let beyond = (others.iter()).any(|other| !matches!(body.surface(*other), Surface::Plane(_)));
    if asked.is_empty() || beyond {
        asked.push(on_its_wall());
    }
    match asked.len() {
        1 => asked.remove(0),
        _ => merged(circle, edge, &asked.concat(), eps),
    }
}

/// `places` on `circle`, each once and in the way `edge` runs: of two within
/// `eps` of each other, the one standing first in `places`.
fn merged(circle: &Circle, edge: &Edge, places: &[DVec3], eps: f64) -> Vec<DVec3> {
    let low = edge.from.min(edge.to);
    let mut along: Vec<(f64, usize)> = (places.iter().enumerate())
        .map(|(rank, point)| {
            let turned = (circle.parameter(*point) - low).rem_euclid(TAU);
            (turned, rank)
        })
        .collect();
    along.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.1.cmp(&other.1)));
    let one_place = |one: usize, other: usize| (places[one] - places[other]).length() <= eps;
    let mut kept: Vec<usize> = Vec::with_capacity(along.len());
    for (_, rank) in along {
        match kept.last_mut() {
            Some(last) if one_place(*last, rank) => *last = rank.min(*last),
            _ => kept.push(rank),
        }
    }
    if edge.ends.is_none()
        && let [first, .., last] = kept[..]
        && one_place(first, last)
    {
        if last < first {
            kept.remove(0);
        } else {
            kept.pop();
        }
    }
    if edge.to < edge.from {
        kept.reverse();
    }
    kept.into_iter().map(|rank| places[rank]).collect()
}

#[cfg(test)]
mod tests;
