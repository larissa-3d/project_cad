//! The name a user meets the application under: Larissa 3D.
//!
//! Closes #1146.
//! - The window opens titled « Larissa 3D » — `the_window_opens_titled_larissa_3d`,
//!   read off the name `main.rs` hands `eframe::run_native`: the window and the
//!   name the system knows the application by are both made from it, at a
//!   launch the headless driver does not go through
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
//! - not renamed: the `cao_*` crates, the `.caopart` extension and the
//!   `dev.cao.cao` settings folder — no test: they stay as they are, and
//!   renaming the last would lose every user's settings

mod driver;

use std::fs;
use std::path::Path;

const NAME: &str = "Larissa 3D";

#[test]
fn the_window_opens_titled_larissa_3d() {
    let main = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs"))
        .expect("the application's entry point is read");
    let handed = main
        .split_once("eframe::run_native(")
        .map(|(_, after)| after)
        .and_then(|after| after.split_once(','))
        .map(|(name, _)| name.trim())
        .expect("main.rs opens its window with eframe::run_native");

    assert_eq!(
        handed,
        format!("\"{NAME}\""),
        "the window opens under {handed} rather than « {NAME} »",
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
        let files = cao_app::adapters::files::DiskFiles;
        let opened_at: chrono::DateTime<chrono::Utc> =
            "2026-11-02T09:00:00Z".parse().expect("a date");
        let mut recents = cao_prefs::RecentList::default();
        for (lies_at, name) in [
            (outside.clone(), "Platine"),
            (documents.join("CAO/Brides/Bride.caopart"), "Bride"),
            (documents.join("CAO/Support.caopart"), "Support"),
        ] {
            fs::create_dir_all(lies_at.parent().expect("a folder holds the part"))
                .expect("the part's folder is made");
            cao_part::PartDocument::new(name, opened_at)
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
    let remembered: Vec<_> = cao_prefs::RecentList::load(&cao_app::adapters::files::DiskFiles, &at)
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
