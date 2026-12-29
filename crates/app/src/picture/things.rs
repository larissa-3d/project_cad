//! The things of a part as a view shows them, each found again by its name:
//! where a line may go to it, and which stretches of it are in sight.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use egui::{Pos2, Rect, vec2};
use glam::{DVec3, Vec3};
use larissa_mcp::Thing;
use larissa_part::PartDocument;
use larissa_sketch::DimensionTarget;
use larissa_solid::{Body, DrawnEdge, DrawnVertex, EdgeLaid, EdgeName};

use super::dimension::Laid;
use super::eye::Eye;
use super::hiding::{Hiding, Stands};
use super::labels::nearest_on;
use super::sight::Sight;

/// How a thing shows in a view.
pub(super) enum Shows {
    Hidden,
    /// The part has nothing to draw for it, or it lies off the picture.
    NotDrawn,
    /// A face, by the pixel well inside it.
    Over(Pos2),
    /// A value, by the pixel it is written at, and those of its strokes a
    /// line may go to when another value is written there.
    Written(Pos2, Vec<Pos2>),
    /// The pixels a line may go to, the best first.
    At(Vec<Pos2>),
}

impl Shows {
    pub fn tip(&self) -> Option<Pos2> {
        match self {
            Self::Hidden | Self::NotDrawn => None,
            Self::Over(tip) => Some(*tip),
            Self::At(tips) | Self::Written(_, tips) => tips.first().copied(),
        }
    }
}

pub(super) struct Things<'a> {
    pub part: &'a PartDocument,
    pub eye: &'a Eye,
    pub sight: Sight,
    edges: Vec<BTreeMap<EdgeName, Edge>>,
    corners: Vec<Vec<(DrawnVertex, Pos2, Stands)>>,
}

/// An edge by its places, one every few pixels.
pub(super) struct Edge {
    places: Vec<Place>,
}

struct Place {
    point: DVec3,
    at: Pos2,
    depth: f64,
    stands: Stands,
    /// Whether the edge turns there, or ends.
    is_a_bend: bool,
}

impl<'a> Things<'a> {
    pub fn of(part: &'a PartDocument, eye: &'a Eye) -> Self {
        let hiding = Hiding::of(part, eye);
        let shows = eye.shows();
        let (mut edges, mut corners) = (Vec::new(), Vec::new());
        for (rank, body) in part.bodies().iter().enumerate() {
            let laid = body.edges();
            let between: HashMap<&EdgeName, &[usize]> = laid
                .iter()
                .map(|edge| (&edge.name, edge.between.as_slice()))
                .collect();
            let drawn = body
                .drawn_edges()
                .into_iter()
                .map(|DrawnEdge { name, points }| {
                    let borders = between.get(&name).copied().unwrap_or_default();
                    let places = along(&points, eye)
                        .map(|(point, is_a_bend)| {
                            let (at, depth) = shows(point);
                            Place {
                                point,
                                at,
                                depth,
                                stands: hiding.stands(point, rank, borders),
                                is_a_bend,
                            }
                        })
                        .collect();
                    (name, Edge { places })
                });
            edges.push(drawn.collect());
            corners.push(corners_of(body, &laid, |point, borders| {
                (shows(point).0, hiding.stands(point, rank, borders))
            }));
        }
        Self {
            part,
            eye,
            sight: Sight::of(part, *eye),
            edges,
            corners,
        }
    }

    /// Every edge of the matter, with the rank of its body.
    pub fn edges(&self) -> impl Iterator<Item = (usize, &EdgeName, &Edge)> {
        let bodies = self.edges.iter().enumerate();
        bodies.flat_map(|(body, edges)| edges.iter().map(move |(name, edge)| (body, name, edge)))
    }

    pub fn shows(&self, thing: &Thing) -> Shows {
        match thing {
            Thing::Face { body, face } if !self.sight.has(*body, *face) => Shows::NotDrawn,
            Thing::Face { body, face } => self
                .sight
                .spot_on(*body, *face)
                .map_or(Shows::Hidden, Shows::Over),
            Thing::Edge { body, edge } => (self.edges.get(*body))
                .and_then(|edges| edges.get(edge))
                .map_or(Shows::NotDrawn, |edge| self.edge_shows(edge)),
            Thing::Corner { body, corner } => {
                let mut corners = self.corners.get(*body).into_iter().flatten();
                match corners.find(|(drawn, ..)| drawn.name == *corner) {
                    None => Shows::NotDrawn,
                    Some((_, at, Stands::InSight)) => Shows::At(vec![*at]),
                    Some(_) => Shows::Hidden,
                }
            }
            Thing::Dimension { sketch, target } => self.dimension_shows(*sketch, *target),
        }
    }

