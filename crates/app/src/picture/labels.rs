//! Where the names go on a picture of the part: each beside the thing it is
//! of, only where that thing is seen, covering no other name.

use std::collections::HashMap;

use egui::{Pos2, Rect, Vec2, pos2};
use glam::{DVec2, Vec3};
use larissa_mcp::{Named, Thing};
use larissa_part::PartDocument;
use larissa_render::srgb;
use larissa_solid::{DrawnEdge, DrawnVertex};

pub use super::eye::Eye;
use super::room::Room;
use super::sight::Sight;
use crate::screens::annotations;

/// A name, `rect` being where it is written and `tip` the pixel its line goes
/// to.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub name: String,
    pub rect: Rect,
    pub tip: Pos2,
}

/// What became of the names asked, each once and in the order asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub labels: Vec<Label>,
    pub hidden: Vec<String>,
    pub left_off: Vec<String>,
}

/// How a thing shows in a view.
enum Shows {
    Hidden,
    /// Seen, but nowhere on the picture a line could go to.
    OffThePicture,
    /// A face, by the pixel well inside it.
    Over(Pos2),
    /// A value, by the pixel it is written at, and those of its strokes a
    /// line may go to when another value is written there.
    Written(Pos2, Vec<Pos2>),
    /// The pixels a line may go to, the best first.
    At(Vec<Pos2>),
}

/// `measured` is the room a name takes, in pixels, its margins included.
pub fn place(
    part: &PartDocument,
    eye: &Eye,
    names: &[Named],
    measured: &dyn Fn(&str) -> Vec2,
) -> Placed {
    let sight = Sight::of(part, eye);
    let things = Things::of(part, eye, &sight);
    let shown: Vec<Shows> = names
        .iter()
        .map(|named| things.shows(&named.thing))
        .collect();
    let tips = shown.iter().filter_map(Shows::tip).collect();
    let mut room = Room::of(&sight, eye, tips);

    // A name that fits on its own face, or where a value is written, is read
    // at once: those have their place before any that needs a line.
    let mut laid: Vec<Option<(Rect, Pos2)>> = vec![None; names.len()];
    for (rank, shows) in shown.iter().enumerate() {
        let size = measured(&names[rank].name);
        laid[rank] = match shows {
            Shows::Over(spot) => room.on_the_face(*spot, size),
            Shows::Written(at, _) => room.right_there(*at, size),
            _ => None,
        };
    }
    for (rank, shows) in shown.iter().enumerate() {
        let tips: &[Pos2] = match shows {
            _ if laid[rank].is_some() => continue,
            Shows::Hidden | Shows::OffThePicture => continue,
            Shows::Over(tip) => std::slice::from_ref(tip),
            Shows::At(tips) | Shows::Written(_, tips) => tips,
        };
        laid[rank] = room.beside(tips, measured(&names[rank].name));
    }

    let mut placed = Placed::default();
    for ((named, shows), laid) in names.iter().zip(&shown).zip(laid) {
        let name = named.name.clone();
        match (shows, laid) {
            (Shows::Hidden, _) => placed.hidden.push(name),
            (_, Some((rect, tip))) => placed.labels.push(Label { name, rect, tip }),
            (_, None) => placed.left_off.push(name),
        }
    }
    placed
}

impl Shows {
    fn tip(&self) -> Option<Pos2> {
        match self {
            Self::Hidden | Self::OffThePicture => None,
            Self::Over(tip) => Some(*tip),
            Self::At(tips) | Self::Written(_, tips) => tips.first().copied(),
        }
    }
}

/// The part as it is drawn, each edge and corner found again by its name.
struct Things<'a> {
    part: &'a PartDocument,
    eye: &'a Eye,
    sight: &'a Sight<'a>,
    edges: Vec<HashMap<larissa_solid::EdgeName, DrawnEdge>>,
    corners: Vec<Vec<DrawnVertex>>,
}

impl<'a> Things<'a> {
    fn of(part: &'a PartDocument, eye: &'a Eye, sight: &'a Sight<'a>) -> Self {
        let bodies = part.bodies().iter();
        let edges = bodies.clone().map(|body| {
            let drawn = body.drawn_edges().into_iter();
            drawn.map(|edge| (edge.name.clone(), edge)).collect()
        });
        Self {
            part,
            eye,
            sight,
            edges: edges.collect(),
            corners: bodies.map(|body| body.drawn_vertices()).collect(),
        }
    }

    fn shows(&self, thing: &Thing) -> Shows {
        match thing {
            Thing::Face { body, face } => self
                .sight
                .spot_on(*body, *face)
                .map_or(Shows::Hidden, Shows::Over),
            Thing::Edge { body, edge } => self.edges[*body]
                .get(edge)
                .map_or(Shows::Hidden, |edge| self.edge_shows(edge)),
            Thing::Corner { body, corner } => {
                let mut corners = self.corners[*body].iter();
                let corner = corners.find(|drawn| drawn.name == *corner);
                let place = corner.map(|corner| self.eye.shows()(corner.point));
                match place.filter(|place| self.sight.sees(*place)) {
                    Some((at, _)) => Shows::At(vec![at]),
                    None => Shows::Hidden,
                }
            }
            Thing::Dimension { sketch, target } => self.dimension_shows(*sketch, *target),
        }
    }

