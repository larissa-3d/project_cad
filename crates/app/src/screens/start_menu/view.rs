use super::StartMenuAction;
use super::state::{RecentLine, StartMenu};
use crate::lang::Catalogue;
use crate::screens::explorer::Explorer;
use crate::screens::new_card;
use crate::ui::card::card_frame;
use crate::ui::empty_state::empty_state;
use crate::ui::icon;
use crate::ui::line_button::line_button;
use crate::ui::logo::screen_title;
use crate::ui::quiet_note::quiet_note;
use crate::ui::secondary_button::secondary_button;
use crate::ui::theme::tokens::SPACING_M;
use crate::ui::thumbnail::framed_thumbnail;

/// How wide and how high a recent part's picture is drawn left of its name.
const THUMBNAIL: egui::Vec2 = egui::vec2(64.0, 48.0);

/// How many rows a recent part's detail may wrap to beside its date before the
/// date goes under it instead.
const DETAIL_ROWS_BESIDE_THE_DATE: usize = 2;

/// The room from which « Pièces récentes » stands beside « Nouveau » rather
/// than under it: two columns, each with room for
/// « Enregistrer dans » to read « Dossier des pièces » whole beside « Choisir… ».
const SIDE_BY_SIDE_FROM: f32 = 560.0;

pub fn show(
    ui: &mut egui::Ui,
    menu: &mut StartMenu,
    lines: &[RecentLine],
    explorer: &Explorer,
    lang: &Catalogue,
) -> StartMenuAction {
    let mut action = StartMenuAction::None;

    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        screen_title(ui, &lang.t("start_menu.title"));
        ui.label(lang.t("start_menu.subtitle"));
        ui.add_space(24.0);
    });

    ui.separator();

    if ui.available_width() >= SIDE_BY_SIDE_FROM {
        ui.columns(2, |columns| {
            new_part(&mut columns[0], menu, explorer, lang, &mut action);
            recents(&mut columns[1], menu, lines, lang, true, &mut action);
        });
    } else {
        egui::ScrollArea::vertical().show(ui, |ui| {
            new_part(ui, menu, explorer, lang, &mut action);
            ui.add_space(24.0);
            recents(ui, menu, lines, lang, false, &mut action);
        });
    }

    action
}

/// `add` under an id of its own, the same whichever layout holds it, so that
/// the field being typed in keeps the keyboard when the columns stack.
fn held(ui: &mut egui::Ui, block: &str, add: impl FnOnce(&mut egui::Ui)) {
    let id = egui::Id::new(("start_menu", block));
    ui.scope_builder(egui::UiBuilder::new().id(id), add);
}

/// The « Nouveau » card and the import under it, setting `action` once one
/// hands over a part to make or a file to import.
fn new_part(
    ui: &mut egui::Ui,
    menu: &mut StartMenu,
    explorer: &Explorer,
    lang: &Catalogue,
    action: &mut StartMenuAction,
) {
    held(ui, "new_part", |ui| {
        if let Some((name, folder)) = new_card::show(ui, menu.card_mut(), explorer, lang) {
            *action = StartMenuAction::CreateNew { name, folder };
        }
        ui.add_space(SPACING_M);
        if secondary_button(ui, true, &lang.t("start_menu.import_step")).clicked() {
            *action = StartMenuAction::ImportStep;
        }
    });
}

/// « Pièces récentes », how many there are, and a line for each, setting
/// `action` once one is clicked; the lines scrolled on their own where
/// `scrolls` says so.
fn recents(
    ui: &mut egui::Ui,
    menu: &StartMenu,
    lines: &[RecentLine],
    lang: &Catalogue,
    scrolls: bool,
    action: &mut StartMenuAction,
) {
    held(ui, "recents", |ui| {
        ui.horizontal(|ui| {
            ui.heading(lang.t("start_menu.recents"));
            if let Some(counted) = menu.lines_counted(lang) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    quiet_note(ui, &counted);
                });
            }
        });
        ui.add_space(8.0);
        if lines.is_empty() {
            empty_state(
                ui,
                icon::PART,
                &lang.t("start_menu.no_recents"),
                &lang.t("start_menu.no_recents_hint"),
            );
            return;
        }
        card_frame().show(ui, |ui| {
            let mut every_line = |ui: &mut egui::Ui| {
                for (rank, line) in lines.iter().enumerate() {
                    if rank > 0 {
                        ui.separator();
                    }
                    if recent_line(ui, menu, line) {
                        *action = StartMenuAction::Open(line.path.clone());
                    }
                }
            };
            if scrolls {
                egui::ScrollArea::vertical().show(ui, every_line);
            } else {
                every_line(ui);
            }
        });
    });
}

/// The part's picture, its name over where it lies and what it holds, the hour
/// it was opened and a chevron on the right — the hour under the rest when what
/// the part holds would not fit beside it. Says whether the line was clicked,
/// anywhere on it.
fn recent_line(ui: &mut egui::Ui, menu: &StartMenu, line: &RecentLine) -> bool {
    line_button(ui, &line.path, &line.name, |ui| {
        let laid = |text: &str, style: egui::TextStyle, width: f32| {
            let (font, colour) = (style.resolve(ui.style()), ui.visuals().text_color());
            ui.fonts_mut(|fonts| fonts.layout(text.to_owned(), font, colour, width))
        };
        let chevron = laid("›", egui::TextStyle::Body, f32::INFINITY).size().x;
        let date = laid(&line.opened, egui::TextStyle::Monospace, f32::INFINITY)
            .size()
            .x;
        let gap = ui.spacing().item_spacing.x;
        let column = ui.available_width() - THUMBNAIL.x - gap - chevron - gap;
        let beside = column - date - gap;
        let date_beside = beside > 0.0
            && laid(&line.detail, egui::TextStyle::Body, beside).rows.len()
                <= DETAIL_ROWS_BESIDE_THE_DATE;
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let picture = menu.picture_of(&line.path).map(crate::picture::pixels);
                framed_thumbnail(ui, "recent_thumbnail", THUMBNAIL, picture);
                ui.vertical(|ui| {
                    ui.set_max_width(if date_beside { beside } else { column });
                    ui.label(&line.name);
                    ui.weak(&line.detail);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak("›");
                    if date_beside {
                        ui.monospace(&line.opened);
                    }
                });
            });
            if !date_beside {
                ui.monospace(&line.opened);
            }
        });
    })
    .clicked()
}
