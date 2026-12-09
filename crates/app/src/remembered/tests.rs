//! What app · remembered.rs is held to.
//!
//! Closes #1146 — the whole transcription is in
//! `crates/app/tests/the_application_s_name.rs`; these bullets are the rule
//! that settles the parts folder, tried on files held in memory.
//! - found in review: a `CAO` folder standing alone is renamed `Larissa 3D`,
//!   the recent parts under it following and none other —
//!   `a_cao_folder_standing_alone_is_renamed_and_its_recent_parts_follow`
//! - found in review: a rename the system refuses leaves `CAO` the parts
//!   folder, the recents as they were, and nothing made under `Larissa 3D` —
//!   `a_rename_the_system_refuses_keeps_cao_and_the_recents_as_they_were`
//! - found in review: a rename that moves no recent part says so, for the list
//!   to be written only when it changed —
//!   `a_rename_with_no_recent_part_under_cao_moves_no_entry`
//! - with both folders standing nothing moves, and with neither nothing is
//!   made — `with_both_folders_standing_nothing_moves`,
//!   `with_neither_folder_nothing_is_made`

use std::path::{Path, PathBuf};

use larissa_part::{Entry, FileError, Files, Folders, InMemoryFiles};
use larissa_prefs::{Locations, RecentList};

use super::{Settled, settle_projects_dir};

fn at() -> Locations {
    Locations {
        config: "/config".into(),
        data: "/data".into(),
        documents: Some("/Documents".into()),
    }
}

fn a_part(files: &impl Files, path: &str) {
    files
        .write(Path::new(path), b"PK")
        .expect("the part is written");
}

fn recents_of(paths: &[&str]) -> RecentList {
    let mut recents = RecentList::default();
    for path in paths.iter().rev() {
        let name = Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_string();
        recents.push(
            PathBuf::from(path),
            name,
            "2026-11-02T09:00:00Z".parse().expect("a date"),
        );
    }
    recents
}

fn paths_of(recents: &RecentList) -> Vec<PathBuf> {
    recents
        .entries()
        .iter()
        .map(|entry| entry.path.clone())
        .collect()
}

/// Files held in memory whose every rename the system refuses.
#[derive(Default)]
struct RefusingRename(InMemoryFiles);

impl Files for RefusingRename {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0.read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.write(path, bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.exists(path)
    }
}

impl Folders for RefusingRename {
    fn entries(&self, folder: &Path) -> Result<Vec<Entry>, FileError> {
        self.0.entries(folder)
    }

    fn create(&self, folder: &Path) -> Result<(), FileError> {
        self.0.create(folder)
    }

    fn rename(&self, _from: &Path, to: &Path) -> Result<(), FileError> {
        Err(FileError::Refused(to.to_path_buf()))
    }

    fn discard(&self, path: &Path) -> Result<(), FileError> {
        self.0.discard(path)
    }
}

#[test]
fn a_cao_folder_standing_alone_is_renamed_and_its_recent_parts_follow() {
    let files = InMemoryFiles::default();
    a_part(&files, "/Documents/CAO/Support.lpart");
    a_part(&files, "/Documents/CAO/Brides/Bride.lpart");
    a_part(&files, "/Documents/CAO ancien/Platine.lpart");
    let mut recents = recents_of(&[
        "/Documents/CAO/Support.lpart",
        "/Documents/CAO/Brides/Bride.lpart",
        "/Documents/CAO ancien/Platine.lpart",
    ]);

    let settled = settle_projects_dir(&files, &at(), &mut recents);

    assert_eq!(
        settled,
        Settled {
            projects: PathBuf::from("/Documents/Larissa 3D"),
            recents_moved: true,
        },
    );
    assert!(files.exists(Path::new("/Documents/Larissa 3D/Brides/Bride.lpart")));
    assert!(!files.exists(Path::new("/Documents/CAO")));
    assert_eq!(
        paths_of(&recents),
        [
            PathBuf::from("/Documents/Larissa 3D/Support.lpart"),
            PathBuf::from("/Documents/Larissa 3D/Brides/Bride.lpart"),
            PathBuf::from("/Documents/CAO ancien/Platine.lpart"),
        ],
    );
}

#[test]
fn a_rename_the_system_refuses_keeps_cao_and_the_recents_as_they_were() {
    let files = RefusingRename::default();
    a_part(&files, "/Documents/CAO/Support.lpart");
    let mut recents = recents_of(&["/Documents/CAO/Support.lpart"]);

    let settled = settle_projects_dir(&files, &at(), &mut recents);

    assert_eq!(
        settled,
        Settled {
            projects: PathBuf::from("/Documents/CAO"),
            recents_moved: false,
        },
        "a refused rename did not leave the parts where they are",
    );
    assert_eq!(
        paths_of(&recents),
        [PathBuf::from("/Documents/CAO/Support.lpart")],
        "the recents were pointed at a folder the rename never made",
    );
    assert!(files.exists(Path::new("/Documents/CAO/Support.lpart")));
    assert!(
        !files.exists(Path::new("/Documents/Larissa 3D")),
        "something was made under « Larissa 3D » after a refused rename",
    );
}

#[test]
fn a_rename_with_no_recent_part_under_cao_moves_no_entry() {
    let files = InMemoryFiles::default();
    a_part(&files, "/Documents/CAO/Support.lpart");
    a_part(&files, "/Elsewhere/Platine.lpart");
    let mut recents = recents_of(&["/Elsewhere/Platine.lpart"]);

    let settled = settle_projects_dir(&files, &at(), &mut recents);

    assert_eq!(
        settled,
        Settled {
            projects: PathBuf::from("/Documents/Larissa 3D"),
            recents_moved: false,
        },
    );
    assert_eq!(
        paths_of(&recents),
        [PathBuf::from("/Elsewhere/Platine.lpart")]
    );
}

#[test]
fn with_both_folders_standing_nothing_moves() {
    let files = InMemoryFiles::default();
    a_part(&files, "/Documents/CAO/Ancienne.lpart");
    a_part(&files, "/Documents/Larissa 3D/Nouvelle.lpart");
    let mut recents = recents_of(&["/Documents/CAO/Ancienne.lpart"]);

    let settled = settle_projects_dir(&files, &at(), &mut recents);

    assert_eq!(
        settled,
        Settled {
            projects: PathBuf::from("/Documents/Larissa 3D"),
            recents_moved: false,
        },
    );
    assert!(files.exists(Path::new("/Documents/CAO/Ancienne.lpart")));
    assert!(!files.exists(Path::new("/Documents/Larissa 3D/Ancienne.lpart")));
    assert_eq!(
        paths_of(&recents),
        [PathBuf::from("/Documents/CAO/Ancienne.lpart")]
    );
}

#[test]
fn with_neither_folder_nothing_is_made() {
    let files = InMemoryFiles::default();
    let mut recents = RecentList::default();

    let settled = settle_projects_dir(&files, &at(), &mut recents);

    assert_eq!(
        settled,
        Settled {
            projects: PathBuf::from("/Documents/Larissa 3D"),
            recents_moved: false,
        },
    );
    assert!(!files.exists(Path::new("/Documents/Larissa 3D")));
    assert!(!files.exists(Path::new("/Documents/CAO")));
}
