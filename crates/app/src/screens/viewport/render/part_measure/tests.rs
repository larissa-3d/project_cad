//! What app · screens/viewport/render/part_measure.rs is held to: how the
//! measure of an imported body is drawn, read off the vertices it puts in the
//! frame, with no window and no GPU, as the measure of a sketch is held in
//! `render/reading/tests.rs`.
//!
//! Closes #1197 — the whole transcription is in
//! `crates/app/tests/measuring_and_sectioning_an_imported_part.rs`; these are
//! the bullets of the drawing, found in review.
//! - found in review: each component of a distance is drawn dashed along its
//!   axis in that axis' colour, so that X and Y swapped is told —
//!   `each_component_of_a_distance_is_drawn_dashed_along_its_axis_in_that_axis_colour`;
//!   switched off, none is drawn —
//!   `with_the_components_switched_off_only_the_line_of_the_distance_is_drawn`
//! - found in review: the line of a distance is drawn dashed between its two
//!   nearest points in the measure's colour —
//!   `the_line_of_a_distance_is_drawn_dashed_between_its_two_points_in_the_measure_colour`
//! - found in review: the vertex, the edge or the face the hand is on is drawn
//!   in the highlight colour, a square about the vertex, the edge along its
//!   points, the face over its triangles —
//!   `what_the_hand_is_on_is_drawn_in_the_highlight_colour`

use chrono::Utc;
use glam::{DVec3, Vec3};
use larissa_part::{Files as _, InMemoryFiles, PartDocument};
use larissa_prefs::config::ViewportConfig;
use larissa_render::OrbitCamera;

use super::*;
use crate::lang::Catalogue;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::sketch::{SketchEditor, Tool};
use crate::screens::viewport::part_measure::Written;

const SCREEN: egui::Rect = egui::Rect {
    min: egui::Pos2::ZERO,
    max: egui::pos2(1280.0, 800.0),
};

/// The two ends of the distance drawn: two opposite corners of the box with a
/// hole, 40 apart along X, 30 along Y and 20 along Z.
const FROM: DVec3 = DVec3::ZERO;
const TO: DVec3 = DVec3::new(40.0, 30.0, 20.0);

/// The box with a hole FreeCAD exported, opened as an imported part.
fn the_imported_box() -> PartDocument {
    let files = InMemoryFiles::default();
    let path = std::path::Path::new("/imports/box.step");
    files
        .write(
            path,
            include_bytes!(
                "../../../../../../solid/tests/fixtures/a_box_with_a_hole_exported_by_freecad.step"
            ),
        )
        .expect("the file is laid down");
    PartDocument::imported(&files, path, Utc::now()).expect("the box's STEP opens")
}

fn a_view() -> ViewScale {
    ViewScale::of(
        &OrbitCamera::default(),
        SCREEN,
        1.0,
        &ViewportConfig::default(),
        1.0,
    )
}

/// The lines and the surfaces the measure of `document` puts in the frame,
/// « Mesurer » in hand with no sketch open, as `state` holds it.
fn drawn(state: &ViewportState, document: &mut PartDocument) -> (Vec<Vertex>, Vec<Vertex>) {
    let mut editor = SketchEditor {
        tool: Tool::Measure,
        ..SketchEditor::default()
    };
    let mut extrusion = ExtrusionState::default();
    let lang = Catalogue::french();
    let context = SketchContext {
        document,
        editor: &mut editor,
        extrusion: &mut extrusion,
        lang: &lang,
    };
    let (mut lines, mut surfaces) = (Vec::new(), Vec::new());
    push_part_measure(&mut lines, &mut surfaces, state, &context, a_view());
    (lines, surfaces)
}

/// A state writing the distance from [`FROM`] to [`TO`], its components on or
/// off.
fn writing_the_distance(components: bool) -> ViewportState {
    let mut state = ViewportState::default();
    state.config.measure_components = components;
    state.part_measure.written = Some(Written {
        text: "Distance 53.8516 mm".to_owned(),
        at: (FROM + TO) / 2.0,
        between: Some([FROM, TO]),
    });
    state
}

/// The steps of `lines` drawn in `colour`, two vertices to a step.
fn steps_in(lines: &[Vertex], colour: [f32; 4]) -> Vec<(DVec3, DVec3)> {
    let at = |vertex: &Vertex| Vec3::from(vertex.position).as_dvec3();
    lines
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| pair[0].color == colour)
        .map(|pair| (at(&pair[0]), at(&pair[1])))
        .collect()
}

/// How far the steps reach end to end, whatever the dashes broke them into.
fn reach(steps: &[(DVec3, DVec3)]) -> f64 {
    let places: Vec<DVec3> = steps.iter().flat_map(|(from, to)| [*from, *to]).collect();
    places
        .iter()
        .flat_map(|one| places.iter().map(move |other| one.distance(*other)))
        .fold(0.0, f64::max)
}

/// How long the steps are together, the gaps between dashes left out.
fn drawn_length(steps: &[(DVec3, DVec3)]) -> f64 {
    steps.iter().map(|(from, to)| from.distance(*to)).sum()
}

/// Whether the steps, several, break a side `length` long into dashes: they
/// reach most of it end to end, but leave gaps along it.
fn dashed(steps: &[(DVec3, DVec3)], length: f64) -> bool {
    steps.len() > 1
        && reach(steps) >= 0.8 * length
        && reach(steps) <= length + 1e-6
        && drawn_length(steps) < 0.95 * reach(steps)
}

