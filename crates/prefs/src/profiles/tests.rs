//! What prefs · profiles.rs is held to.
//!
//! Closes #724.
//! - the « Par défaut » profile takes the redesign's viewport colours as
//!   defaults; a profile Tom saved keeps its own —
//!   `a_profile_saved_with_viewport_colours_of_its_own_reads_back_with_them`;
//!   the new defaults themselves are held in `crates/prefs/src/theme/tests.rs`
//!
//! Closes #742 — the whole transcription is in
//! `crates/app/src/screens/viewport/render/drawing/tests.rs`; this bullet is
//! the settings' share.
//! - found in review: a « Par défaut » profile already on disk kept the yellow
//!   and the green, so the new colours never showed; as decided, settings
//!   saved before are overwritten, never migrated — a settings file of the
//!   version before opens on the defaults, the redesign's colours with them —
//!   `a_default_profile_saved_with_the_old_sketch_colours_takes_the_new_ones_at_load`
//!
//! Closes #794.
//! - What the user removes stays removed: a shortcut unbound with « Retirer »,
//!   a button removed from the toolbar. Restarting the application leaves the
//!   profile exactly as it was saved —
//!   `a_shortcut_the_user_unbound_stays_unbound_across_a_save_and_a_load`,
//!   `a_button_the_user_removed_stays_removed_across_a_save_and_a_load`
//! - A saved profile is taken as it is. Nothing is added to it at load: a
//!   command added in a later version does not appear by itself in a saved
//!   toolbar or a saved set of shortcuts —
//!   `a_saved_profile_missing_commands_reads_back_exactly_as_it_was_written`
//! - A fresh installation, with no profile saved, still starts on the full
//!   default toolbar and shortcuts —
//!   `settings_nobody_has_written_yet_open_on_the_defaults`, whose
//!   `Profiles::default()` holds `Settings::default()`, built on
//!   `ToolbarLayout::default()` and `Shortcuts::default()`
//! - Changing a shortcut's key, moving, grouping or renaming in the toolbar:
//!   all kept across a restart, as today —
//!   `a_shortcut_moved_to_another_key_and_a_rearranged_toolbar_read_back_as_left`
//! - « ↺ Barre par défaut » and « ↺ Raccourcis par défaut » bring back every
//!   default command and key — no test: the buttons, in
//!   `crates/app/src/screens/settings/`, assign `Default::default()` and are
//!   not touched; what that default holds is the fresh-installation bullet above
//! - `no_two_commands_answer_to_the_same_chord_on_a_fresh_installation` stays —
//!   no test: it stays where it is, in `crates/prefs/src/shortcuts/tests.rs`
//! - The tests pinning the adoption go — no test: they are removed, and the
//!   tests of the first two bullets say the opposite
//!
//! Closes #1146 — the whole transcription is in
//! `crates/app/tests/the_application_s_name.rs`; these bullets are the
//! settings' share.
//! - found in review: a logo saved reading « CAO », the old default, reads
//!   « Larissa 3D » at load, in every profile —
//!   `a_logo_saved_reading_cao_reads_larissa_3d_at_load`
//! - found in review: a logo text of the user's own stays as it was written —
//!   `a_logo_text_of_the_user_s_own_reads_back_as_written`
//!
//! Closes #747 — the whole transcription is in
//! `crates/app/tests/the_toolbar_editor.rs`; this bullet is the profile's.
//! - The saved profile reads and writes the edited layout; an older profile is
//!   overwritten or ignored, no migration — every field the toolbar editor
//!   writes, read back as it was left —
//!   `a_toolbar_edited_in_every_field_the_editor_writes_reads_back_as_left`,
//!   which passes before the editor is redrawn, as a thing that must not break
//!   should; no migration is written, and
//!   `a_default_profile_saved_with_the_old_ribbon_takes_the_new_one_at_load`
//!   stands for a settings file of another version
//!
//! Closes #1187 — the whole transcription is in
//! `crates/app/tests/the_newer_version_notice.rs`; these bullets are the
//! installation's share.
//! - decided with the human: the check for a newer version is the
//!   installation's, beside the profiles and in none of them, on by default,
//!   and on for a `settings.json` written before it existed —
//!   `checking_for_a_newer_version_is_on_by_default`; switched off, it is
//!   written down and read back so —
//!   `the_check_switched_off_is_kept_in_the_installation_s_settings`
//! - decided with the human: switched off, it stays off when another profile
//!   is put in use — `the_check_switched_off_stays_off_when_another_profile_is_put_in_use`
//! - when the profile in use is reset —
//!   `the_check_switched_off_stays_off_when_the_profile_in_use_is_reset`
//! - and when a profile is added and put in use, one exported while the
//!   switch was among a profile's settings, the switch on, included —
//!   `the_check_switched_off_stays_off_when_a_profile_is_added_and_put_in_use`

