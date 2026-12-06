//! An entry of a navigation down the side of a window, as the preferences list
//! their sections: its icon beside its name, lit while its page is open, with
//! an amber line down its left.

use egui::{
    Align2, CursorIcon, FontId, Rect, Response, Sense, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::ui::icon::{Icon, IconSize};
use crate::ui::theme::tokens::{
    ACCENT_AMBER, BACKGROUND_HOVER, BACKGROUND_HOVER_STRONG, RADIUS_CONTROL, TEXT_SECONDARY,
    TEXT_TITLE, TYPOGRAPHY_SIZES_BODY,
};

/// How tall an entry stands, as `docs/redesign/source/preferences.html` draws
/// it.
const HEIGHT: f32 = 34.0;

/// What the icon keeps clear of the entry's left edge and of the name: the
/// mockup's `spacing.xl`, which the tokens of the chrome do not carry.
const GAP: f32 = 10.0;

/// How wide the amber line down the open entry's left is.
const LINE: f32 = 2.0;

/// One entry, as wide as the room it is given. Hands back the click, and says
/// to whoever cannot see it whether its page is the one open.
pub fn navigation_entry(ui: &mut Ui, icon: Icon, name: &str, open: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), open, name));

    let painter = ui.painter();
    let (fill, ink) = match (open, response.hovered()) {
        (true, _) => (Some(BACKGROUND_HOVER_STRONG), TEXT_TITLE),
        (false, true) => (Some(BACKGROUND_HOVER), TEXT_TITLE),
        (false, false) => (None, TEXT_SECONDARY),
    };
    if let Some(fill) = fill {
        painter.rect_filled(rect, RADIUS_CONTROL, fill);
    }
    if open {
        // Along the straight part of the edge only: drawn into the rounded
        // corners, it would stand out past them.
        let corner = f32::from(RADIUS_CONTROL);
        let line = Rect::from_min_max(
            pos2(rect.left(), rect.top() + corner),
            pos2(rect.left() + LINE, rect.bottom() - corner),
        );
        painter.rect_filled(line, 0.0, ACCENT_AMBER);
    }

    let side = Vec2::splat(IconSize::Navigation.points());
    let at = Rect::from_min_size(
        pos2(rect.left() + GAP, rect.center().y - side.y / 2.0),
        side,
    );
    icon.image(IconSize::Navigation).tint(ink).paint_at(ui, at);
    painter.text(
        pos2(at.right() + GAP, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(TYPOGRAPHY_SIZES_BODY),
        ink,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}
