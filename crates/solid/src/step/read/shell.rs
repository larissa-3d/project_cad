//! A manifold solid's closed shells, its outer one and those of its voids,
//! walked down to their points: each face on its surface, bounded by loops of
//! oriented edges — or held at a pole by a loop of one vertex — each edge
//! along its curve between two vertices, or, from a vertex back to itself,
//! the whole of a closed one or one lobe of one crossing itself there, listed
//! the way the kernel lists a body: a whole closed edge with no vertex, unless
//! another edge ends on the one the file gives it, where a loop goes on from
//! the one to the other (#1334). Where a loop steps between two vertices at one
//! place with no edge, the solid is listed a second time with the two made one
//! (`ends.rs`, #1342). The edges are read once every face is: a conic is the
//! kernel's own cut of the two surfaces it runs between. Each edge's stretch is
//! read once every curve is, between its vertices as they are laid back onto
//! their conic; an edge one of whose vertices stands off a face it bounds is
//! declined, and so is an edge that leaves a patch it bounds anywhere along it
//! (`patch.rs`, #1457). A torus, a ball, a cylinder or a cone standing off the edges of
//! its faces is then built again from their circles (`refitted.rs`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use glam::{DVec2, DVec3};

use super::ends::{Bounds, Ends, shared, stepped_over};
use super::geometry::{Bounding, Followed, Lying};
use super::laid_back::{Run, laid_back};
use super::refitted::refitted;
use super::{Entity, Exchange, passages};
use crate::body::caught::quietly;
use crate::brep::{Declined, ListedEdge, ListedFace, Listing, Scale, Surface};
use crate::step::Unread;

/// The two faces beside each edge listed along a stand-in, and what the file is
/// declined as unless it is gone.
type UnlessGone = Vec<([usize; 2], Unread)>;

/// The number in the file of each face and of each edge of a listing, by its
/// rank there; and the ranks of the two faces on either side of each edge
/// listed along a curve that only stands in for the file's, with what the file
/// is declined as unless that edge is gone from the body. `stepped` is the same
/// listing, rank for rank, with the vertices its loops step between made one,
/// where they step between any: for a solid declined as the file writes it.
pub struct Numbers {
    pub faces: Vec<usize>,
    pub edges: Vec<usize>,
    pub unless_gone: UnlessGone,
    pub stepped: Option<Listing>,
}

pub(super) fn listing(exchange: &Exchange, solid: usize) -> Result<(Listing, Numbers), Unread> {
    let mut walk = Walk {
        exchange,
        vertices: BTreeMap::new(),
        listing: Listing {
            faces: Vec::new(),
            edges: Vec::new(),
            vertices: Vec::new(),
        },
    };
    let (mut bounds, mut faces) = (Vec::new(), Vec::new());
    for (shell, kept) in shells(exchange, solid)? {
        for face in shell.references(1)? {
            bounds.push(walk.face(face, kept)?);
            faces.push(face);
        }
    }
    let mut sides: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (face, loops) in bounds.iter().enumerate() {
        for &(edge, _) in loops.iter().flatten() {
            sides.entry(edge).or_default().push(face);
        }
    }
    let ends = (sides.keys())
        .map(|&edge| Ok((edge, walk.ends(edge)?)))
        .collect::<Result<BTreeMap<_, _>, Unread>>()?;
    let reach = (walk.listing.vertices.iter())
        .map(|point| point.abs().max_element())
        .fold(0.0, f64::max);
    let scale = Scale::of(reach);
    for (listed, &face) in walk.listing.faces.iter().zip(&faces) {
        exchange.is_open(&listed.surface, face, scale)?;
    }
    let stepped = stepped_over(&bounds, &ends, &walk.listing.vertices, scale.eps())
        .map(|ends| (walk.clone(), ends));
    let (listing, unless_gone) = walk.listed(&bounds, &sides, ends, scale)?;
    let stepped = stepped.and_then(|(walk, ends)| {
        let listed = quietly(|| walk.listed(&bounds, &sides, ends, scale))?;
        Some(listed.ok()?.0)
    });
    let numbers = Numbers {
        faces,
        edges: sides.into_keys().collect(),
        unless_gone,
        stepped,
    };
    Ok((listing, numbers))
}

/// The solid's closed shells, each with whether its faces keep the sense the
/// file gives them: the outer one, which does, then each void, an oriented
/// shell that turns every face of its closed shell, and every bound of it,
/// the other way where its orientation is false. One listing no face declines
/// the solid, by its number.
fn shells(exchange: &Exchange, solid: usize) -> Result<Vec<(Entity<'_>, bool)>, Unread> {
    let solid = exchange.entity(solid)?;
    let voids = match solid.keyword {
        "MANIFOLD_SOLID_BREP" => Vec::new(),
        "BREP_WITH_VOIDS" => solid.references(2)?,
        _ => return Err(solid.unheld()),
    };
    let closed = |number| {
        let shell = exchange.expect(number, "CLOSED_SHELL")?;
        if shell.list(1)?.is_empty() {
            return Err(Unread::EmptyShell { shell: number });
        }
        Ok(shell)
    };
    let mut shells = vec![(closed(solid.reference(1)?)?, true)];
    for void in voids {
        let void = exchange.expect(void, "ORIENTED_CLOSED_SHELL")?;
        shells.push((closed(void.reference(2)?)?, void.flag(3)?));
    }
    Ok(shells)
}

