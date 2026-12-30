use larissa_prefs::Theme;

use crate::lang::Catalogue;
use crate::screens::theme_colours::worn;
use crate::ui::alert_line::alert_line;
use crate::ui::alerts_button::alerts_button;
use crate::ui::icon;
use crate::ui::panel_toggle::panel_button;
use crate::ui::pill::{MESSAGE_HEIGHT, Tone, message_pill, name_within, pill, pill_within};
use crate::ui::secondary_button::{secondary_button, secondary_button_width};
use crate::ui::sheet::sheet_under;

use super::Asked;
use super::state::{Alert, AlertButton, MakeEditable, Said, TitleBar};
use crate::screens::part_tree::TreeAction;

/// How wide P2 of `docs/redesign/part-screen.md` draws the list of alerts, in
/// points, which the tokens do not carry.
const LIST_WIDTH: f32 = 340.0;

/// What a long name and a long notice leave of the bar, in points, to the
/// message and to the count of alerts.
const LEFT_TO_THE_MESSAGE: f32 = 240.0;

/// Draws the title bar along the top of the screen, and says what was asked on
/// it. The message stands in the middle of the window rather than of what the
/// breadcrumb leaves, so it does not move as the part's name grows; the count of
/// alerts at its right end, which the message never covers, and their list under
/// it while `list_open` says so. A file's name may be of any length: what names
/// it is cut short before it pushes the rest out of the window.
pub fn show(
    ui: &mut egui::Ui,
    bar: &TitleBar<'_>,
    list_open: &mut bool,
    (theme, lang): (&Theme, &Catalogue),
) -> Asked {
    let middle = ui.ctx().content_rect().center().x;
    let label = lang.t("making_editable.button");
    let (home, make_editable, count) = egui::Panel::top("part_title_bar")
        .show(ui, |ui| {
            let row = egui::vec2(ui.available_width(), MESSAGE_HEIGHT);
            let centred = egui::Layout::left_to_right(egui::Align::Center);
            ui.allocate_ui_with_layout(row, centred, |ui| {
                let home = panel_button(ui, false, icon::HOME, lang.t("app.home")).clicked();
                ui.weak("/");
                let button = match &bar.make_editable {
                    Some(_) => secondary_button_width(ui.ctx(), ui.style(), &label),
                    None => 0.0,
                };
                let spare = |ui: &egui::Ui| ui.available_width() - button - LEFT_TO_THE_MESSAGE;
                let widest_name = match &bar.notice {
                    Some(_) => spare(ui) / 3.0,
                    None => spare(ui),
                };
                name_within(ui, bar.name, widest_name)
                    .on_hover_text(bar.path.display().to_string());
                ui.weak("/");
                pill(ui, &bar.view);
                if let Some(notice) = &bar.notice {
                    pill_within(ui, notice, spare(ui));
                }
                let make_editable = (bar.make_editable.as_ref())
                    .is_some_and(|offer| make_editable_pressed(ui, offer, &label));
                let from_the_right = egui::Layout::right_to_left(egui::Align::Center);
                ui.with_layout(from_the_right, |ui| {
                    let count = bar
                        .alerts_button
                        .as_ref()
                        .map(|count| alerts_button(ui, &count.text, worn(theme, count.level)));
                    ui.with_layout(centred, |ui| {
                        if let Some(said) = bar.said {
                            let (text, tone) = match said {
                                Said::Message(message) => (message, Tone::Said),
                                Said::Error(error) => (error, Tone::Failed),
                            };
                            message_pill(ui, middle, text, tone);
                        }
                    });
                    (home, make_editable, count)
                })
                .inner
            })
            .inner
        })
        .inner;
    let of_the_tree = match count {
        Some(count) => list(ui.ctx(), &bar.alerts, (&count, list_open), (theme, lang)),
        None => {
            *list_open = false;
            TreeAction::None
        }
    };
    Asked {
        home,
        make_editable,
        of_the_tree,
    }
}

fn make_editable_pressed(ui: &mut egui::Ui, offer: &MakeEditable, label: &str) -> bool {
    secondary_button(ui, offer.enabled, label)
        .on_hover_text(&offer.on_hover)
        .on_disabled_hover_text(&offer.on_hover)
        .clicked()
}

/// The list of the part's alerts, hung under their count, and what the button
/// pressed under one of them asks.
fn list(
    ctx: &egui::Context,
    alerts: &[Alert],
    (count, open): (&egui::Response, &mut bool),
    (theme, lang): (&Theme, &Catalogue),
) -> TreeAction {
    let (heading, close) = (lang.t("alerts.heading"), lang.t("alerts.close"));
    let actions = (lang.t("alerts.show"), lang.t("alerts.modify"));
    let id = egui::Id::new("part_alerts");
    let sheet = (count, &mut *open);
    let pressed = sheet_under(ctx, id, sheet, (LIST_WIDTH, &heading, &close), |ui| {
        let mut pressed = None;
        for alert in alerts {
            // Keyed by what it is about, so that a row keeps its own buttons as
            // the list follows the part and the rows above it come and go.
            ui.push_id(alert.about, |ui| {
                let said = (alert.title.as_str(), alert.sentence.as_str());
                let (_, ink) = worn(theme, alert.level);
                let buttons = [AlertButton::Show, AlertButton::Modify];
                let actions = [actions.0.as_str(), actions.1.as_str()];
                let offered = [0, 1].map(|at| alert.offers(buttons[at]).then_some(actions[at]));
                let responses = alert_line(ui, (alert.level, ink), said, offered);
                for (response, button) in responses.into_iter().zip(buttons) {
                    if response.is_some_and(|response| response.clicked()) {
                        pressed = Some((alert, button));
                    }
                }
            });
        }
        pressed
    });
    let Some((alert, button)) = pressed.flatten() else {
        return TreeAction::None;
    };
    if button.closes_the_list() {
        *open = false;
    }
    alert.asks(button)
}
