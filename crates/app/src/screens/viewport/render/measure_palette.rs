//! The palette « Mesurer » floats over an imported body while it is in hand,
//! drawn as a tool's panel is: the switch of a distance's components, every
//! reading made since the tool was taken, in order, and « Fermer », which
//! leaves the tool. Open beside the section's panel, it stands at `beside`,
//! apart from where it stands alone, so that the two never cover each other.

use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::screens::viewport::part_measure::{PartMeasure, offered};
use crate::ui::floating_panel::tool_panel;
use crate::ui::switch::switch;
use crate::ui::theme::tokens::SPACING_XXL;

/// How high the list of readings grows before it scrolls, the latest at its
/// foot: however many readings it holds, the palette stays within the view,
/// its switch above them in reach.
const LISTED_HEIGHT: f32 = 240.0;

/// Draws the palette while « Mesurer » measures the part, and empties its list
/// while it does not; hands back the components' switch when it was turned.
pub(crate) fn paint_measure_palette(
    ui: &egui::Ui,
    state: &mut ViewportState,
    (view, beside): (egui::Rect, Option<egui::Pos2>),
    context: &mut SketchContext<'_>,
) -> Option<bool> {
    if !offered(context.editor, context.document) {
        state.part_measure.listed.clear();
        return None;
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
    let mut components = state.config.measure_components;
    let listed = &state.part_measure.listed;
    let floated = tool_panel(ui.ctx(), id, heading, (left_at, view), |ui| {
        let switched = switch(ui, &mut components, &lang.t("measure.components")).changed();
        egui::ScrollArea::vertical()
            .id_salt("measure_palette_listed")
            .max_height(LISTED_HEIGHT)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for read in listed {
                    ui.label(read);
                }
            });
        switched
    });
    if floated.closed {
        context.editor.tool = Tool::None;
        context.editor.reset_pending();
        context.editor.message = None;
        state.part_measure = PartMeasure::default();
        return None;
    }
    floated.inner.then(|| {
        state.config.measure_components = components;
        components
    })
}
