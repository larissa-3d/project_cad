//! Where the view shows a point of the drawing, for the driver tests that
//! click it there: through the camera and the canvas of the last frame drawn.
#![cfg(feature = "test-support")]

use glam::{DVec2, DVec3};
use larissa_solid::EdgeName;

use super::CaoApp;
use crate::screens::part_tree::state::{PartTree, Points};
use crate::screens::viewport::part_measure::Under;
use crate::screens::{OpenPart, Screen};

/// A row of the Part tree the view lights, named as the tree names it and the
/// sketch it stands under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LitRow {
    pub sketch: String,
    pub row: String,
}

/// What of an imported body the measure tool lights under the hand: a vertex
/// where it stands, an edge by the points it is drawn through, or a face by its
/// number.
#[derive(Clone, Debug, PartialEq)]
pub enum MeasureLit {
    Vertex(DVec3),
    Edge(Vec<DVec3>),
    Face(usize),
}

/// What the measure tool writes in the view: the text of a pill, the point of
/// the world it stands at, and for a distance, the two nearest points the
/// dashed line joins, the first pick's first.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasureWritten {
    pub text: String,
    pub at: DVec3,
    pub between: Option<[DVec3; 2]>,
}

impl CaoApp {
    /// What the measure tool lights under the hand on an imported body.
    pub fn what_the_measure_lights(&self) -> Option<MeasureLit> {
        let part = self.part_opened()?;
        Some(match part.viewport.part_measure.lit.as_ref()? {
            Under::Vertex { at, .. } => MeasureLit::Vertex(*at),
            Under::Edge(name) => MeasureLit::Edge(points_of(part, name)?),
            Under::Face { face, .. } => MeasureLit::Face(*face),
        })
    }

    /// Every pill the measure tool writes in the view of an imported body.
    pub fn what_the_measure_writes(&self) -> Vec<MeasureWritten> {
        let written = self
            .part_opened()
            .and_then(|part| part.viewport.part_measure.written.as_ref());
        written
            .map(|written| MeasureWritten {
                text: written.text.clone(),
                at: written.at,
                between: written.between,
            })
            .into_iter()
            .collect()
    }

    /// Where a point of the world lands on screen: nothing while no part is
    /// drawn, or for a point behind the camera.
    pub fn where_the_view_shows(&self, world: DVec3) -> Option<egui::Pos2> {
        self.part_opened()?.viewport.where_it_shows(world)
    }

    /// The same for a point of the sketch being drawn, in that sketch's own
    /// coordinates: nothing while no sketch is.
    pub fn where_the_view_shows_the_sketch_point(&self, point: DVec2) -> Option<egui::Pos2> {
        let part = self.part_opened()?;
        let sketch = part.doc.sketches().get(part.editor.active_sketch()?)?;
        part.viewport.where_it_shows(sketch.plane.to_world(point))
    }

    /// The row of the Part tree the hand is on, as the view lights it.
    pub fn the_row_lit_by_the_hand(&self) -> Option<LitRow> {
        let part = self.part_opened()?;
        self.named(part, part.viewport.hovered_in_the_tree()?)
    }

    /// The row of the Part tree a click lit in the view.
    pub fn the_row_lit_by_a_click(&self) -> Option<LitRow> {
        let part = self.part_opened()?;
        self.named(part, part.viewport.lit()?)
    }

    /// The points of the edge of the part the hand lights, while the edge
    /// panel is open.
    pub fn the_edge_lit_by_the_hand(&self) -> Option<Vec<DVec3>> {
        let part = self.part_opened()?;
        points_of(part, part.viewport.edge_under_the_hand.as_ref()?)
    }

    /// The points of the edge the edge panel holds as chosen, while it holds
    /// just one.
    pub fn the_edge_chosen(&self) -> Option<Vec<DVec3>> {
        match <[Vec<DVec3>; 1]>::try_from(self.the_edges_chosen()) {
            Ok([edge]) => Some(edge),
            Err(_) => None,
        }
    }

    /// The points of every edge the edge panel holds as chosen.
    pub fn the_edges_chosen(&self) -> Vec<Vec<DVec3>> {
        self.part_opened().map_or_else(Vec::new, |part| {
            let chosen = part.blend.edges.iter();
            chosen.filter_map(|name| points_of(part, name)).collect()
        })
    }

    /// How many times the step reopened in the edge panel was laid as the
    /// panel held it, to be drawn.
    pub fn the_blend_previews_built(&self) -> usize {
        self.part_opened()
            .map_or(0, |part| part.viewport.previews_built())
    }

    /// The points of every edge the view lights: those chosen and the one
    /// under the hand.
    pub fn the_edges_lit(&self) -> Vec<Vec<DVec3>> {
        self.part_opened().map_or_else(Vec::new, |part| {
            let viewport = &part.viewport;
            viewport
                .edges_chosen
                .iter()
                .chain(&viewport.edge_under_the_hand)
                .filter_map(|name| points_of(part, name))
                .collect()
        })
    }

    fn named(&self, part: &OpenPart, lit: Points) -> Option<LitRow> {
        let tree = PartTree::of(&part.doc, self.remembered.lang());
        let drawing = tree
            .sketches
            .iter()
            .find(|drawing| drawing.sketch == lit.sketch())?;
        let rows = [
            &drawing.strokes,
            &drawing.areas,
            &drawing.dimensions,
            &drawing.rules,
        ];
        let row = rows.into_iter().flatten().find(|row| row.points == lit)?;
        Some(LitRow {
            sketch: drawing.name.clone(),
            row: row.name.clone(),
        })
    }

    fn part_opened(&self) -> Option<&OpenPart> {
        match &self.screen {
            Screen::PartOpened(part) => Some(part),
            Screen::StartMenu => None,
        }
    }
}

/// The points the edge of that name is drawn through, on the part its edges
/// are named on: the part as it stood before the step reopened, while one is.
fn points_of(part: &OpenPart, name: &EdgeName) -> Option<Vec<DVec3>> {
    let before = part.viewport.part_reopened(&part.doc);
    let body = before
        .as_ref()
        .map_or(part.doc.body(), |before| &before.body);
    part.viewport.edge_points(body, name)
}
