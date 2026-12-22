//! The edge of the part under the hand while the edge panel is open: lit as
//! the hand passes, taken by a click; and the edge or the vertex under it for
//! a measure, on whichever body of a part of several it is, with that body's
//! rank.

use std::borrow::Cow;
use std::cell::OnceCell;

use glam::DVec3;
use larissa_render::MatterInFront;
use larissa_solid::{Body, DrawnEdge, DrawnVertex, EdgeName};

use crate::screens::blend::BlendState;

use super::super::edges::EdgesAndVertices;
use super::super::render::to_screen;
use super::super::section::Section;
use super::super::{EDGE_REACH, ViewportState, to_ndc};

/// How much nearer the eye than a point of an edge, as a share of how far it
/// stands, the matter has to be met to hide it: the faces along the edge are
/// met at the edge itself, give or take their triangles.
const IN_FRONT: f64 = 1e-3;

/// Lights the nearest edge in sight within reach of the hand, and hands it to
/// the panel on a click, in place of those chosen, or added to them or taken
/// out with Cmd or Shift held; a click reaching none leaves the panel's edges
/// as they were.
pub(crate) fn pick_an_edge(
    state: &mut ViewportState,
    response: &egui::Response,
    rect: egui::Rect,
    body: &Body,
    blend: &mut BlendState,
) {
    let under = response.hover_pos().and_then(|at| {
        let sight = Sight::of(state, std::slice::from_ref(body))?;
        edge_under(&sight, at, rect).map(|(_, name)| name)
    });
    if response.clicked()
        && let Some(name) = &under
    {
        let adding = response
            .ctx
            .input(|input| input.modifiers.command || input.modifiers.shift);
        match adding {
            true => blend.toggle(name.clone()),
            false => blend.choose(name.clone()),
        }
    }
    state.edge_under_the_hand = under;
}

/// What of the part the hand is offered, body by body, and the matter that
/// may hide it from the eye: worked out once for every picker of a frame, and
/// the matter only once one of them has something within reach, since under
/// a section it is a copy of the side drawn opaque.
pub(super) struct Sight<'a> {
    state: &'a ViewportState,
    bodies: &'a [Body],
    offered: Vec<Offered>,
    drawn: Vec<EdgesAndVertices>,
    hiding: OnceCell<Vec<Cow<'a, Body>>>,
}

impl<'a> Sight<'a> {
    /// All of the part while no section is shown; under one, the side of it
    /// drawn opaque, and nothing when no side is.
    pub(super) fn of(state: &'a ViewportState, bodies: &'a [Body]) -> Option<Sight<'a>> {
        let offered = match state.section_shown() {
            None => bodies.iter().map(|_| Offered::Everywhere).collect(),
            Some(section) => (bodies.iter())
                .map(|body| Offered::by(section, body))
                .collect::<Option<_>>()?,
        };
        state.sections.make_room_for(bodies.len());
        Some(Sight {
            state,
            bodies,
            offered,
            drawn: state.edges.of_each(bodies),
            hiding: OnceCell::new(),
        })
    }

    /// Whether nothing of the part stands between the eye and `point`, seen
    /// at `on_screen`: its bodies, or the side of each the section shown
    /// draws opaque.
    fn sees(&self, on_screen: Option<egui::Pos2>, point: DVec3, rect: egui::Rect) -> bool {
        let hiding = self.hiding.get_or_init(|| {
            let sectioned = |body| match self.state.section_shown() {
                None => Cow::Borrowed(body),
                Some(section) => self.state.sections.sectioned(section, body).opaque,
            };
            self.bodies.iter().map(sectioned).collect()
        });
        in_sight(self.state, hiding, on_screen, point, rect)
    }

    /// Each body's rank, where its points are offered, and its edges and
    /// vertices as drawn.
    fn each_body(&self) -> impl Iterator<Item = (usize, &Offered, &[DrawnEdge], &[DrawnVertex])> {
        (self.offered.iter().zip(&self.drawn))
            .enumerate()
            .map(|(rank, (offered, (edges, vertices)))| (rank, offered, &**edges, &**vertices))
    }
}

/// The edge nearest the hand on screen, within reach, that nothing of the
/// part hides, and the rank of its body.
pub(super) fn edge_under(
    sight: &Sight<'_>,
    at: egui::Pos2,
    rect: egui::Rect,
) -> Option<(usize, EdgeName)> {
    let view_projection = sight.state.camera.view_projection(rect.aspect_ratio());
    let seen = |point: DVec3| to_screen(point, view_projection, rect);
    let mut within: Vec<(f32, usize, &DrawnEdge, DVec3)> = (sight.each_body())
        .flat_map(|(rank, offered, edges, _)| edges.iter().map(move |edge| (rank, offered, edge)))
        .filter_map(|(rank, offered, edge)| {
            let segments = edge
                .points
                .windows(2)
                .filter_map(|pair| offered.part_of(pair[0], pair[1]));
            let (distance, point) = nearest_on_screen(seen, segments, at)?;
            (distance <= EDGE_REACH).then_some((distance, rank, edge, point))
        })
        .collect();
    within.sort_by(|one, other| one.0.total_cmp(&other.0));
    within
        .into_iter()
        .find(|(.., point)| sight.sees(seen(*point), *point, rect))
        .map(|(_, rank, edge, _)| (rank, edge.name.clone()))
}