/// The points of a face's vertices that read, which tell which part of a
/// surface swept twice the face lies on: read leniently here, and strictly
/// once its edges are.
fn corners(exchange: &Exchange, face: &Entity) -> Vec<DVec3> {
    let vertex = |number: usize| -> Option<DVec3> {
        let vertex = exchange.expect(number, "VERTEX_POINT").ok()?;
        exchange.point(vertex.reference(1).ok()?).ok()
    };
    let laps = (face.references(1).unwrap_or_default().into_iter())
        .filter_map(|bound| exchange.entity(bound).ok()?.reference(1).ok())
        .filter_map(|lap| exchange.entity(lap).ok());
    let mut corners = Vec::new();
    for lap in laps {
        if lap.keyword == "VERTEX_LOOP" {
            corners.extend(lap.reference(1).ok().and_then(vertex));
            continue;
        }
        for used in lap.references(1).unwrap_or_default() {
            let edge = (exchange.entity(used).ok())
                .and_then(|used| used.reference(3).ok())
                .and_then(|edge| exchange.entity(edge).ok());
            for rank in [1, 2] {
                let end = edge.as_ref().and_then(|edge| edge.reference(rank).ok());
                corners.extend(end.and_then(vertex));
            }
        }
    }
    corners
}

/// The listing as far as it is read, and the rank each vertex met so far
/// took in it, by its number in the file.
#[derive(Clone)]
struct Walk<'a> {
    exchange: &'a Exchange,
    vertices: BTreeMap<usize, usize>,
    listing: Listing,
}

