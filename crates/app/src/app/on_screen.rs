//! Where the view shows a point of the drawing, for the driver tests that
//! click it there: through the camera and the canvas of the last frame drawn.
#![cfg(feature = "test-support")]

use glam::{DVec2, DVec3};
use larissa_solid::EdgeName;

use super::CaoApp;
use crate::screens::part_tree::state::{PartTree, Points};
use crate::screens::viewport::part_measure::{Axis, Under, measured, offered};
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
/// dashed line joins, the first pick's first; for a component of a distance,
/// the axis it runs along, whose colour it is drawn in, and the side it is
/// written on.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasureWritten {
    pub text: String,
    pub at: DVec3,
    pub between: Option<[DVec3; 2]>,
    pub along: Option<Along>,
}

/// The axis a component of a distance runs along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    X,
    Y,
    Z,
}

/// What the measure tool's palette shows while it floats over the view: the
/// reading made now, no history, row by row from the top, each its label and
/// its value as written — « — » where nothing is read.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasurePalette {
    pub rows: Vec<(String, String)>,
}

impl CaoApp {
    /// What the measure tool lights under the hand on an imported body.
    pub fn what_the_measure_lights(&self) -> Option<MeasureLit> {
        let part = self.part_opened()?;
        Some(match part.viewport.part_measure.lit.as_ref()? {
            Under::Vertex { at, .. } => MeasureLit::Vertex(*at),
            Under::Edge(name) => {
                let shown = part.viewport.part_shown(&part.doc);
                let measure = &part.viewport.part_measure;
                let body = measure.lit_body(measured(shown.as_deref(), &part.doc))?;
                MeasureLit::Edge(part.viewport.edge_points(body, name)?)
            }
            Under::Face { face, .. } => MeasureLit::Face(*face),
        })
    }

    /// The measure tool's palette, while it floats over the view.
    pub fn the_measure_palette(&self) -> Option<MeasurePalette> {
        let part = self.part_opened()?;
        let config = &part.viewport.config;
        let rows = part.viewport.part_measure.rows(
            self.remembered.lang(),
            config.unit,
            config.measure_figures,
        );
        offered(&part.editor, &part.doc).then(|| MeasurePalette {
            rows: (rows.into_iter())
                .map(|row| (row.label, row.value))
                .collect(),
        })
    }

    /// Every pill the measure tool writes in the view of an imported body:
    /// the last measure, then, while they are written, the components of a
    /// distance.
    pub fn what_the_measure_writes(&self) -> Vec<MeasureWritten> {
        let Some(part) = self.part_opened() else {
            return Vec::new();
        };
        let Some(written) = part.viewport.part_measure.written.as_ref() else {
            return Vec::new();
        };
        let config = &part.viewport.config;
        let components = match config.measure_components {
            true => written.components(config.unit, config.measure_figures),
            false => Vec::new(),
        };
        let headline = MeasureWritten {
            text: written.text.clone(),
            at: written.at,
            between: written.between,
            along: None,
        };
        let components = components.into_iter().map(|component| MeasureWritten {
            at: (component.side[0] + component.side[1]) / 2.0,
            between: Some(component.side),
            along: Some(match component.axis {
                Axis::X => Along::X,
                Axis::Y => Along::Y,
                Axis::Z => Along::Z,
            }),
            text: component.text,
        });
        std::iter::once(headline).chain(components).collect()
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
        let copies = drawing.patterns.iter().flat_map(|pattern| &pattern.copies);
        let rows = [
            &drawing.strokes,
            &drawing.areas,
            &drawing.dimensions,
            &drawing.rules,
        ];
        let row = rows
            .into_iter()
            .flatten()
            .chain(copies)
            .find(|row| row.points == lit)?;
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