use std::path::Path;

use super::*;
use crate::adapters::InMemoryFiles;
use crate::command::Command;
use crate::shortcuts::{Chord, Key, Shortcuts};
use crate::theme::{Background, Rgba, Stop};
use crate::toolbar::{Edge, GroupSize, Item, ToolbarLayout};

/// Where the platform says things go. A test never asks the machine it runs
/// on, so nothing it writes can land in a developer's own configuration.
fn at() -> Locations {
    Locations {
        config: "/config".into(),
        data: "/data".into(),
        documents: None,
    }
}

fn holds(items: &[Item], command: Command) -> bool {
    items.iter().any(|item| match item {
        Item::Command(held) => *held == command,
        Item::Group { items, .. } => holds(items, command),
        Item::Separator => false,
    })
}

fn changed() -> Settings {
    let mut settings = Settings::default();
    settings.theme.solid = Rgba::opaque(1.0, 0.0, 0.0);
    settings.viewport.cube_size = 42.0;
    settings
}

#[test]
fn the_profile_that_always_exists_is_named_by_a_key() {
    assert_eq!(DEFAULT_PROFILE, "default");
    assert!(
        DEFAULT_PROFILE.is_ascii(),
        "a key the interface says in its own words holds no accent",
    );
}

#[test]
fn the_default_profile_is_always_there() {
    let profiles = Profiles::default();
    assert_eq!(profiles.active_name(), DEFAULT_PROFILE);
    assert_eq!(profiles.names().count(), 1);
}

#[test]
fn a_new_profile_becomes_the_active_one() {
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));
    assert_eq!(profiles.active_name(), "Workshop");
    assert_eq!(profiles.active().viewport.cube_size, 42.0);

    assert!(profiles.switch_to(DEFAULT_PROFILE));
    assert_eq!(profiles.active().viewport.cube_size, 96.0);
}

/// Two profiles of the same name would be indistinguishable in the list.
#[test]
fn a_taken_name_is_made_free() {
    let mut profiles = Profiles::default();
    let name = profiles.add(Profile::new(DEFAULT_PROFILE, Settings::default()));
    assert_eq!(name, "default 2");
    assert_eq!(profiles.names().count(), 2);
}

#[test]
fn resetting_only_touches_the_profile_in_use() {
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));
    profiles.reset_active();

    assert_eq!(profiles.active(), &Settings::default());
    assert!(profiles.switch_to("Workshop"));
}

#[test]
fn the_default_profile_cannot_be_removed() {
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));

    assert!(!profiles.remove(DEFAULT_PROFILE));
    assert!(profiles.remove("Workshop"));
    assert_eq!(profiles.active_name(), DEFAULT_PROFILE);
    assert!(!profiles.remove(DEFAULT_PROFILE), "only one is left");
}

#[test]
fn the_profiles_are_written_where_the_platform_says_and_read_back_from_there() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));

    profiles
        .save(&files, &at)
        .expect("the settings are written");

    assert!(
        files.exists(Path::new("/config/settings.json")),
        "the platform decides where, not the library",
    );
    assert_eq!(Profiles::load(&files, &at).active_name(), "Workshop");
}

#[test]
fn settings_nobody_has_written_yet_open_on_the_defaults() {
    assert_eq!(
        Profiles::load(&InMemoryFiles::default(), &at()),
        Profiles::default(),
    );
}

#[test]
fn settings_nobody_can_read_open_on_the_defaults_rather_than_barring_the_way_in() {
    let at = at();
    let files = InMemoryFiles::default();
    files
        .write(Path::new("/config/settings.json"), b"{ half a file")
        .expect("writes");

    assert_eq!(Profiles::load(&files, &at), Profiles::default());
}

#[test]
fn settings_written_by_another_version_open_on_the_defaults() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));
    profiles.version = SETTINGS_VERSION - 1;
    profiles
        .save(&files, &at)
        .expect("the settings are written");

    assert_eq!(Profiles::load(&files, &at), Profiles::default());
}

/// The last version a settings file was written at with the ribbon #732
/// regrouped: a figure of the past, which later versions leave where it is.
const LAST_VERSION_OF_THE_OLD_RIBBON: u32 = 3;

