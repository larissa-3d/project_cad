//! What part · library/mod.rs is held to.
//!
//! Closes #743 — the whole transcription is in
//! `crates/app/src/screens/explorer/state/tests.rs`; these bullets are the
//! library's share.
//! - Filter, by name, keeping the folders that hold a match: the tree keeps
//!   only the parts whose name holds the query, whatever the case, and the
//!   folders that hold one at any depth; a folder whose own name holds the
//!   query but which holds no matching part is not kept for its name —
//!   `a_filter_keeps_the_parts_whose_name_holds_it_and_the_folders_that_lead_to_them`;
//!   an empty query keeps everything, an empty folder with it —
//!   `an_empty_filter_keeps_the_whole_library`
//! - Folders with their count of parts: a folder counts every part under it,
//!   its subfolders' included —
//!   `a_folder_counts_every_part_under_it_subfolders_included`
//!
//! Closes #1214 — the whole transcription is in
//! `crates/app/tests/opening_a_step_file_from_anywhere.rs`, with the reason the
//! library lists a STEP file; these bullets are the library's share.
//! - A `.step` or a `.stp`, whatever the case of its extension, is listed among
//!   the parts of its folder and in their order, under its file's name with its
//!   extension, which tells `bracket.step` from `bracket.lpart`; a `.stl` is not
//!   listed —
//!   `a_step_file_is_listed_among_the_parts_with_its_extension_and_an_stl_is_not`
//! - it counts among the parts of its folder —
//!   `a_folder_counts_its_step_files_among_its_parts_and_no_stl`
//! - the filter finds it by its name as it finds a part —
//!   `a_filter_finds_a_step_file_by_its_name_as_it_does_a_part`

use super::*;

use crate::adapters::InMemoryFiles;
use crate::ports::Files;

fn library_of(paths: &[&str]) -> InMemoryFiles {
    let files = InMemoryFiles::default();
    for path in paths {
        files.write(Path::new(path), b"PK").expect("writes");
    }
    files
}

