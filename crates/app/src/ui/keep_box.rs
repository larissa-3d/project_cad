use egui::{Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType, vec2};

use crate::ui::theme::tokens::{
    ACCENT_AMBER, BACKGROUND_ACTIVE_NEUTRAL, SPACING_S, TEXT_ON_ACCENT, TEXT_PRIMARY, TEXT_QUIET,
};

const SIDE: f32 = 14.0;
const RADIUS: f32 = 3.0;
/// The room a box takes before what it is beside.
pub const WIDTH: f32 = SIDE + SPACING_S;

/// A box to tick at the head of a line, whose `label` is told and not drawn: amber
/// once ticked. One that something else ticks does not move, and stands quieter.
pub fn keep_box(ui: &mut Ui, ticked: bool, moves: bool, label: &str) -> Response {
    let sense = match moves {
        true => Sense::click(),
        false => Sense::hover(),
    };
    let (rect, response) = ui.allocate_exact_size(vec2(SIDE, SIDE), sense);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, moves, ticked, label));
    let painter = ui.painter();
    if !ticked {
        let ink = match response.hovered() {
            true => TEXT_PRIMARY,
            false => TEXT_QUIET,
        };
        painter.rect_stroke(rect, RADIUS, Stroke::new(1.0, ink), StrokeKind::Inside);
        return response;
    }
    let (fill, ink) = match moves {
        true => (ACCENT_AMBER, TEXT_ON_ACCENT),
        false => (BACKGROUND_ACTIVE_NEUTRAL, TEXT_PRIMARY),
    };
    painter.rect_filled(rect, RADIUS, fill);
    painter.line(tick_in(rect).to_vec(), Stroke::new(1.5, ink));
    response
}

fn tick_in(rect: Rect) -> [Pos2; 3] {
    [(0.25, 0.52), (0.43, 0.70), (0.76, 0.32)]
        .map(|(across, down)| rect.lerp_inside(vec2(across, down)))
}