#[test]
fn each_component_of_a_distance_is_drawn_dashed_along_its_axis_in_that_axis_colour() {
    let theme = Theme::default();
    let (lines, _) = drawn(&writing_the_distance(true), &mut the_imported_box());

    for (axis, colour, length) in [
        (DVec3::X, theme.axis_x, 40.0),
        (DVec3::Y, theme.axis_y, 30.0),
        (DVec3::Z, theme.axis_z, 20.0),
    ] {
        let steps = steps_in(&lines, tint(colour));
        let along = steps
            .iter()
            .all(|(from, to)| (*to - *from).cross(axis).length() <= 1e-6);
        assert!(
            along && dashed(&steps, length),
            "the side drawn in the colour of {axis} runs along it: {along}, and breaks {length} \
             into dashes: {steps:?}"
        );
    }
}

#[test]
fn with_the_components_switched_off_only_the_line_of_the_distance_is_drawn() {
    let theme = Theme::default();
    let (lines, _) = drawn(&writing_the_distance(false), &mut the_imported_box());

    let in_the_axes: usize = [theme.axis_x, theme.axis_y, theme.axis_z]
        .into_iter()
        .map(|colour| steps_in(&lines, tint(colour)).len())
        .sum();
    let line = steps_in(&lines, tint(theme.measure));
    assert!(
        in_the_axes == 0 && !line.is_empty(),
        "with the components off, {in_the_axes} steps are drawn in the axes' colours and {} in \
         the measure's",
        line.len()
    );
}

#[test]
fn the_line_of_a_distance_is_drawn_dashed_between_its_two_points_in_the_measure_colour() {
    let theme = Theme::default();
    let (lines, _) = drawn(&writing_the_distance(true), &mut the_imported_box());

    let steps = steps_in(&lines, tint(theme.measure));
    let way = (TO - FROM).normalize();
    let on_the_line = steps.iter().all(|(from, to)| {
        [from, to].into_iter().all(|place| {
            let along = (*place - FROM).dot(way);
            (*place - FROM - way * along).length() <= 1e-6
                && (-1e-6..=FROM.distance(TO) + 1e-6).contains(&along)
        })
    });
    assert!(
        on_the_line && dashed(&steps, FROM.distance(TO)),
        "the steps drawn in the measure's colour lie on the line from {FROM} to {TO}: \
         {on_the_line}, and break it into dashes: {steps:?}"
    );
}

#[test]
fn what_the_hand_is_on_is_drawn_in_the_highlight_colour() {
    let theme = Theme::default();
    let mut document = the_imported_box();
    let body = document.body().clone();
    let lit = tint_at(theme.highlight, 1.0);
    let mut state = ViewportState::default();

    let corner = (body.drawn_vertices().into_iter())
        .find(|vertex| vertex.point.distance(DVec3::new(40.0, 0.0, 20.0)) <= 1e-9)
        .expect("the box has the corner (40, 0, 20)");
    state.part_measure.lit = Some(Under::Vertex {
        name: corner.name,
        at: corner.point,
    });
    let (lines, _) = drawn(&state, &mut document);
    let square = steps_in(&lines, lit);
    let about_the_corner = square.len() == 4
        && square.iter().all(|(from, to)| {
            [from, to]
                .into_iter()
                .all(|place| place.distance(corner.point) <= a_view().world_size_of(10.0))
        });

    let edge = (body.drawn_edges().into_iter())
        .find(|edge| {
            edge.points
                .iter()
                .all(|point| point.y.abs() <= 1e-9 && (point.z - 20.0).abs() <= 1e-9)
        })
        .expect("the box has its front top edge");
    state.part_measure.lit = Some(Under::Edge(edge.name.clone()));
    let (lines, _) = drawn(&state, &mut document);
    let along = steps_in(&lines, lit);
    let along_the_edge = !along.is_empty()
        && (reach(&along) - 40.0).abs() <= 2.0
        && along.iter().all(|(from, to)| {
            [from, to]
                .into_iter()
                .all(|place| place.y.abs() <= 2.0 && (place.z - 20.0).abs() <= 2.0)
        });

    let face = (0..body.faces_end())
        .find(|&face| {
            body.plane_of(face)
                .is_some_and(|plane| plane.normal.z > 0.99)
        })
        .expect("the box has its top");
    let triangles: Vec<[DVec3; 3]> = body.triangles_of(face).collect();
    state.part_measure.lit = Some(Under::Face {
        face,
        at: DVec3::new(10.0, 5.0, 20.0),
        drawn: triangles.clone(),
    });
    let (_, surfaces) = drawn(&state, &mut document);
    let fill = tint(theme.highlight);
    let over_the_face = surfaces.len() == 3 * triangles.len()
        && !triangles.is_empty()
        && surfaces.iter().all(|vertex| vertex.color == fill)
        && surfaces
            .iter()
            .zip(triangles.iter().flatten())
            .all(|(vertex, corner)| {
                Vec3::from(vertex.position).as_dvec3().distance(*corner) <= 1e-3
            });

    assert_eq!(
        (about_the_corner, along_the_edge, over_the_face),
        (true, true, true),
        "drawn in the highlight colour (a square about the corner, the front top edge along its \
         length, the top over its triangles)"
    );
}
