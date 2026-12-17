//! The palette « Mesurer » floats over a 3D body while it is in hand, drawn as
//! a tool's panel is: the reading made now, row by row — a length or a
//! distance with its reaches along X, Y and Z, or a face's area and perimeter
//! — and « Fermer », which leaves the tool. It holds a set number of rows of
//! one height, the ones a face leaves blank included, so that it keeps one
//! size whatever it shows. Open beside the section's panel, it stands at
//! `beside`, apart from where it stands alone, so that the two never cover
//! each other.

use super::overlays::tint_to_color;
use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::screens::viewport::part_measure::{Axis, PartMeasure, offered};
use crate::ui::floating_panel::tool_panel;
use crate::ui::measure_row::{Row, blank_row, measure_row};
use crate::ui::theme::tokens::{SPACING_XXL, TEXT_PRIMARY, TEXT_QUIET};

/// How many rows the palette holds whatever it shows: a headline and the three
/// reaches of a distance.
const ROWS: usize = 4;

/// Draws the palette while « Mesurer » measures the part; its « Fermer » puts
/// the tool down.
pub(crate) fn paint_measure_palette(
    ui: &egui::Ui,
    state: &mut ViewportState,
    (view, beside): (egui::Rect, Option<egui::Pos2>),
    context: &mut SketchContext<'_>,
) {
    if !offered(context.editor, context.document) {
        return;
    }
    let (id, left_at) = match beside {
        Some(at) => (egui::Id::new("measure_palette_beside"), at),
        None => (
            egui::Id::new("measure_palette"),
            view.min + egui::vec2(SPACING_XXL, SPACING_XXL),
        ),
    };
    let lang = context.lang;
    let (title, close) = (lang.t("measure.palette"), lang.t("panel.close"));
    let part = context.document.name().to_owned();
    let heading = (title.as_str(), part.as_str(), close.as_str());
    let config = &state.config;
    let rows = state
        .part_measure
        .rows(lang, config.unit, config.measure_figures);
    let theme = &state.theme;
    let measure = tint_to_color(theme.measure);
    let floated = tool_panel(ui.ctx(), id, heading, (left_at, view), |ui| {
        for row in &rows {
            let (bar, label_ink, value_ink) = match row.along {
                None => (measure, TEXT_QUIET, measure),
                Some(axis) => {
                    let ink = tint_to_color(match axis {
                        Axis::X => theme.axis_x,
                        Axis::Y => theme.axis_y,
                        Axis::Z => theme.axis_z,
                    });
                    (ink, ink, TEXT_PRIMARY)
                }
            };
            let (label, value) = (row.label.as_str(), row.value.as_str());
            let row = Row {
                label,
                value,
                bar,
                label_ink,
                value_ink,
            };
            measure_row(ui, &row);
        }
        for _ in rows.len()..ROWS {
            blank_row(ui);
        }
    });
    if floated.closed {
        context.editor.tool = Tool::None;
        context.editor.reset_pending();
        context.editor.message = None;
        state.part_measure = PartMeasure::default();
    }
}