#[test]
fn a_default_profile_saved_with_the_old_ribbon_takes_the_new_one_at_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.active_mut().toolbar.items = vec![Item::group(
        "sketch",
        vec![
            Item::Command(Command::NewSketch),
            Item::Command(Command::Reframe),
            Item::Command(Command::FinishSketch),
        ],
    )];
    profiles.version = LAST_VERSION_OF_THE_OLD_RIBBON;
    profiles
        .save(&files, &at)
        .expect("the settings are written");

    let read = Profiles::load(&files, &at);

    assert_eq!(read.active_name(), DEFAULT_PROFILE);
    assert_eq!(
        read.active().toolbar,
        ToolbarLayout::default(),
        "a profile saved before the ribbon was regrouped keeps the old ribbon",
    );
}

/// The last version a settings file was written at with the sketch drawn in
/// yellow and green, before #742 gave the « Par défaut » profile the
/// redesign's colours: a figure of the past, which later versions leave where
/// it is.
const LAST_VERSION_OF_THE_OLD_SKETCH_COLOURS: u32 = 4;

#[test]
fn a_default_profile_saved_with_the_old_sketch_colours_takes_the_new_ones_at_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    let theme = &mut profiles.active_mut().theme;
    theme.sketch_free = Rgba::opaque(0.98, 0.85, 0.35);
    theme.sketch_settled = Rgba::opaque(0.45, 0.85, 0.55);
    theme.dimension = Rgba::new(0.98, 0.85, 0.35, 0.9);
    profiles.version = LAST_VERSION_OF_THE_OLD_SKETCH_COLOURS;
    profiles
        .save(&files, &at)
        .expect("the settings are written");

    let read = Profiles::load(&files, &at);

    assert_eq!(read.active_name(), DEFAULT_PROFILE);
    assert_eq!(
        read.active().theme,
        Settings::default().theme,
        "the default profile saved before the redesign's colours keeps the yellow and the \
         green: settings of that version are overwritten, never migrated",
    );
}

#[test]
fn a_profile_the_user_created_keeps_its_own_toolbar_across_a_save_and_a_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut settings = Settings::default();
    settings.toolbar.items = vec![Item::group(
        "sketch",
        vec![Item::Command(Command::ToolLine)],
    )];
    let own = settings.toolbar.clone();
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", settings));

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert_eq!(read.active_name(), "Workshop");
    assert_eq!(read.active().toolbar, own);
    assert_ne!(
        read.active().toolbar,
        ToolbarLayout::default(),
        "the profile the user made was given the default ribbon",
    );
}

#[test]
fn settings_holding_no_profile_at_all_open_on_the_defaults() {
    let at = at();
    let files = InMemoryFiles::default();
    files
        .write(
            Path::new("/config/settings.json"),
            format!(r#"{{"version":{SETTINGS_VERSION},"active":"default","profiles":[]}}"#)
                .as_bytes(),
        )
        .expect("writes");

    assert_eq!(Profiles::load(&files, &at), Profiles::default());
}

/// The redesign gave the « Par défaut » profile new viewport colours; a profile
/// someone saved with colours of their own opens on those, not on the new
/// defaults.
#[test]
fn a_profile_saved_with_viewport_colours_of_its_own_reads_back_with_them() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut settings = Settings::default();
    settings.theme.background = Background::Solid(Rgba::opaque(0.30, 0.20, 0.10));
    settings.theme.sketch_background = Background::Linear {
        angle_degrees: 30.0,
        stops: vec![
            Stop::new(0.0, Rgba::opaque(0.10, 0.20, 0.30)),
            Stop::new(1.0, Rgba::opaque(0.40, 0.50, 0.60)),
        ],
    };
    settings.theme.grid_minor = Rgba::new(0.70, 0.60, 0.50, 0.40);
    settings.theme.grid_major = Rgba::new(0.20, 0.30, 0.40, 0.90);
    settings.theme.axis_x = Rgba::opaque(0.11, 0.22, 0.33);
    settings.theme.axis_y = Rgba::opaque(0.44, 0.55, 0.66);
    settings.theme.axis_z = Rgba::opaque(0.77, 0.88, 0.99);
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Atelier", settings.clone()));

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert_eq!(read.active_name(), "Atelier");
    assert_eq!(
        read.active().theme,
        settings.theme,
        "the profile opens on other viewport colours than the ones it was saved with",
    );
}

#[test]
fn a_shortcut_the_user_unbound_stays_unbound_across_a_save_and_a_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles
        .active_mut()
        .shortcuts
        .unbind(Command::FinishSketch);
    let saved = profiles.active().shortcuts.clone();
    assert_ne!(saved, Shortcuts::default(), "a shortcut was unbound");

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert_eq!(
        read.active().shortcuts.chord_for(Command::FinishSketch),
        None,
        "the shortcut the user unbound is back on a key after a restart",
    );
    assert_eq!(read.active().shortcuts, saved);
}

