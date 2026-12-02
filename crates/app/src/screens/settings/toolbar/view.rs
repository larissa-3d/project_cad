use cao_prefs::{Command, Edge, Item, Landing, Path, Profiles, ToolbarLayout};

use crate::lang::Catalogue;
use crate::ui::text_edit::text_edit;

use super::super::choice;
use super::state::{ToolbarEditor, TreeRow};

/// What is carried while a node of the tree is dragged.
struct DraggedNode(Path);

/// What is carried while a command of the list is dragged.
struct DraggedCommand(Command);

pub(in crate::screens::settings) fn section(
    ui: &mut egui::Ui,
    profiles: &mut Profiles,
    editor: &mut ToolbarEditor,
    lang: &Catalogue,
) -> bool {
    let before = profiles.active().toolbar.clone();
    let profile = profiles.active_mut();
    let layout = &mut profile.toolbar;

    ui.horizontal_wrapped(|ui| {
        ui.label(lang.t("settings.toolbar.edge"));
        for edge in Edge::ALL {
            if ui
                .selectable_label(
                    layout.edge == edge,
                    crate::wording::toolbar::edge(lang, edge),
                )
                .clicked()
            {
                layout.edge = edge;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut layout.show_logo, lang.t("settings.toolbar.logo"));
        text_edit(
            ui,
            &mut layout.logo_text,
            140.0,
            &lang.t("settings.toolbar.logo_text"),
        );
        ui.checkbox(&mut layout.show_labels, lang.t("settings.toolbar.labels"));
    });

    ui.add_space(8.0);
    ui.label(lang.t("settings.toolbar.intro"));
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.add_enabled_ui(editor.actions_enabled(), |ui| {
            if ui.button(lang.t("settings.toolbar.move_up")).clicked() {
                editor.move_up(layout);
            }
            if ui.button(lang.t("settings.toolbar.move_down")).clicked() {
                editor.move_down(layout);
            }
            if ui
                .button(lang.t("settings.toolbar.nest"))
                .on_hover_text(lang.t("settings.toolbar.nest_hint"))
                .clicked()
            {
                editor.group(layout);
            }
            if ui.button(lang.t("settings.toolbar.unnest")).clicked() {
                editor.ungroup(layout);
            }
            if ui.button(lang.t("settings.toolbar.remove")).clicked() {
                editor.remove(layout);
            }
        });
    });

    ui.horizontal(|ui| {
        text_edit(
            ui,
            &mut editor.name,
            140.0,
            &lang.t("settings.toolbar.group_name"),
        );
        if ui.button(lang.t("settings.toolbar.add_group")).clicked() {
            editor.add_group(layout, lang);
        }
        if ui
            .button(lang.t("settings.toolbar.add_separator"))
            .clicked()
        {
            editor.add_separator(layout);
        }
        if ui.button(lang.t("settings.toolbar.rename")).clicked() {
            editor.rename(layout);
        }
        if ui.button(lang.t("settings.toolbar.reset")).clicked() {
            editor.reset(layout);
        }
    });

    if let Some(sizes) = editor.size_choice(layout, lang) {
        let mut size = sizes.current;
        if choice(ui, &mut size, &sizes.options) {
            editor.choose_size(layout, size);
        }
    }

    ui.separator();
    let rows = editor.rows(layout, &profile.shortcuts, lang);
    egui::ScrollArea::vertical()
        .max_height(220.0)
        .id_salt("toolbar_tree")
        .show(ui, |ui| {
            for row in rows {
                ui.horizontal(|ui| tree_row(ui, layout, editor, row));
            }
        });

    ui.separator();
    ui.label(lang.t("settings.toolbar.add_command"));
    text_edit(
        ui,
        &mut editor.search,
        200.0,
        &lang.t("settings.toolbar.search"),
    );
    let families = editor.outside(layout, lang);
    egui::ScrollArea::vertical()
        .max_height(160.0)
        .id_salt("command_palette")
        .show(ui, |ui| {
            for family in families {
                ui.add_space(6.0);
                ui.weak(family.heading);
                for listed in family.commands {
                    let button = ui.button(listed.name).interact(egui::Sense::drag());
                    if button.clicked() {
                        editor.add_command(layout, listed.command);
                    }
                    if button.drag_started() {
                        button.dnd_set_drag_payload(DraggedCommand(listed.command));
                    }
                }
            }
        });

    before != profiles.active().toolbar
}

/// One node of the tree: selected by a click, taken away by a drag, and
/// taking what is let go on it — into it when it is a group, before it
/// otherwise.
fn tree_row(
    ui: &mut egui::Ui,
    layout: &mut ToolbarLayout,
    editor: &mut ToolbarEditor,
    row: TreeRow,
) {
    ui.add_space(12.0 * (row.path.len() - 1) as f32);
    let picked = editor.selected() == row.path.as_slice();
    let response = ui
        .selectable_label(picked, &row.name)
        .interact(egui::Sense::drag());
    for said in [&row.kind, &row.key].into_iter().flatten() {
        ui.weak(said);
    }
    if response.clicked() {
        editor.select(row.path.clone());
    }
    if response.drag_started() {
        response.dnd_set_drag_payload(DraggedNode(row.path.clone()));
    }

    let landing = match layout.at(&row.path) {
        Some(Item::Group { .. }) => Landing::Onto(row.path),
        _ => Landing::Between(row.path),
    };
    if let Some(from) = response.dnd_release_payload::<DraggedNode>() {
        editor.drop_node(layout, &from.0, landing);
    } else if let Some(dragged) = response.dnd_release_payload::<DraggedCommand>() {
        editor.drop_command(layout, dragged.0, landing);
    }
}