#[test]
fn a_folder_hands_back_the_parts_it_holds_and_leaves_the_rest_alone() {
    let files = library_of(&["/CAO/support.lpart", "/CAO/notes.txt", "/CAO/bride.lpart"]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    let names: Vec<&str> = library
        .parts
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    assert_eq!(names, ["bride", "support"]);
}

#[test]
fn a_part_is_offered_under_the_name_its_file_carries_without_the_extension() {
    let files = library_of(&["/CAO/support 2.lpart"]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    assert_eq!(library.parts[0].name, "support 2");
    assert_eq!(library.parts[0].path, PathBuf::from("/CAO/support 2.lpart"));
}

#[test]
fn a_subfolder_comes_with_everything_under_it() {
    let files = library_of(&["/CAO/drafts/first/support.lpart"]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    assert_eq!(library.folders[0].name, "drafts");
    assert_eq!(library.folders[0].folders[0].name, "first");
    assert_eq!(library.folders[0].folders[0].parts[0].name, "support");
}

#[test]
fn folders_and_parts_each_come_in_the_order_a_reader_expects() {
    let files = library_of(&[
        "/CAO/zinc/part.lpart",
        "/CAO/Alpha/part.lpart",
        "/CAO/beta.lpart",
        "/CAO/Alpha.lpart",
    ]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    let folders: Vec<&str> = library
        .folders
        .iter()
        .map(|folder| folder.name.as_str())
        .collect();
    let parts: Vec<&str> = library
        .parts
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    assert_eq!(
        folders,
        ["Alpha", "zinc"],
        "a capital does not send a folder to the top"
    );
    assert_eq!(parts, ["Alpha", "beta"]);
}

fn everything_in(folder: &Folder) -> Vec<String> {
    let mut laid = Vec::new();
    for under in &folder.folders {
        laid.push(under.path.display().to_string());
        laid.extend(everything_in(under));
    }
    laid.extend(
        folder
            .parts
            .iter()
            .map(|part| part.path.display().to_string()),
    );
    laid
}

#[test]
fn a_filter_keeps_the_parts_whose_name_holds_it_and_the_folders_that_lead_to_them() {
    let files = library_of(&[
        "/CAO/Bride.lpart",
        "/CAO/support.lpart",
        "/CAO/Brides/plate.lpart",
        "/CAO/drafts/plate.lpart",
        "/CAO/drafts/old/bride 2.lpart",
    ]);
    let library = read(&files, Path::new("/CAO")).expect("reads");

    let kept = filter(&library, "BRI");

    assert_eq!(
        everything_in(&kept),
        [
            "/CAO/drafts",
            "/CAO/drafts/old",
            "/CAO/drafts/old/bride 2.lpart",
            "/CAO/Bride.lpart",
        ],
        "the parts whose name holds `bri` whatever the case, and the folders on the way to \
         one; `Brides` holds it only in its own name",
    );
}

#[test]
fn an_empty_filter_keeps_the_whole_library() {
    let files = library_of(&["/CAO/support.lpart", "/CAO/drafts/old/bride.lpart"]);
    files
        .create(Path::new("/CAO/empty"))
        .expect("the folder is made");
    let library = read(&files, Path::new("/CAO")).expect("reads");

    assert_eq!(
        filter(&library, ""),
        library,
        "nothing typed hides nothing, the folder that holds no part with the rest",
    );
}

#[test]
fn a_folder_counts_every_part_under_it_subfolders_included() {
    let files = library_of(&[
        "/CAO/support.lpart",
        "/CAO/notes.txt",
        "/CAO/drafts/plate.lpart",
        "/CAO/drafts/old/bride.lpart",
        "/CAO/drafts/old/bride 2.lpart",
    ]);
    files
        .create(Path::new("/CAO/empty"))
        .expect("the folder is made");
    let library = read(&files, Path::new("/CAO")).expect("reads");
    let drafts = &library.folders[0];
    let old = &drafts.folders[0];
    let empty = &library.folders[1];

    assert_eq!(
        [
            library.count_of_parts(),
            drafts.count_of_parts(),
            old.count_of_parts(),
            empty.count_of_parts(),
        ],
        [4, 3, 2, 0],
        "the library, `drafts`, `drafts/old` and `empty`: each counts its own parts and \
         those of every folder under it, and a file that is not a part counts for none",
    );
}

#[test]
fn a_step_file_is_listed_among_the_parts_with_its_extension_and_an_stl_is_not() {
    let files = library_of(&[
        "/CAO/support.lpart",
        "/CAO/PLATINE.STP",
        "/CAO/bracket.step",
        "/CAO/bracket.lpart",
        "/CAO/Arm.StEp",
        "/CAO/cover.stl",
        "/CAO/notes.txt",
    ]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    let listed: Vec<(&str, &Path)> = library
        .parts
        .iter()
        .map(|part| (part.name.as_str(), part.path.as_path()))
        .collect();
    assert_eq!(
        listed,
        [
            ("Arm.StEp", Path::new("/CAO/Arm.StEp")),
            ("bracket", Path::new("/CAO/bracket.lpart")),
            ("bracket.step", Path::new("/CAO/bracket.step")),
            ("PLATINE.STP", Path::new("/CAO/PLATINE.STP")),
            ("support", Path::new("/CAO/support.lpart")),
        ],
    );
}

#[test]
fn a_folder_counts_its_step_files_among_its_parts_and_no_stl() {
    let files = library_of(&[
        "/CAO/support.lpart",
        "/CAO/received/bracket.step",
        "/CAO/received/cover.stl",
        "/CAO/received/old/PLATINE.STP",
        "/CAO/received/old/plate.lpart",
    ]);

    let library = read(&files, Path::new("/CAO")).expect("reads");

    let received = &library.folders[0];
    assert_eq!(
        [
            library.count_of_parts(),
            received.count_of_parts(),
            received.folders[0].count_of_parts(),
        ],
        [4, 3, 2],
        "the library, `received` and `received/old`",
    );
}

#[test]
fn a_filter_finds_a_step_file_by_its_name_as_it_does_a_part() {
    let files = library_of(&[
        "/CAO/bracket.lpart",
        "/CAO/Bracket.stp",
        "/CAO/plate.step",
        "/CAO/received/BRACKET 2.STEP",
        "/CAO/received/cover.step",
    ]);
    let library = read(&files, Path::new("/CAO")).expect("reads");

    let kept = filter(&library, "bra");

    assert_eq!(
        everything_in(&kept),
        [
            "/CAO/received",
            "/CAO/received/BRACKET 2.STEP",
            "/CAO/bracket.lpart",
            "/CAO/Bracket.stp",
        ],
    );
}

#[test]
fn a_library_nobody_has_started_reads_as_an_empty_one() {
    let library = read(&InMemoryFiles::default(), Path::new("/CAO")).expect("reads");

    assert!(library.folders.is_empty());
    assert!(library.parts.is_empty());
    assert_eq!(library.name, "CAO");
}