/// Where a command stands in a toolbar tree, as the ranks of the groups to walk
/// through and its own.
fn path_of(items: &[Item], wanted: Command) -> Option<Vec<usize>> {
    items
        .iter()
        .enumerate()
        .find_map(|(rank, item)| match item {
            Item::Command(command) if *command == wanted => Some(vec![rank]),
            Item::Group { items, .. } => path_of(items, wanted).map(|mut below| {
                below.insert(0, rank);
                below
            }),
            _ => None,
        })
}

#[test]
fn a_button_the_user_removed_stays_removed_across_a_save_and_a_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    let new_sketch = path_of(&profiles.active().toolbar.items, Command::NewSketch)
        .expect("the standard toolbar holds the new-sketch command");
    let removed = profiles
        .active_mut()
        .toolbar
        .remove(&new_sketch)
        .expect("a button of the standard toolbar");
    assert_eq!(removed, Item::Command(Command::NewSketch));
    let saved = profiles.active().toolbar.clone();

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert!(
        !holds(&read.active().toolbar.items, Command::NewSketch),
        "the button the user removed is back in the toolbar after a restart",
    );
    assert_eq!(read.active().toolbar, saved);
}

#[test]
fn a_saved_profile_missing_commands_reads_back_exactly_as_it_was_written() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.active_mut().shortcuts = Shortcuts {
        bindings: vec![(Command::Undo, Chord::new(Key::Z).cmd())],
        ..Shortcuts::default()
    };
    profiles.active_mut().toolbar = ToolbarLayout {
        items: vec![Item::group(
            "sketch",
            vec![Item::group(
                "drawing",
                vec![Item::Command(Command::ToolLine)],
            )],
        )],
        ..ToolbarLayout::default()
    };

    profiles
        .save(&files, &at)
        .expect("the settings are written");

    assert_eq!(
        Profiles::load(&files, &at),
        profiles,
        "commands the saved profile did not hold were added to it at load",
    );
}

#[test]
fn a_shortcut_moved_to_another_key_and_a_rearranged_toolbar_read_back_as_left() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    let settings = profiles.active_mut();
    settings
        .shortcuts
        .bind(Command::Undo, Chord::new(Key::Q).cmd());
    let toolbar = &mut settings.toolbar;
    toolbar.shift(&[0, 0], true).expect("moved");
    toolbar.unnest(&[0, 3, 0]).expect("taken out of its group");
    toolbar.nest(&[0, 4]).expect("put into the group before it");
    assert!(toolbar.rename(&[0], "Atelier".to_string()));
    let left = profiles.active().clone();
    assert_ne!(left.shortcuts, Shortcuts::default());
    assert_ne!(left.toolbar, ToolbarLayout::default());

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert_eq!(read.active().shortcuts, left.shortcuts);
    assert_eq!(read.active().toolbar, left.toolbar);
}

#[test]
fn a_toolbar_edited_in_every_field_the_editor_writes_reads_back_as_left() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.active_mut().toolbar = ToolbarLayout {
        edge: Edge::Floating,
        show_logo: false,
        logo_text: "Atelier".to_string(),
        show_labels: false,
        items: vec![Item::group(
            "sketch",
            vec![
                Item::Group {
                    name: "dimensions".to_string(),
                    size: GroupSize::Menu,
                    items: vec![
                        Item::Command(Command::DimensionAuto),
                        Item::Separator,
                        Item::Command(Command::ToolDimension),
                    ],
                },
                Item::Group {
                    name: "edit".to_string(),
                    size: GroupSize::SmallThreeRows,
                    items: vec![Item::Command(Command::Undo)],
                },
            ],
        )],
    };
    let left = profiles.active().toolbar.clone();

    profiles
        .save(&files, &at)
        .expect("the settings are written");
    let read = Profiles::load(&files, &at);

    assert_eq!(
        read.active().toolbar,
        left,
        "the toolbar read back is not the one the editor left",
    );
}

#[test]
fn a_logo_saved_reading_cao_reads_larissa_3d_at_load() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.active_mut().toolbar.logo_text = "CAO".to_string();
    let mut own = Settings::default();
    own.toolbar.logo_text = "CAO".to_string();
    own.toolbar.show_logo = false;
    profiles.add(Profile::new("Workshop", own));
    profiles
        .save(&files, &at)
        .expect("the settings are written");

    let mut read = Profiles::load(&files, &at);

    assert_eq!(read.active_name(), "Workshop");
    assert_eq!(read.active().toolbar.logo_text, "Larissa 3D");
    assert!(
        !read.active().toolbar.show_logo,
        "the profile lost its own logo switch on the way"
    );
    assert!(read.switch_to(DEFAULT_PROFILE));
    assert_eq!(read.active().toolbar.logo_text, "Larissa 3D");
}

