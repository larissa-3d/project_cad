use egui::{Align, Id, Layout, Rect, ScrollArea, Sense, Ui};
use larissa_prefs::{Edge, Landing, Profiles, ToolbarLayout};

use crate::lang::Catalogue;
use crate::screens::ribbon::icons;
use crate::ui::dropping::{insertion_line, outline};
use crate::ui::icon::IconSize;
use crate::ui::quiet_note::quiet_note;
use crate::ui::secondary_button::secondary_button;
use crate::ui::switch::switch;
use crate::ui::text_edit::text_edit;
use crate::ui::theme::tokens::{ACCENT_AMBER_TEXT, TEXT_PRIMARY};
use crate::ui::tree_row::{self, tree_row};
use crate::wording;

use super::super::{choice, labelled_choice};
use super::state::{Carried, Listed, ToolbarEditor, TreeRow, accepts};

/// How tall the tree and the list stand at the most before they scroll.
const PANE_HEIGHT: f32 = 380.0;

/// How wide the fields for a name stand.
const NAME_WIDTH: f32 = 140.0;

/// What stands between two blocks of the page.
const BLOCK_SPACING: f32 = 12.0;

/// What an action on the selection does to the bar.
type Action = fn(&mut ToolbarEditor, &mut ToolbarLayout);

/// The actions on the selection, each under the key of its name.
const ACTIONS: [(&str, Action); 7] = [
    ("settings.toolbar.nest", ToolbarEditor::group),
    ("settings.toolbar.unnest", ToolbarEditor::ungroup),
    ("settings.toolbar.move_up", ToolbarEditor::move_up),
    ("settings.toolbar.move_down", ToolbarEditor::move_down),
    ("settings.toolbar.rename", ToolbarEditor::rename),
    (
        "settings.toolbar.add_separator",
        ToolbarEditor::add_separator,
    ),
    ("settings.toolbar.remove", ToolbarEditor::remove),
];

pub(in crate::screens::settings) fn section(
    ui: &mut Ui,
    profiles: &mut Profiles,
    editor: &mut ToolbarEditor,
    lang: &Catalogue,
) -> bool {
    let before = profiles.active().toolbar.clone();
    let profile = profiles.active_mut();
    let layout = &mut profile.toolbar;

    let edges: Vec<(String, Edge)> = Edge::ALL
        .into_iter()
        .map(|edge| (wording::toolbar::edge(lang, edge), edge))
        .collect();
    labelled_choice(
        ui,
        &lang.t("settings.toolbar.edge"),
        &mut layout.edge,
        &edges,
    );
    ui.horizontal(|ui| {
        switch(ui, &mut layout.show_logo, &lang.t("settings.toolbar.logo"));
        text_edit(
            ui,
            &mut layout.logo_text,
            NAME_WIDTH,
            &lang.t("settings.toolbar.logo_text"),
        );
    });
    switch(
        ui,
        &mut layout.show_labels,
        &lang.t("settings.toolbar.labels"),
    );
    ui.add_space(BLOCK_SPACING);

    let rows = editor.rows(layout, &profile.shortcuts, lang);
    ui.columns(2, |columns| {
        the_bar(&mut columns[0], layout, editor, rows, lang);
        outside_the_bar(&mut columns[1], layout, editor, lang);
    });

    ui.add_space(BLOCK_SPACING);
    if secondary_button(ui, true, &lang.t("settings.toolbar.reset")).clicked() {
        editor.reset(layout);
    }

    before != profiles.active().toolbar
}

/// The tree of the bar, under the actions on what is selected in it.
fn the_bar(
    ui: &mut Ui,
    layout: &mut ToolbarLayout,
    editor: &mut ToolbarEditor,
    rows: Vec<TreeRow>,
    lang: &Catalogue,
) {
    ui.heading(lang.t("settings.toolbar.content"));
    ui.horizontal_wrapped(|ui| {
        let enabled = editor.actions_enabled();
        for (key, act) in ACTIONS {
            if secondary_button(ui, enabled, &lang.t(key)).clicked() {
                act(editor, layout);
            }
        }
    });
    ui.horizontal(|ui| {
        text_edit(
            ui,
            &mut editor.name,
            NAME_WIDTH,
            &lang.t("settings.toolbar.group_name"),
        );
        if secondary_button(ui, true, &lang.t("settings.toolbar.add_group")).clicked() {
            editor.add_group(layout, lang);
        }
    });

    ScrollArea::vertical()
        .id_salt("toolbar_tree")
        .max_height(PANE_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for row in rows {
                node(ui, layout, editor, row);
            }
        });

    // Under the tree, so that selecting a group moves none of its rows.
    if let Some(sizes) = editor.size_choice(layout, lang) {
        let mut size = sizes.current;
        if choice(ui, &mut size, &sizes.options) {
            editor.choose_size(layout, size);
        }
    }
}

