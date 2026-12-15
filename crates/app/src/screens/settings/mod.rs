mod appearance;
mod header;
mod navigation;
mod profiles;
mod shortcuts;
mod sketching;
mod toolbar;
mod viewport;

use egui::{Align, Frame, Layout, Margin, ScrollArea};
use larissa_prefs::{Command, Profiles};

use crate::lang::Catalogue;
use crate::ports::file_dialogs::FileDialogs;
use crate::ui::icon::{self, Icon};
use crate::ui::navigation_entry::navigation_entry;
use crate::ui::quiet_note::quiet_note;
use crate::ui::segmented::{self, Segment, segmented};

/// The navigation's width, its margins included: R2 of
/// `docs/redesign/preferences.md`.
pub(crate) const NAVIGATION_WIDTH: f32 = 210.0;

/// What the navigation keeps clear around its entries, and how far apart they
/// stand, as `docs/redesign/source/preferences.html` draws them.
pub(crate) const NAVIGATION_MARGIN: Margin = Margin::symmetric(10, 14);
pub(crate) const ENTRY_SPACING: f32 = 2.0;

/// What a page keeps clear of its edges, as the same mockup draws it.
pub(crate) const PAGE_MARGIN: Margin = Margin::symmetric(26, 22);

/// How tall the header stands, and what it keeps clear at its two ends, as
/// the same mockup draws it.
pub(crate) const HEADER_HEIGHT: f32 = 52.0;
pub(crate) const HEADER_MARGIN: Margin = Margin::symmetric(18, 0);

/// What the line saying how an action went keeps clear around it, under the
/// header: the header's ends, and a little room above and below.
const NOTICE_MARGIN: Margin = Margin::symmetric(18, 6);

/// Which part of the preferences is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Section {
    #[default]
    Profiles,
    Viewport,
    Sketching,
    Navigation,
    Appearance,
    Shortcuts,
    Toolbar,
}

impl Section {
    const ALL: [Self; 7] = [
        Self::Profiles,
        Self::Viewport,
        Self::Sketching,
        Self::Navigation,
        Self::Appearance,
        Self::Shortcuts,
        Self::Toolbar,
    ];

    fn label(self, lang: &Catalogue) -> String {
        lang.t(match self {
            Self::Profiles => "settings.section.profiles",
            Self::Viewport => "settings.section.viewport",
            Self::Sketching => "settings.section.sketching",
            Self::Navigation => "settings.section.navigation",
            Self::Appearance => "settings.section.appearance",
            Self::Shortcuts => "settings.section.shortcuts",
            Self::Toolbar => "settings.section.toolbar",
        })
    }

    fn icon(self) -> Icon {
        match self {
            Self::Profiles => icon::PROFILES,
            Self::Viewport => icon::VIEWPORT,
            Self::Sketching => icon::SKETCHING,
            Self::Navigation => icon::NAVIGATION,
            Self::Appearance => icon::APPEARANCE,
            Self::Shortcuts => icon::SHORTCUTS,
            Self::Toolbar => icon::TOOLBAR,
        }
    }
}

/// What the preferences screen remembers between frames: which section is open,
/// what is selected, and the text being typed. None of it is a setting, so none
/// of it is saved.
#[derive(Default)]
pub struct SettingsEditor {
    section: Section,
    /// The toolbar entry being worked on, and what is typed beside the tree.
    toolbar: toolbar::ToolbarEditor,
    /// The command waiting for a key to be pressed.
    recording: Option<Command>,
    new_profile_name: String,
    profile_path: String,
    notice: Option<String>,
}

/// Draws the preferences: the header across the top, under it how the last
/// action went, the sections listed down the left, the open one's page beside
/// them. Returns true when something
/// changed and the profiles should be written back to disk; `open` turns false
/// when the header's cross is pressed. A profile is shared through `dialogs`.
pub fn show(
    ui: &mut egui::Ui,
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
    open: &mut bool,
    dialogs: &dyn FileDialogs,
) -> bool {
    let touched = egui::Panel::top("settings_header")
        .exact_size(HEADER_HEIGHT)
        .resizable(false)
        .frame(Frame::NONE.inner_margin(HEADER_MARGIN))
        .show(ui, |ui| {
            header::header(ui, profiles, editor, lang, open, dialogs)
        })
        .inner;
    if let Some(notice) = &editor.notice {
        egui::Panel::top("settings_notice")
            .resizable(false)
            .frame(Frame::NONE.inner_margin(NOTICE_MARGIN))
            .show(ui, |ui| quiet_note(ui, notice));
    }
    egui::Panel::left("settings_navigation")
        .exact_size(NAVIGATION_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.inner_margin(NAVIGATION_MARGIN))
        .show(ui, |ui| sections(ui, editor, lang));
    let paged = egui::CentralPanel::no_frame()
        .show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    Frame::NONE
                        .inner_margin(PAGE_MARGIN)
                        .show(ui, |ui| page(ui, profiles, editor, lang))
                        .inner
                })
                .inner
        })
        .inner;
    touched || paged
}

fn sections(ui: &mut egui::Ui, editor: &mut SettingsEditor, lang: &Catalogue) {
    ui.spacing_mut().item_spacing.y = ENTRY_SPACING;
    for section in Section::ALL {
        let open = editor.section == section;
        if navigation_entry(ui, section.icon(), &section.label(lang), open).clicked() {
            editor.section = section;
            editor.notice = None;
        }
    }
}

fn page(
    ui: &mut egui::Ui,
    profiles: &mut Profiles,
    editor: &mut SettingsEditor,
    lang: &Catalogue,
) -> bool {
    match editor.section {
        Section::Profiles => profiles::section(ui, profiles, editor, lang),
        Section::Viewport => viewport::section(ui, profiles, lang),
        Section::Sketching => sketching::section(ui, profiles, lang),
        Section::Navigation => navigation::section(ui, profiles, lang),
        Section::Appearance => appearance::section(ui, profiles, lang),
        Section::Shortcuts => shortcuts::section(ui, profiles, editor, lang),
        Section::Toolbar => toolbar::section(ui, profiles, &mut editor.toolbar, lang),
    }
}

/// An exclusive choice drawn as a segmented selector: each option named as the
/// user reads it, the one equal to `current` standing out. Writes the one
/// clicked, and says whether one was.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    current: &mut T,
    options: &[(impl AsRef<str>, T)],
) -> bool {
    let segments: Vec<Segment<'_>> = options
        .iter()
        .map(|(name, _)| Segment {
            label: name.as_ref(),
            enabled: true,
            tag: None,
        })
        .collect();
    let chosen = options
        .iter()
        .position(|(_, value)| value == current)
        .unwrap_or(usize::MAX);
    let picked = segmented(ui, &segments, chosen);
    if let Some(picked) = picked {
        *current = options[picked].1;
    }
    picked.is_some()
}

/// The same choice, `label` before it on its row, the two centred on one
/// line: a plain row is laid out as tall as a button, and would hang the
/// label above the segments' middle.
fn labelled_choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    current: &mut T,
    options: &[(impl AsRef<str>, T)],
) -> bool {
    let row = egui::vec2(ui.available_width(), segmented::OUTER_HEIGHT);
    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
        ui.label(label);
        choice(ui, current, options)
    })
    .inner
}
