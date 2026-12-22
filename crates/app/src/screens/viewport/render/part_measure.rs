//! What « Mesurer » shows of a 3D body, as the measure of a sketch
//! shows a drawing: what the hand is on, lit as a sketch's points, curves and
//! faces are under it, and the last measure written on a pill of the canvas's
//! own, a distance at the middle of a dashed line between its two nearest
//! points, in the measure's colour, and, unless they are switched off, its
//! components along X, Y and Z, each on a dashed side in its axis' colour, as
//! a sketch's measure writes how far across and up a run reaches.

use glam::DVec3;
use larissa_prefs::theme::{Rgba, Theme};
use larissa_render::Vertex;

use super::curves::push_line;
use super::edges::push_pulled;
use super::overlays::to_screen;
use super::reading::{backdrop, beside, write};
use super::{tint, tint_at};
use crate::screens::SketchContext;
use crate::screens::viewport::part_measure::{Axis, Component, Under, Written, measured, offered};
use crate::screens::viewport::{ViewScale, ViewportState};

/// How far a lit vertex's square reaches either side of it on screen, and how
/// thick it is drawn: a sketch's point under the hand.
const HALF_A_POINT: f64 = 4.0;
const POINT_WIDTH: f32 = 2.5;

/// Whether the measure of an imported body is the tool in hand.
fn measuring(context: &SketchContext<'_>) -> bool {
    offered(context.editor, context.document)
}

/// The colour the axis a component runs along is drawn in on the canvas.
fn colour_of(theme: &Theme, axis: Axis) -> Rgba {
    match axis {
        Axis::X => theme.axis_x,
        Axis::Y => theme.axis_y,
        Axis::Z => theme.axis_z,
    }
}

/// The components of the last measure, when it is a distance and they are
/// written.
fn components(state: &ViewportState) -> Vec<Component> {
    let config = &state.config;
    let written = state.part_measure.written.as_ref();
    written
        .filter(|_| config.measure_components)
        .map_or_else(Vec::new, |written| {
            written.components(config.unit, config.measure_figures)
        })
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
            let shown = state.part_shown(context.document);
            let body = state
                .part_measure
                .lit_body(measured(shown.as_deref(), context.document));
            if let Some(points) = body.and_then(|body| state.edge_points(body, name)) {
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
    let sides = written.filter(|_| state.config.measure_components);
    for (axis, _, [start, end]) in sides.map(Written::sides).unwrap_or_default() {
        let colour = tint(colour_of(theme, axis));
        push_line(lines, start, end, colour, theme.sketch_width, true, scale);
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
    let (theme, backdrop) = (&state.theme, backdrop(state));
    let mut taken = Vec::new();
    write(
        ui,
        rect,
        at,
        &written.text,
        theme.measure,
        backdrop,
        &mut taken,
    );
    for component in components(state) {
        let [start, end] = component
            .side
            .map(|end| to_screen(end, view_projection, rect));
        let (Some(start), Some(end)) = (start, end) else {
            continue;
        };
        let colour = colour_of(theme, component.axis);
        write(
            ui,
            rect,
            beside(start, end),
            &component.text,
            colour,
            backdrop,
            &mut taken,
        );
    }
}

#[cfg(test)]
mod tests;
