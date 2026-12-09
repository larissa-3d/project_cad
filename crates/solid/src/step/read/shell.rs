//! A manifold solid's closed shell walked down to its points: each face on
//! its surface, bounded by loops of oriented edges, each edge along its
//! curve between two vertices — or, from a vertex back to itself, the whole
//! of a closed one — listed the way the kernel lists a body.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use glam::DVec3;

use super::Exchange;
use crate::brep::{ListedEdge, ListedFace, Listing};
use crate::step::Unread;

pub(super) fn listing(exchange: &Exchange) -> Result<Listing, Unread> {
    let solid = exchange
        .first("MANIFOLD_SOLID_BREP")
        .ok_or(Unread::NoSolid)?;
    let shell = exchange.expect(solid.reference(1)?, "CLOSED_SHELL")?;
    let mut walk = Walk {
        exchange,
        edges: BTreeMap::new(),
        vertices: BTreeMap::new(),
        listing: Listing {
            faces: Vec::new(),
            edges: Vec::new(),
            vertices: Vec::new(),
        },
    };
    for face in shell.references(1)? {
        walk.face(face)?;
    }
    Ok(walk.listing)
}

/// The listing as far as it is read, and the rank each edge and vertex met
/// so far took in it, by its number in the file.
struct Walk<'a> {
    exchange: &'a Exchange,
    edges: BTreeMap<usize, (usize, bool)>,
    vertices: BTreeMap<usize, usize>,
    listing: Listing,
}

impl Walk<'_> {
    /// The face, its matter behind the normal the file gives it — its
    /// surface's, or the opposite where its sense says so — and each of its
    /// loops read the way its bound says it runs. A face on a surface of a
    /// kind the reader does not take is named by its number and its name.
    fn face(&mut self, number: usize) -> Result<(), Unread> {
        let face = self.exchange.expect(number, "ADVANCED_FACE")?;
        let on = face.reference(2)?;
        let (surface, agrees) = match self.exchange.surface(on) {
            Err(Unread::Unheld { entity, keyword }) if entity == on => {
                return Err(Unread::UnheldSurface {
                    face: number,
                    name: face.text(0)?.to_owned(),
                    keyword,
                });
            }
            read => read?,
        };
        let mut loops = Vec::new();
        for bound in face.references(1)? {
            let bound = self.exchange.entity(bound)?;
            if !matches!(bound.keyword, "FACE_BOUND" | "FACE_OUTER_BOUND") {
                return Err(bound.unheld());
            }
            let edges = self.exchange.expect(bound.reference(1)?, "EDGE_LOOP")?;
            let mut lap = Vec::new();
            for used in edges.references(1)? {
                lap.push(self.oriented(used)?);
            }
            if !bound.flag(2)? {
                lap = lap
                    .into_iter()
                    .rev()
                    .map(|(edge, way)| (edge, !way))
                    .collect();
            }
            loops.push(lap);
        }
        self.listing.faces.push(ListedFace {
            surface,
            outward: face.flag(3)? == agrees,
            loops,
            poles: Vec::new(),
        });
        Ok(())
    }

    /// The edge an oriented edge uses, and whether it runs along the
    /// kernel's edge.
    fn oriented(&mut self, number: usize) -> Result<(usize, bool), Unread> {
        let used = self.exchange.expect(number, "ORIENTED_EDGE")?;
        let (edge, along) = self.edge(used.reference(3)?)?;
        Ok((edge, used.flag(4)? == along))
    }

    /// The edge's rank, and whether the kernel's edge runs from the file's
    /// start to its end: up its curve's parameter, which runs the file's way
    /// or the other.
    fn edge(&mut self, number: usize) -> Result<(usize, bool), Unread> {
        if let Some(known) = self.edges.get(&number) {
            return Ok(*known);
        }
        let edge = self.exchange.expect(number, "EDGE_CURVE")?;
        let (start, end) = (edge.reference(1)?, edge.reference(2)?);
        let (curve, agrees) = self.exchange.curve(edge.reference(3)?)?;
        let along = edge.flag(4)? == agrees;
        let (first, last) = if along { (start, end) } else { (end, start) };
        let (first, from) = self.vertex(first)?;
        let (last, to) = self.vertex(last)?;
        let (from, to) = (curve.parameter(from), curve.parameter(to));
        let to = match curve.period() {
            Some(period) if start == end => from + period,
            Some(period) if to <= from => to + period,
            _ => to,
        };
        if to.partial_cmp(&from) != Some(Ordering::Greater) {
            return Err(edge.malformed());
        }
        self.listing.edges.push(ListedEdge {
            curve,
            from,
            to,
            ends: (start != end).then_some([first, last]),
            sides: Vec::new(),
        });
        let known = (self.listing.edges.len() - 1, along);
        self.edges.insert(number, known);
        Ok(known)
    }

    fn vertex(&mut self, number: usize) -> Result<(usize, DVec3), Unread> {
        let vertex = self.exchange.expect(number, "VERTEX_POINT")?;
        let point = self.exchange.point(vertex.reference(1)?)?;
        let rank = *self.vertices.entry(number).or_insert_with(|| {
            self.listing.vertices.push(point);
            self.listing.vertices.len() - 1
        });
        Ok((rank, point))
    }
}
