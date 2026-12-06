//! The title a window draws itself once it does without egui's title bar: its
//! icon beside its name, read as one text.

use egui::{AtomLayout, Response, RichText, Ui, WidgetInfo, WidgetType};

use crate::ui::icon::{Icon, IconSize};
use crate::ui::theme::tokens::{SPACING_L, TEXT_TITLE, TYPOGRAPHY_SIZES_SECTION_TITLE};

pub fn window_title(ui: &mut Ui, icon: Icon, title: &str) -> Response {
    let picture = icon.image(IconSize::Small).tint(TEXT_TITLE);
    let name = RichText::new(title)
        .size(TYPOGRAPHY_SIZES_SECTION_TITLE)
        .strong()
        .color(TEXT_TITLE);
    let response = ui.add(AtomLayout::new((picture, name)).gap(SPACING_L));
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, ui.is_enabled(), title));
    response
}
