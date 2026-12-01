//! A switch, C7 of `docs/redesign/components.md`: a round knob on a track, to
//! the left on the neutral fill while off and to the right on the amber while
//! on, its label beside it.

use egui::{
    CursorIcon, FontId, Rect, Response, Sense, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::ui::theme::tokens::{
    ACCENT_AMBER, BACKGROUND_ACTIVE_NEUTRAL, RADIUS_PILL, TEXT_BUTTON, TEXT_ON_ACCENT,
    TEXT_SUBDUED, TYPOGRAPHY_SIZES_BODY,
};

const TRACK: Vec2 = vec2(30.0, 18.0);

const KNOB_RADIUS: f32 = 6.0;

/// What the knob keeps clear of the track's ends, as
/// `docs/redesign/source/preferences.html` draws it.
const KNOB_INSET: f32 = 3.0;

/// What the label keeps clear of the track: the mockup's gap, `spacing.xl`,
/// which the tokens of the chrome do not carry.
const LABEL_GAP: f32 = 10.0;

/// The switch and its label, as `ui.checkbox` takes them: a click anywhere on
/// either turns `on` over and says it changed.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let font = FontId::proportional(TYPOGRAPHY_SIZES_BODY);
    let name = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, TEXT_BUTTON);
    let size = vec2(
        TRACK.x + LABEL_GAP + name.size().x,
        TRACK.y.max(name.size().y),
    );
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, label));

    let track = Rect::from_min_size(pos2(rect.left(), rect.center().y - TRACK.y / 2.0), TRACK);
    let reach = KNOB_INSET + KNOB_RADIUS;
    let (fill, knob, knob_x) = match *on {
        true => (ACCENT_AMBER, TEXT_ON_ACCENT, track.right() - reach),
        false => (
            BACKGROUND_ACTIVE_NEUTRAL,
            TEXT_SUBDUED,
            track.left() + reach,
        ),
    };
    let painter = ui.painter();
    painter.rect_filled(track, RADIUS_PILL, fill);
    painter.circle_filled(pos2(knob_x, track.center().y), KNOB_RADIUS, knob);
    let name_at = pos2(
        track.right() + LABEL_GAP,
        rect.center().y - name.size().y / 2.0,
    );
    painter.galley(name_at, name, TEXT_BUTTON);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests;