impl Walk<'_> {
    /// The listing with its edges and its loops, once its faces are read, and
    /// what [`Numbers`] keeps of the edges listed along a stand-in.
    fn listed(
        mut self,
        bounds: &[Bounds],
        sides: &BTreeMap<usize, Vec<usize>>,
        ends: BTreeMap<usize, Ends>,
        scale: Scale,
    ) -> Result<(Listing, UnlessGone), Unread> {
        let shared = shared(sides, &ends);
        let mut read = Vec::new();
        let mut runs = Vec::new();
        let mut unless_gone = Vec::new();
        for ((&edge, faces), ends) in sides.iter().zip(ends.into_values()) {
            let on: Vec<Surface> = (faces.iter())
                .map(|&face| self.listing.faces[face].surface.clone())
                .collect();
            let followed = self.curve(&ends, &on, scale)?;
            if let Some(unread) = &followed.unless_gone {
                match faces[..] {
                    [one, other] if self.face_one_way([one, other]) => {
                        unless_gone.push(([one, other], unread.clone()));
                    }
                    _ => return Err(unread.clone()),
                }
            }
            runs.push(Run {
                curve: followed.curve.clone(),
                ends: [ends.start.0, ends.end.0],
                on,
            });
            read.push((edge, ends, followed));
        }
        let allowance = self.exchange.allowance(scale);
        if let Some(uncertainty) = self.exchange.uncertainty() {
            laid_back(&mut self.listing.vertices, &runs, uncertainty, allowance);
        }
        for (run, (edge, ..)) in runs.iter().zip(&read) {
            let ends = run.ends.map(|end| self.listing.vertices[end]);
            let analytic = (run.on.iter()).filter(|on| !matches!(on, Surface::Spline(_)));
            let mut gaps = analytic.flat_map(|surface| ends.map(|end| surface.distance(end).abs()));
            if gaps.any(|gap| gap.is_nan() || gap > allowance) {
                return Err(Unread::EdgeOffItsFaces { edge: *edge });
            }
        }
        let mut ranks = BTreeMap::new();
        for (edge, ends, followed) in read {
            ranks.insert(edge, self.edge(&ends, followed, &shared, scale)?);
        }
        for (&edge, faces) in sides {
            self.borders(&self.listing.edges[ranks[&edge].0], faces, scale)
                .map_err(|declined| match declined {
                    Declined::Unsupported => Unread::EdgeOffItsFaces { edge },
                    declined => Unread::Declined(declined),
                })?;
        }
        for (face, loops) in self.listing.faces.iter_mut().zip(bounds) {
            face.loops = (loops.iter())
                .map(|lap| {
                    (lap.iter())
                        .map(|&(edge, way)| {
                            let (rank, along) = ranks[&edge];
                            (rank, way == along)
                        })
                        .collect()
                })
                .collect();
        }
        if let Some(uncertainty) = self.exchange.uncertainty() {
            refitted(&mut self.listing, uncertainty, scale.eps());
        }
        Ok((self.listing, unless_gone))
    }

    /// The face listed, its matter behind the normal the file gives it — its
    /// surface's, or the opposite where its sense says so — and its loops,
    /// each read the way its bound says it runs, handed back to be listed
    /// once their edges are; the normal and every loop turned the other way
    /// where its shell is not `kept`. A face on a surface of a kind the
    /// reader does not take is named by its number and its name.
    fn face(&mut self, number: usize, kept: bool) -> Result<Bounds, Unread> {
        let face = self.exchange.expect(number, "ADVANCED_FACE")?;
        let on = face.reference(2)?;
        let lying = Lying {
            corners: &corners(self.exchange, &face),
            same_sense: face.flag(3).unwrap_or(true),
        };
        let read = match self.exchange.patch(on, &face).transpose() {
            Some(patch) => patch.map(|patch| (patch, true)),
            None => self.exchange.surface(on, &lying),
        };
        let (surface, agrees) = match read {
            Err(Unread::Unheld { entity, keyword }) if entity == on => {
                return Err(Unread::UnheldSurface {
                    face: number,
                    name: face.text(0)?.to_owned(),
                    keyword,
                });
            }
            read => read?,
        };
        let (mut loops, mut poles) = (Vec::new(), Vec::new());
        for bound in face.references(1)? {
            let bound = self.exchange.entity(bound)?;
            if !matches!(bound.keyword, "FACE_BOUND" | "FACE_OUTER_BOUND") {
                return Err(bound.unheld());
            }
            let lap = self.exchange.entity(bound.reference(1)?)?;
            match lap.keyword {
                "EDGE_LOOP" => {
                    let mut uses = Vec::new();
                    for used in lap.references(1)? {
                        let used = self.exchange.expect(used, "ORIENTED_EDGE")?;
                        uses.push((used.reference(3)?, used.flag(4)?));
                    }
                    if bound.flag(2)? != kept {
                        uses = (uses.into_iter().rev())
                            .map(|(edge, way)| (edge, !way))
                            .collect();
                    }
                    loops.push(uses);
                }
                "VERTEX_LOOP" => poles.push(self.vertex(lap.reference(1)?)?.0),
                _ => return Err(lap.unheld()),
            }
        }
        self.listing.faces.push(ListedFace {
            surface,
            outward: (face.flag(3)? == agrees) == kept,
            loops: Vec::new(),
            poles,
        });
        Ok(loops)
    }

    fn ends(&mut self, number: usize) -> Result<Ends, Unread> {
        let edge = self.exchange.expect(number, "EDGE_CURVE")?;
        let (start, end) = (edge.reference(1)?, edge.reference(2)?);
        Ok(Ends {
            edge: number,
            start: self.vertex(start)?,
            end: self.vertex(end)?,
            curve: edge.reference(3)?,
            same_sense: edge.flag(4)?,
        })
    }

    /// The kernel's curve of an edge between the surfaces it runs `on`.
    fn curve(&self, ends: &Ends, on: &[Surface], scale: Scale) -> Result<Followed, Unread> {
        let bounding = Bounding {
            on,
            through: [ends.start.1, ends.end.1],
            same_sense: ends.same_sense,
            scale,
            edge: ends.edge,
        };
        self.exchange.curve(ends.curve, &bounding)
    }

    /// Whether an edge stands all along on the patches among the faces it
    /// parts, within the kernel's own tolerance.
    fn borders(&self, edge: &ListedEdge, faces: &[usize], scale: Scale) -> Result<(), Declined> {
        (faces.iter())
            .map(|&face| &self.listing.faces[face].surface)
            .filter(|surface| matches!(surface, Surface::Spline(_)))
            .try_for_each(|patch| edge.stands_on(patch, scale.eps()))
    }

    /// Whether two faces lying on one plane face the same way, as two that are
    /// one once the shell is tidied do.
    fn face_one_way(&self, faces: [usize; 2]) -> bool {
        let [one, other] = faces.map(|face| {
            let face = &self.listing.faces[face];
            let normal = face.surface.normal(DVec2::ZERO);
            if face.outward { normal } else { -normal }
        });
        one.dot(other) > 0.0
    }

    /// The edge listed along the curve it follows, between its vertices as
    /// listed, its rank, and whether it runs from the file's start to its
    /// end: up its curve's parameter, which grows the file's way or the
    /// other.
    fn edge(
        &mut self,
        ends: &Ends,
        followed: Followed,
        shared: &BTreeSet<usize>,
        scale: Scale,
    ) -> Result<(usize, bool), Unread> {
        let along = ends.same_sense == followed.agrees;
        let (first, last) = if along {
            (ends.start.0, ends.end.0)
        } else {
            (ends.end.0, ends.start.0)
        };
        let points = [first, last].map(|vertex| self.listing.vertices[vertex]);
        let [from, to] = passages::run(&followed, points, scale.eps());
        let whole = first == last && from == to && !shared.contains(&first);
        let to = match followed.curve.period() {
            Some(period) if to <= from => to + period,
            _ => to,
        };
        if to.partial_cmp(&from) != Some(Ordering::Greater) {
            return Err(Unread::Malformed {
                entity: Some(ends.edge),
            });
        }
        self.listing.edges.push(ListedEdge {
            curve: followed.curve,
            from,
            to,
            ends: (!whole).then_some([first, last]),
            sides: Vec::new(),
        });
        Ok((self.listing.edges.len() - 1, along))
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