    /// Seen where a stretch of it is, long enough to be told from the corner of
    /// one seen end on; a short edge is, whole and from its side.
    fn edge_shows(&self, Edge { places }: &Edge) -> Shows {
        const TOLD_FROM_A_CORNER: f32 = 6.0;
        const FROM_ITS_SIDE: f64 = 0.2;
        let seen: Vec<bool> = (places.iter())
            .map(|place| place.stands == Stands::InSight)
            .collect();
        let length = |is_in: &dyn Fn(usize) -> bool| -> f32 {
            let steps = places.windows(2).enumerate();
            steps
                .filter(|(rank, _)| is_in(*rank))
                .map(|(_, pair)| pair[0].at.distance(pair[1].at))
                .sum()
        };
        let in_sight = length(&|rank| seen[rank] && seen[rank + 1]);
        let whole = length(&|_| true);
        let runs: f64 = (places.windows(2))
            .map(|pair| pair[0].point.distance(pair[1].point))
            .sum();
        let depth = places.first().map_or(0.0, |place| place.depth);
        let is_from_its_side =
            f64::from(whole) * self.eye.a_pixel_at(depth) >= FROM_ITS_SIDE * runs;
        let is_seen =
            in_sight >= TOLD_FROM_A_CORNER || (in_sight >= whole / 2.0 && is_from_its_side);
        let longest = runs_of(&seen).max_by_key(ExactSizeIterator::len);
        match longest {
            Some(run) if is_seen => {
                let share = |of: usize| places[run.start + (run.len() - 1) * of / 8].at;
                Shows::At([4, 2, 6].map(share).to_vec())
            }
            _ => Shows::Hidden,
        }
    }

    /// Written over the matter as the application writes it, and hidden only
    /// where its sketch is seen edge on.
    fn dimension_shows(&self, sketch: usize, target: DimensionTarget) -> Shows {
        let Some(laid) = Laid::of(self.part, sketch, target, self.eye) else {
            return Shows::NotDrawn;
        };
        if self.eye.sees_end_on(self.part, sketch) {
            return Shows::Hidden;
        }
        let shows = self.eye.shows();
        let whole = Rect::from_min_size(
            Pos2::ZERO,
            vec2(self.eye.width as f32, self.eye.height as f32),
        );
        let at = shows(laid.written_at.as_dvec3()).0;
        let ends: Vec<Pos2> = (laid.strokes.iter())
            .map(|end| shows(Vec3::from(end.position).as_dvec3()).0)
            .collect();
        let strokes = ends.as_chunks::<2>().0.iter();
        let mut tips: Vec<Pos2> = strokes
            .flat_map(|stroke| [nearest_on(*stroke, at), stroke[0].lerp(stroke[1], 0.5)])
            .filter(|place| whole.contains(*place))
            .collect();
        tips.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        match whole.contains(at) {
            _ if tips.is_empty() => Shows::NotDrawn,
            true => Shows::Written(at, tips),
            false => Shows::At(tips),
        }
    }
}

impl Edge {
    /// The stretches of it nothing hides, each by the places it turns at.
    pub fn in_sight(&self) -> impl Iterator<Item = Vec<DVec3>> {
        let seen: Vec<bool> = (self.places.iter())
            .map(|place| place.stands != Stands::Hidden)
            .collect();
        let runs: Vec<Range<usize>> = runs_of(&seen).collect();
        runs.into_iter().map(|run| {
            let is_kept = |rank: usize| {
                rank == run.start || rank + 1 == run.end || self.places[rank].is_a_bend
            };
            let kept = run.clone().filter(|rank| is_kept(*rank));
            kept.map(|rank| self.places[rank].point).collect()
        })
    }
}

/// Each corner with where it shows and how, by the faces of the edges that end
/// there: the edges and the corners of a body are read off the same points.
fn corners_of(
    body: &Body,
    edges: &[EdgeLaid],
    stands: impl Fn(DVec3, &[usize]) -> (Pos2, Stands),
) -> Vec<(DrawnVertex, Pos2, Stands)> {
    let mut borders: HashMap<[u64; 3], Vec<usize>> = HashMap::new();
    let key = |point: DVec3| point.to_array().map(f64::to_bits);
    for edge in edges {
        for end in edge.ends {
            borders.entry(key(end)).or_default().extend(&edge.between);
        }
    }
    let with_its_faces = |corner: DrawnVertex| {
        let faces = borders.get(&key(corner.point)).map(Vec::as_slice);
        let (at, stands) = stands(corner.point, faces.unwrap_or_default());
        (corner, at, stands)
    };
    body.drawn_vertices()
        .into_iter()
        .map(with_its_faces)
        .collect()
}

/// The places of a line, one every few pixels, and whether it turns there.
fn along(points: &[DVec3], eye: &Eye) -> impl Iterator<Item = (DVec3, bool)> {
    const APART: f32 = 2.0;
    let shows = eye.shows();
    let most = eye.width as usize;
    let steps = points.windows(2).flat_map(move |pair| {
        let ends = [shows(pair[0]).0, shows(pair[1]).0];
        let steps = (ends[0].distance(ends[1]) / APART).ceil().max(1.0) as usize;
        let steps = steps.min(most);
        let (from, to) = (pair[0], pair[1]);
        (0..steps).map(move |step| (from.lerp(to, step as f64 / steps as f64), step == 0))
    });
    steps.chain(points.last().map(|end| (*end, true)))
}

/// The stretches seen without a break.
fn runs_of(seen: &[bool]) -> impl Iterator<Item = Range<usize>> {
    let mut end = 0;
    seen.chunk_by(|one, next| one == next)
        .filter_map(move |run| {
            end += run.len();
            run[0].then(|| end - run.len()..end)
        })
}
