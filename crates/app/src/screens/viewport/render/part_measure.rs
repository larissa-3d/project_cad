//! What « Mesurer » shows of an imported body, as the measure of a sketch
//! shows a drawing: what the hand is on, lit as a sketch's points, curves and
//! faces are under it, and the last measure written on a pill of the canvas's
//! own, a distance at the middle of a dashed line between its two nearest
//! points, in the measure's colour.

use glam::DVec3;
use larissa_render::Vertex;

use super::curves::push_line;
use super::edges::push_pulled;
use super::overlays::to_screen;
use super::reading::{backdrop, write};
use super::{tint, tint_at};
use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::part_measure::Under;
use crate::screens::viewport::{ViewScale, ViewportState};

/// How far a lit vertex's square reaches either side of it on screen, and how
/// thick it is drawn: a sketch's point under the hand.
const HALF_A_POINT: f64 = 4.0;
const POINT_WIDTH: f32 = 2.5;

/// Whether the measure of an imported body is the tool in hand: « Mesurer »
/// with no sketch open.
fn measuring(context: &SketchContext<'_>) -> bool {
    context.editor.tool == Tool::Measure && context.editor.active_sketch().is_none()
}

/// What the hand is on, lit, and the line of the last distance, into the
/// scene.
pub(super) fn push_part_measure(
    lines: &mut Vec<Vertex>,
    surfaces: &mut Vec<Vertex>,
    state: &ViewportState,
    context: &SketchContext<'_>,
    scale: ViewScale,
) {
    if !measuring(context) {
        return;
    }
    let theme = &state.theme;
    let lit = tint_at(theme.highlight, 1.0);
    match &state.part_measure.lit {
        Some(Under::Vertex { at, .. }) => push_square(lines, state, *at, lit, scale),
        Some(Under::Edge(name)) => {
            if let Some(points) = state.edge_points(context.document.body(), name) {
                push_pulled(lines, state, &points, lit, scale.height_px);
            }
        }
        Some(Under::Face { drawn, .. }) => {
            let fill = tint(theme.highlight);
            for corner in drawn.iter().flatten() {
                surfaces.push(Vertex::solid(corner.as_vec3(), fill));
            }
        }
        None => {}
    }
    let written = state.part_measure.written.as_ref();
    if let Some([one, other]) = written.and_then(|written| written.between) {
        let colour = tint(theme.measure);
        push_line(lines, one, other, colour, theme.sketch_width, true, scale);
    }
}

/// A vertex lit as a sketch's point is: a small square of a constant size on
/// screen, here turned to face the eye.
fn push_square(
    lines: &mut Vec<Vertex>,
    state: &ViewportState,
    at: DVec3,
    colour: [f32; 4],
    scale: ViewScale,
) {
    let half = scale.world_size_of(HALF_A_POINT);
    let (u, v) = (
        state.camera.right().as_dvec3() * half,
        state.camera.up().as_dvec3() * half,
    );
    let corners = [at - u - v, at + u - v, at + u + v, at - u + v];
    for corner in 0..4 {
        for end in [corners[corner], corners[(corner + 1) % 4]] {
            lines.push(Vertex::line(end.as_vec3(), colour, POINT_WIDTH));
        }
    }
}

/// The last measure, written on a pill where it stands.
pub(crate) fn paint_part_measure(
    ui: &egui::Ui,
    state: &ViewportState,
    rect: egui::Rect,
    context: &SketchContext<'_>,
) {
    let written = state.part_measure.written.as_ref();
    let Some(written) = written.filter(|_| measuring(context)) else {
        return;
    };
    let view_projection = state
        .camera
        .view_projection(rect.width() / rect.height().max(1.0));
    let Some(at) = to_screen(written.at, view_projection, rect) else {
        return;
    };
    let (colour, backdrop) = (state.theme.measure, backdrop(state));
    write(
        ui,
        rect,
        at,
        &written.text,
        colour,
        backdrop,
        &mut Vec::new(),
    );
}