    /// Seen where a stretch of it is, long enough to be told from the corner of
    /// one seen end on; a short edge is, whole and from its side.
    fn edge_shows(&self, edge: &DrawnEdge) -> Shows {
        const TOLD_FROM_A_CORNER: f32 = 6.0;
        const LEAST: f32 = 1.5;
        const FROM_ITS_SIDE: f64 = 0.2;
        let places = self.sight.along(&edge.points);
        let seen: Vec<bool> = places.iter().map(|at| self.sight.sees(*at)).collect();
        let length = |is_in: &dyn Fn(usize) -> bool| -> f32 {
            let steps = places.windows(2).enumerate();
            steps
                .filter(|(rank, _)| is_in(*rank))
                .map(|(_, pair)| pair[0].0.distance(pair[1].0))
                .sum()
        };
        let in_sight = length(&|rank| seen[rank] && seen[rank + 1]);
        let whole = length(&|_| true);
        let runs: f64 = (edge.points.windows(2))
            .map(|pair| pair[0].distance(pair[1]))
            .sum();
        let depth = places.first().map_or(0.0, |(_, depth)| *depth);
        let is_from_its_side =
            f64::from(whole) * self.eye.a_pixel_at(depth) >= FROM_ITS_SIDE * runs;
        let is_seen = in_sight >= TOLD_FROM_A_CORNER
            || (whole >= LEAST && in_sight >= whole / 2.0 && is_from_its_side);
        match longest_run(&seen) {
            Some(run) if is_seen => {
                let share = |of: usize| places[run.start + (run.len() - 1) * of / 8].0;
                Shows::At([4, 2, 6].map(share).to_vec())
            }
            _ => Shows::Hidden,
        }
    }

    /// Written over the matter as the application writes it, and hidden only
    /// where its sketch is seen edge on.
    fn dimension_shows(&self, sketch: usize, target: larissa_sketch::DimensionTarget) -> Shows {
        const EDGE_ON: f64 = 0.15;
        let drawing = &self.part.sketches()[sketch];
        let towards = self.eye.camera.forward().as_dvec3();
        if drawing.plane.normal().dot(towards).abs() < EDGE_ON {
            return Shows::Hidden;
        }
        let style = annotations::Style {
            color: srgb(0.0, 0.0, 0.0, 1.0),
            width: 1.0,
        };
        let pixel = f64::from(
            self.eye
                .camera
                .world_units_per_pixel(self.eye.height as f32),
        );
        let mut strokes = Vec::new();
        let written = annotations::push(&mut strokes, drawing, target, &style, pixel, DVec2::ZERO);
        let Some(written) = written else {
            return Shows::Hidden;
        };
        let shows = self.eye.shows();
        let whole = Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(self.eye.width as f32, self.eye.height as f32),
        );
        let at = shows(drawing.plane.to_world(written)).0;
        let ends: Vec<Pos2> = strokes
            .iter()
            .map(|end| shows(Vec3::from(end.position).as_dvec3()).0)
            .collect();
        let strokes = ends.as_chunks::<2>().0.iter();
        let mut tips: Vec<Pos2> = strokes
            .flat_map(|stroke| [nearest_on(*stroke, at), stroke[0].lerp(stroke[1], 0.5)])
            .filter(|place| whole.contains(*place))
            .collect();
        tips.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        match whole.contains(at) {
            _ if tips.is_empty() => Shows::OffThePicture,
            true => Shows::Written(at, tips),
            false => Shows::At(tips),
        }
    }
}

/// The longest stretch of a line that is seen without a break.
fn longest_run(seen: &[bool]) -> Option<std::ops::Range<usize>> {
    let mut longest: Option<std::ops::Range<usize>> = None;
    let mut start = 0;
    for (rank, is_seen) in seen.iter().chain([&false]).enumerate() {
        if !is_seen {
            let run = start..rank;
            if run.len() > longest.as_ref().map_or(0, ExactSizeIterator::len) {
                longest = Some(run);
            }
            start = rank + 1;
        }
    }
    longest
}

/// The pixel of a rectangle nearest a place: where its line starts.
pub(super) fn nearest_of(rect: Rect, to: Pos2) -> Pos2 {
    pos2(
        to.x.clamp(rect.min.x, rect.max.x),
        to.y.clamp(rect.min.y, rect.max.y),
    )
}

/// The place of a line nearest another.
pub(super) fn nearest_on([from, to]: [Pos2; 2], place: Pos2) -> Pos2 {
    let along = to - from;
    let share = (place - from).dot(along) / along.length_sq().max(f32::EPSILON);
    from + along * share.clamp(0.0, 1.0)
}