/// One node of the tree: selected by a click, taken away by a drag, and
/// taking what is let go on it.
fn node(ui: &mut Ui, layout: &mut ToolbarLayout, editor: &mut ToolbarEditor, row: TreeRow) {
    let selected = editor.selected() == row.path.as_slice();
    let ink = if selected {
        ACCENT_AMBER_TEXT
    } else {
        TEXT_PRIMARY
    };
    let drawn = tree_row(
        ui,
        tree_row::TreeRow {
            name: &row.name,
            depth: row.path.len().saturating_sub(1),
            selected,
            value: row.kind.as_deref().or(row.key.as_deref()),
            icon: row.command.map(|command| (icons::of(command), ink)),
            icon_size: Some(IconSize::Row),
            ..Default::default()
        },
    );
    // The type and the key are part of the row to the hand: pressed, they
    // take the node rather than move the window the page stands in.
    let named = drawn.row.rect;
    let beside = Rect::from_x_y_ranges(named.right()..=ui.max_rect().right(), named.y_range());
    let response = drawn.row.interact(Sense::drag()).union(ui.interact(
        beside,
        drawn.row.id.with("beside"),
        Sense::click_and_drag(),
    ));
    if response.clicked() {
        editor.select(row.path.clone());
    }
    if response.drag_started() {
        response.dnd_set_drag_payload(Carried::Node(row.path.clone()));
    }

    let (Some(carried), Some(pointer)) = (
        response.dnd_hover_payload::<Carried>(),
        ui.ctx().pointer_latest_pos(),
    ) else {
        return;
    };
    let rect = response.rect;
    let at = row.landing(rect.top(), rect.bottom(), pointer.y);
    if !accepts(layout, &carried, &at) {
        return;
    }
    match &at {
        Landing::Onto(_) => outline(ui, rect),
        Landing::Between(path) if *path == row.path => {
            insertion_line(ui, rect.x_range(), rect.top())
        }
        Landing::Between(_) => insertion_line(ui, rect.x_range(), rect.bottom()),
    }
    if response.dnd_release_payload::<Carried>().is_some() {
        match carried.as_ref() {
            Carried::Node(from) => editor.drop_node(layout, from, at),
            Carried::Command(command) => editor.drop_command(layout, *command, at),
        }
    }
}

/// The commands the bar does not hold, narrowed by the search, each to be
/// added or dragged into the tree.
fn outside_the_bar(
    ui: &mut Ui,
    layout: &mut ToolbarLayout,
    editor: &mut ToolbarEditor,
    lang: &Catalogue,
) {
    ui.heading(lang.t("settings.toolbar.outside"));
    let width = ui.available_width();
    text_edit(
        ui,
        &mut editor.search,
        width,
        &lang.t("settings.toolbar.search"),
    );
    let families = editor.outside(layout, lang);
    ScrollArea::vertical()
        .id_salt("toolbar_outside")
        .max_height(PANE_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for family in families {
                ui.weak(family.heading);
                for listed in family.commands {
                    entry(ui, layout, editor, listed, lang);
                }
            }
        });
    quiet_note(ui, &lang.t("settings.toolbar.drag_hint"));
}

/// A command of the list: its name, taken away by a drag, and its « Ajouter »
/// on the right.
fn entry(
    ui: &mut Ui,
    layout: &mut ToolbarLayout,
    editor: &mut ToolbarEditor,
    listed: Listed,
    lang: &Catalogue,
) {
    ui.horizontal(|ui| {
        let id = Id::new(("toolbar_outside", listed.command));
        ui.dnd_drag_source(id, Carried::Command(listed.command), |ui| {
            ui.label(&listed.name)
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if secondary_button(ui, true, &lang.t("settings.toolbar.add")).clicked() {
                editor.add_command(layout, listed.command);
            }
        });
    });
}