#[test]
fn a_logo_text_of_the_user_s_own_reads_back_as_written() {
    let at = at();
    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    for own in ["cao", "CAO 2", " CAO", "Atelier"] {
        let mut settings = Settings::default();
        settings.toolbar.logo_text = own.to_string();
        profiles.add(Profile::new(own, settings));
    }
    profiles
        .save(&files, &at)
        .expect("the settings are written");

    let mut read = Profiles::load(&files, &at);

    for own in ["cao", "CAO 2", " CAO", "Atelier"] {
        assert!(read.switch_to(own), "the profile {own:?} was lost");
        assert_eq!(read.active().toolbar.logo_text, own);
    }
}

/// Where the installation's settings are written, under `at()`.
const SETTINGS_FILE: &str = "/config/settings.json";

/// A second profile beside the default one, the default in use, and the check
/// for a newer version switched off.
fn switched_off_beside_two_profiles() -> Profiles {
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));
    assert!(profiles.switch_to(DEFAULT_PROFILE));
    profiles.check_for_newer_version = false;
    profiles
}

#[test]
fn checking_for_a_newer_version_is_on_by_default() {
    assert!(
        Profiles::default().check_for_newer_version,
        "a new installation does not check whether a newer version is published",
    );

    let files = InMemoryFiles::default();
    let mut profiles = Profiles::default();
    profiles.add(Profile::new("Workshop", changed()));
    profiles
        .save(&files, &at())
        .expect("the settings are written");
    let mut written: serde_json::Value = serde_json::from_slice(
        &files
            .read(Path::new(SETTINGS_FILE))
            .expect("the settings just written"),
    )
    .expect("the settings are JSON");
    written
        .as_object_mut()
        .expect("the settings are an object")
        .remove("check_for_newer_version");
    files
        .write(
            Path::new(SETTINGS_FILE),
            &serde_json::to_vec(&written).expect("JSON"),
        )
        .expect("writes");

    let read = Profiles::load(&files, &at());
    assert_eq!(
        read.active_name(),
        "Workshop",
        "settings written before the switch existed were not read at all",
    );
    assert!(
        read.check_for_newer_version,
        "settings written before the switch existed do not check whether a newer version is \
         published",
    );
}

#[test]
fn the_check_switched_off_is_kept_in_the_installation_s_settings() {
    let files = InMemoryFiles::default();
    switched_off_beside_two_profiles()
        .save(&files, &at())
        .expect("the settings are written");

    let read = Profiles::load(&files, &at());
    assert_eq!(
        read.names().count(),
        2,
        "the settings written were not read back",
    );
    assert!(
        !read.check_for_newer_version,
        "the check switched off is read back on",
    );
}

#[test]
fn the_check_switched_off_stays_off_when_another_profile_is_put_in_use() {
    let mut profiles = switched_off_beside_two_profiles();

    assert!(profiles.switch_to("Workshop"));

    assert!(
        !profiles.check_for_newer_version,
        "another profile put in use turned the check for a newer version back on",
    );
}

#[test]
fn the_check_switched_off_stays_off_when_the_profile_in_use_is_reset() {
    let mut profiles = switched_off_beside_two_profiles();

    profiles.reset_active();

    assert!(
        !profiles.check_for_newer_version,
        "resetting the profile in use turned the check for a newer version back on",
    );
}

#[test]
fn the_check_switched_off_stays_off_when_a_profile_is_added_and_put_in_use() {
    let files = InMemoryFiles::default();
    let shared = format!(
        "/shared/before-the-move.{}",
        crate::settings::PROFILE_EXTENSION
    );
    files
        .write(
            Path::new(&shared),
            format!(
                r#"{{"version":{SETTINGS_VERSION},"name":"Shared","settings":{{"language":"fr","check_for_newer_version":true}}}}"#
            )
            .as_bytes(),
        )
        .expect("writes");
    let mut profiles = switched_off_beside_two_profiles();

    profiles.add(
        Profile::import(&files, Path::new(&shared))
            .expect("a profile of this version reads, whatever it holds besides"),
    );
    assert_eq!(profiles.active_name(), "Shared");
    assert!(
        !profiles.check_for_newer_version,
        "a profile imported and put in use turned the check for a newer version back on",
    );

    profiles.duplicate_active("Shared copy");
    assert!(
        !profiles.check_for_newer_version,
        "a profile duplicated and put in use turned the check for a newer version back on",
    );
}
