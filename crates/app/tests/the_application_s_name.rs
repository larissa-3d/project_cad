//! The name a user meets the application under: Larissa 3D.
//!
//! Closes #1146.
//! - The window opens titled « Larissa 3D » — `the_window_opens_titled_larissa_3d`;
//!   found in review: read off the options `larissa_app::app::native_options`
//!   builds for `main.rs`, the title and the name the system knows the window
//!   by both set there, rather than off the source of `main.rs`, which a
//!   `with_title` added beside the name would have fooled
//! - the built binary carries the new name — no test: `[[bin]]` in
//!   `crates/app/Cargo.toml` is read by cargo and by nothing that asserts; no
//!   test of this workspace pins the binary's name today, `gate.rs` included
//! - the CI artifact carries the new name — no test: it is named in
//!   `.github/workflows/ci.yml`, which `gate.rs` reads for its commands and
//!   not for what it uploads
//! - decided with the human: the ribbon's logo of a fresh install reads
//!   « Larissa 3D », and nothing on the part screen reads « CAO » —
//!   `a_fresh_install_s_ribbon_logo_reads_larissa_3d`
//! - found on the way: the home screen's header is the application's name
//!   and reads « Larissa 3D », nothing there reading « CAO » —
//!   `the_home_screen_s_header_reads_larissa_3d`
//! - decided with the human: the parts folder is `Larissa 3D` in the
//!   documents, no longer `CAO` — `a_new_part_lands_in_larissa_3d_in_the_documents`
//! - decided with the human: at launch, a `CAO` folder standing alone is
//!   renamed `Larissa 3D` once, its parts following, nothing copied nor lost —
//!   `a_cao_folder_left_by_an_earlier_version_becomes_larissa_3d_with_its_parts`
//! - found in review: the recent parts follow the renamed folder, still listed
//!   at the next launch and pointing into `Larissa 3D`, a recent part outside
//!   `CAO` left as it was —
//!   `the_recent_parts_under_cao_follow_it_into_larissa_3d`
//! - found in review: the rule that settles the parts folder is tried on files
//!   held in memory, a rename the system refuses leaving `CAO` the parts
//!   folder, the recents untouched and nothing made under `Larissa 3D` — no
//!   test: held beside the rule, in `crates/app/src/remembered/tests.rs`,
//!   under its own `Closes #1146`
//! - found in review: the recent list is written at launch only when the
//!   rename moved one of its entries — a list that cannot be read is never
//!   written over by an empty one —
//!   `a_recent_list_that_cannot_be_read_is_not_written_over_at_the_rename`;
//!   a rename with no recent part under `CAO` writes nothing —
//!   `a_rename_with_no_recent_part_under_cao_leaves_the_recent_list_as_it_was`
//! - found in review: a recent list the system refuses to write at the rename
//!   is reported as the other writes are —
//!   `a_recent_list_the_system_refuses_to_write_at_the_rename_is_said`
//! - found in review: an installation whose saved logo reads « CAO », the old
//!   default, reads « Larissa 3D »; a logo text of the user's own stays — no
//!   test: held where the settings are read, in
//!   `crates/prefs/src/profiles/tests.rs`, under its own `Closes #1146`
//! - decided with the human: with both standing, nothing moves and
//!   `Larissa 3D` is the one used —
//!   `with_both_folders_standing_nothing_moves_and_larissa_3d_is_used`
//! - decided with the human: with neither, launching makes nothing —
//!   `with_neither_folder_launching_makes_neither`
//! - No document the repository ships still presents the project as « CAO »
//!   in its opening lines — no test: `README.md`, `CONTRIBUTING.md`,
//!   `CODE_OF_CONDUCT.md` and `.github/ISSUE_TEMPLATE/config.yml` are prose,
//!   read by the reviewer of the pull request
//! - `Cargo.toml`'s `repository` names `larissa-3d` — no test: a field of the
//!   manifest that nothing in the workspace reads
//! - `cargo test --workspace` is green — no test: it is the CI's own job
//! - not renamed: the `.caopart` extension and the `dev.cao.cao` settings
//!   folder — no test: they stay as they are, and renaming the last would
//!   lose every user's settings; the crates followed in #1147

