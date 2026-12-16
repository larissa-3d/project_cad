use egui::{Align, Hyperlink, Layout, Response, RichText, Ui};

use crate::ui::quiet_link::quiet_link;
use crate::ui::quiet_note::quiet_note;
use crate::ui::theme::tokens::TYPOGRAPHY_SIZES_DETAIL;

/// A quiet line telling something worth knowing and nothing urgent, then a
/// link to the page that says more, which the system's browser opens, and at
/// its far end `hide`, which asks for the line to go. Hands back that last.
pub fn notice_line(ui: &mut Ui, said: &str, (link, page): (&str, &str), hide: &str) -> Response {
    ui.horizontal(|ui| {
        // A selectable text is handed the role of a label by egui, which would
        // keep a screen reader from knowing the link for one.
        ui.style_mut().interaction.selectable_labels = false;
        quiet_note(ui, said);
        let label = RichText::new(link).size(TYPOGRAPHY_SIZES_DETAIL);
        ui.add(Hyperlink::from_label_and_url(label, page));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            quiet_link(ui, hide)
        })
        .inner
    })
    .inner
}