/// The vertex nearest the hand on screen, within the reach an edge is taken
/// at, offered as an edge is, and that nothing of the part hides, and the
/// rank of its body: read off the vertices kept with the edges, the winner's
/// alone copied.
pub(super) fn vertex_under(
    sight: &Sight<'_>,
    at: egui::Pos2,
    rect: egui::Rect,
) -> Option<(usize, DrawnVertex)> {
    let view_projection = sight.state.camera.view_projection(rect.aspect_ratio());
    let mut within: Vec<(f32, usize, &DrawnVertex, egui::Pos2)> = (sight.each_body())
        .flat_map(|(rank, offered, _, vertices)| {
            (vertices.iter())
                .filter(move |vertex| offered.holds(vertex.point))
                .map(move |vertex| (rank, vertex))
        })
        .filter_map(|(rank, vertex)| {
            let seen = to_screen(vertex.point, view_projection, rect)?;
            let distance = seen.distance(at);
            (distance <= EDGE_REACH).then_some((distance, rank, vertex, seen))
        })
        .collect();
    within.sort_by(|one, other| one.0.total_cmp(&other.0));
    within
        .into_iter()
        .find(|(_, _, vertex, seen)| sight.sees(Some(*seen), vertex.point, rect))
        .map(|(_, rank, vertex, _)| (rank, vertex.clone()))
}

/// Where the points of an edge are offered to the hand: on a side of the
/// section drawn opaque, a place lying on the plane going behind it as the
/// kernel parts the body; everywhere while no section is shown.
enum Offered {
    Everywhere,
    /// Where `towards · p <= offset`.
    Below {
        towards: DVec3,
        offset: f64,
    },
}

impl Offered {
    /// `None` when no side of the section is drawn opaque.
    fn by(section: &Section, body: &Body) -> Option<Self> {
        let plane = section.cutting_plane();
        let towards = plane.normal();
        let offset = towards.dot(plane.origin) + body.on_a_plane();
        match (section.behind, section.in_front) {
            (MatterInFront::Opaque, MatterInFront::Opaque) => Some(Self::Everywhere),
            (MatterInFront::Opaque, _) => Some(Self::Below { towards, offset }),
            (_, MatterInFront::Opaque) => Some(Self::Below {
                towards: -towards,
                offset: -offset,
            }),
            _ => None,
        }
    }

    fn holds(&self, point: DVec3) -> bool {
        self.part_of(point, point).is_some()
    }

    /// The part of the segment from `start` to `end` offered, if any.
    fn part_of(&self, start: DVec3, end: DVec3) -> Option<(DVec3, DVec3)> {
        let Self::Below { towards, offset } = *self else {
            return Some((start, end));
        };
        let (from, to) = (towards.dot(start) - offset, towards.dot(end) - offset);
        let crossing = || start.lerp(end, from / (from - to));
        match (from <= 0.0, to <= 0.0) {
            (true, true) => Some((start, end)),
            (true, false) => Some((start, crossing())),
            (false, true) => Some((crossing(), end)),
            (false, false) => None,
        }
    }
}

/// How far from `at` the edge made of these segments passes on screen, and
/// the point of it that comes nearest.
fn nearest_on_screen(
    seen: impl Fn(DVec3) -> Option<egui::Pos2>,
    segments: impl Iterator<Item = (DVec3, DVec3)>,
    at: egui::Pos2,
) -> Option<(f32, DVec3)> {
    segments
        .filter_map(|(from, to)| {
            let start = seen(from)?;
            let end = seen(to)?;
            let along = end - start;
            let length = along.length_sq();
            let t = match length > 0.0 {
                true => ((at - start).dot(along) / length).clamp(0.0, 1.0),
                false => 0.0,
            };
            let distance = (start + along * t).distance(at);
            Some((distance, from.lerp(to, f64::from(t))))
        })
        .min_by(|one, other| one.0.total_cmp(&other.0))
}

/// Whether nothing of `matter` stands between the eye and this point.
fn in_sight(
    state: &ViewportState,
    matter: &[Cow<'_, Body>],
    on_screen: Option<egui::Pos2>,
    point: DVec3,
    rect: egui::Rect,
) -> bool {
    let Some(on_screen) = on_screen else {
        return false;
    };
    let (origin, direction) = state
        .camera
        .ray(to_ndc(on_screen, rect), rect.aspect_ratio());
    let (origin, direction) = (origin.as_dvec3(), direction.as_dvec3().normalize());
    let along = (point - origin).dot(direction);
    matter.iter().all(|body| {
        body.ray_hit(origin, direction)
            .is_none_or(|hit| hit.distance >= along - IN_FRONT * along.abs().max(1.0))
    })
}