mod driver;

use std::fs;
use std::path::Path;

const NAME: &str = "Larissa 3D";

#[test]
fn the_window_opens_titled_larissa_3d() {
    let options = larissa_app::app::native_options();

    assert_eq!(
        options.viewport.title.as_deref(),
        Some(NAME),
        "the window opens under another title",
    );
    assert!(
        options
            .viewport
            .app_id
            .as_deref()
            .is_some_and(|id| !id.is_empty()),
        "the window gives the system no name to know it by: {:?}",
        options.viewport.app_id,
    );
    assert_eq!(
        options.viewport.inner_size,
        Some(egui::vec2(1280.0, 800.0)),
        "the window no longer opens at the size it did",
    );
    assert_eq!(options.multisampling, larissa_app::MSAA_SAMPLES);
    assert_eq!(
        options.depth_buffer,
        larissa_render::SceneRenderer::DEPTH_BITS,
        "the window no longer asks for the depth the renderer needs",
    );
}

#[test]
fn a_fresh_install_s_ribbon_logo_reads_larissa_3d() {
    let mut app = driver::open("a_fresh_install_s_ribbon_logo_reads_larissa_3d");
    driver::create_a_part(&mut app, "Platine");

    assert!(
        driver::reads(&app, NAME),
        "the part screen of a fresh install reads no « {NAME} »: {:?}",
        driver::on_screen(&app),
    );
    assert!(
        !driver::reads(&app, "CAO"),
        "the part screen of a fresh install still reads « CAO »: {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn the_home_screen_s_header_reads_larissa_3d() {
    let app = driver::open("the_home_screen_s_header_reads_larissa_3d");

    assert!(
        driver::reads(&app, NAME),
        "the home screen reads no « {NAME} »: {:?}",
        driver::on_screen(&app),
    );
    assert!(
        !driver::reads(&app, "CAO"),
        "the home screen still reads « CAO »: {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn a_new_part_lands_in_larissa_3d_in_the_documents() {
    let test = "a_new_part_lands_in_larissa_3d_in_the_documents";
    let mut app = driver::open(test);
    driver::create_a_part(&mut app, "Platine");
    let documents = documents_of(test);

    assert!(
        documents.join(NAME).join("Platine.caopart").is_file(),
        "the new part is not in « {NAME} » under the documents: {:?}",
        everything_under(&documents),
    );
    assert!(
        !documents.join("CAO").exists(),
        "a folder « CAO » was made in the documents: {:?}",
        everything_under(&documents),
    );
}

#[test]
fn a_cao_folder_left_by_an_earlier_version_becomes_larissa_3d_with_its_parts() {
    let test = "a_cao_folder_left_by_an_earlier_version_becomes_larissa_3d";
    let app = driver::open_over_documents(test, |documents| {
        lay(&documents.join("CAO/Support.caopart"), b"PK support");
        lay(&documents.join("CAO/Brides/Bride.caopart"), b"PK bride");
    });
    let documents = documents_of(test);

    assert!(
        !documents.join("CAO").exists(),
        "the folder « CAO » is still there after launching: {:?}",
        everything_under(&documents),
    );
    assert_eq!(
        fs::read(documents.join(NAME).join("Support.caopart")).ok(),
        Some(b"PK support".to_vec()),
        "the part at the root did not follow its folder whole: {:?}",
        everything_under(&documents),
    );
    assert_eq!(
        fs::read(documents.join(NAME).join("Brides/Bride.caopart")).ok(),
        Some(b"PK bride".to_vec()),
        "the part in a subfolder did not follow its folder whole: {:?}",
        everything_under(&documents),
    );
    assert!(
        !driver::rows_of_the_file_list_reading(&app, "Support").is_empty(),
        "the library's column does not list the part that moved: {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn the_recent_parts_under_cao_follow_it_into_larissa_3d() {
    let test = "the_recent_parts_under_cao_follow_it_into_larissa_3d";
    let at = driver::locations_of(test);
    let documents = documents_of(test);
    let outside = documents.join("CAO ancien/Platine.caopart");
    let first = driver::open_over_documents(test, |documents| {
        let files = larissa_app::adapters::files::DiskFiles;
        let opened_at: chrono::DateTime<chrono::Utc> =
            "2026-11-02T09:00:00Z".parse().expect("a date");
        let mut recents = larissa_prefs::RecentList::default();
        for (lies_at, name) in [
            (outside.clone(), "Platine"),
            (documents.join("CAO/Brides/Bride.caopart"), "Bride"),
            (documents.join("CAO/Support.caopart"), "Support"),
        ] {
            fs::create_dir_all(lies_at.parent().expect("a folder holds the part"))
                .expect("the part's folder is made");
            larissa_part::PartDocument::new(name, opened_at)
                .put_away(&files, &lies_at, opened_at)
                .expect("the part is written");
            recents.push(lies_at, name, opened_at);
        }
        recents
            .save(&files, &at)
            .expect("the recent parts are written where the application reads them");
    });
    drop(first);

    let again = driver::open_again(test);

    for name in ["Support", "Bride", "Platine"] {
        assert!(
            driver::among_the_recent_parts(&again, name).is_some(),
            "« {name} » is no longer among the recent parts at the next launch: {:?}",
            driver::on_screen(&again),
        );
    }
    let remembered: Vec<_> =
        larissa_prefs::RecentList::load(&larissa_app::adapters::files::DiskFiles, &at)
            .expect("the recent parts are read back")
            .entries()
            .iter()
            .map(|entry| (entry.name.clone(), entry.path.clone()))
            .collect();
    assert_eq!(
        remembered,
        [
            (
                "Support".to_string(),
                documents.join(NAME).join("Support.caopart")
            ),
            (
                "Bride".to_string(),
                documents.join(NAME).join("Brides/Bride.caopart")
            ),
            ("Platine".to_string(), outside),
        ],
        "the recent parts do not point where their files went",
    );
}

#[test]
fn a_recent_list_that_cannot_be_read_is_not_written_over_at_the_rename() {
    let test = "a_recent_list_that_cannot_be_read_is_not_written_over_at_the_rename";
    let recents = recents_file(test);
    let _app = driver::open_over_documents(test, |documents| {
        lay(&documents.join("CAO/Support.caopart"), b"PK support");
        lay(&recents, b"{ not a recent list");
    });

    assert!(
        documents_of(test)
            .join(NAME)
            .join("Support.caopart")
            .is_file(),
        "the folder « CAO » was not renamed, and this test reads nothing",
    );
    assert_eq!(
        fs::read(&recents).ok(),
        Some(b"{ not a recent list".to_vec()),
        "a recent list nobody could read was written over at the rename",
    );
}

#[test]
fn a_rename_with_no_recent_part_under_cao_leaves_the_recent_list_as_it_was() {
    let test = "a_rename_with_no_recent_part_under_cao_leaves_the_recent_list_as_it_was";
    let recents = recents_file(test);
    let written = std::cell::RefCell::new(Vec::new());
    let _app = driver::open_over_documents(test, |documents| {
        lay(&documents.join("CAO/Support.caopart"), b"PK support");
        let elsewhere = documents.join("Ailleurs/Platine.caopart");
        lay(&elsewhere, b"PK platine");
        let mut list = larissa_prefs::RecentList::default();
        list.push(
            elsewhere,
            "Platine",
            "2026-11-02T09:00:00Z".parse().expect("a date"),
        );
        let compact = serde_json::to_vec(&list).expect("a recent list is plain values");
        lay(&recents, &compact);
        *written.borrow_mut() = compact;
    });

    assert!(
        documents_of(test)
            .join(NAME)
            .join("Support.caopart")
            .is_file(),
        "the folder « CAO » was not renamed, and this test reads nothing",
    );
    assert_eq!(
        fs::read(&recents).ok(),
        Some(written.into_inner()),
        "the recent list was written again at a rename that moved none of its parts",
    );
}

#[cfg(unix)]
#[test]
fn a_recent_list_the_system_refuses_to_write_at_the_rename_is_said() {
    use std::os::unix::fs::PermissionsExt;

    struct WritableAgain(std::path::PathBuf);
    impl Drop for WritableAgain {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    let test = "a_recent_list_the_system_refuses_to_write_at_the_rename_is_said";
    let config = driver::locations_of(test).config;
    let _writable_again = WritableAgain(config.clone());
    let app = driver::open_over_documents(test, |documents| {
        let support = documents.join("CAO/Support.caopart");
        lay(&support, b"PK support");
        let mut list = larissa_prefs::RecentList::default();
        list.push(
            support,
            "Support",
            "2026-11-02T09:00:00Z".parse().expect("a date"),
        );
        list.save(
            &larissa_app::adapters::files::DiskFiles,
            &driver::locations_of(test),
        )
        .expect("the recent parts are written where the application reads them");
        fs::set_permissions(&config, fs::Permissions::from_mode(0o555))
            .expect("the settings folder is made read-only");
    });

    assert!(
        documents_of(test)
            .join(NAME)
            .join("Support.caopart")
            .is_file(),
        "the folder « CAO » was not renamed, and this test reads nothing",
    );
    assert!(
        driver::said(&app)
            .iter()
            .any(|said| said.contains("recents.json")),
        "the recent list could not be written and nothing says so: {:?}",
        driver::said(&app),
    );
}

#[test]
fn with_both_folders_standing_nothing_moves_and_larissa_3d_is_used() {
    let test = "with_both_folders_standing_nothing_moves_and_larissa_3d_is_used";
    let app = driver::open_over_documents(test, |documents| {
        lay(&documents.join("CAO/Ancienne.caopart"), b"PK ancienne");
        lay(
            &documents.join(NAME).join("Nouvelle.caopart"),
            b"PK nouvelle",
        );
    });
    let documents = documents_of(test);

    assert_eq!(
        fs::read(documents.join("CAO/Ancienne.caopart")).ok(),
        Some(b"PK ancienne".to_vec()),
        "the folder « CAO » was touched with « {NAME} » beside it: {:?}",
        everything_under(&documents),
    );
    assert!(
        !documents.join(NAME).join("Ancienne.caopart").exists(),
        "a part of « CAO » was carried into « {NAME} »: {:?}",
        everything_under(&documents),
    );
    assert!(
        !driver::rows_of_the_file_list_reading(&app, "Nouvelle").is_empty(),
        "the library's column does not list what « {NAME} » holds: {:?}",
        driver::on_screen(&app),
    );
    assert!(
        driver::rows_of_the_file_list_reading(&app, "Ancienne").is_empty(),
        "the library's column lists what « CAO » holds: {:?}",
        driver::on_screen(&app),
    );
}

#[test]
fn with_neither_folder_launching_makes_neither() {
    let test = "with_neither_folder_launching_makes_neither";
    let _app = driver::open_over_documents(test, |_| {});
    let documents = documents_of(test);

    assert!(
        everything_under(&documents).is_empty(),
        "launching on empty documents made something there: {:?}",
        everything_under(&documents),
    );
}

fn documents_of(test: &str) -> std::path::PathBuf {
    driver::locations_of(test)
        .documents
        .expect("the driver gives every run a documents folder")
}

fn recents_file(test: &str) -> std::path::PathBuf {
    driver::locations_of(test).config.join("recents.json")
}

fn lay(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().expect("a folder holds the part"))
        .expect("the folder is made");
    fs::write(path, bytes).expect("the part file is written");
}

fn everything_under(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).into_iter().flatten().flatten() {
            let path = entry.path();
            found.push(
                path.strip_prefix(folder)
                    .unwrap_or(&path)
                    .display()
                    .to_string(),
            );
            if path.is_dir() {
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}
