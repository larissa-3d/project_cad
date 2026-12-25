//! What part · library/tidying.rs is held to.
//!
//! Closes #743 — the whole transcription is in
//! `crates/app/src/screens/explorer/state/tests.rs`; these bullets are the
//! move's share.
//! - Drag a part onto a folder to move it there: the part lands in the folder
//!   under the file name it had, with what its archive holds, its picture and
//!   its name among it, and the new path is handed back —
//!   `a_part_moved_into_a_folder_keeps_its_file_name_its_picture_and_its_name`
//! - it is refused where the folder already holds a part of that name —
//!   `a_part_is_not_moved_into_a_folder_already_holding_one_of_that_name`
//! - moved into the folder it is already in, it stays where it is —
//!   `a_part_moved_into_the_folder_it_is_in_stays_where_it_is`
//!
//! Closes #1214 — the whole transcription is in
//! `crates/app/tests/opening_a_step_file_from_anywhere.rs`; these bullets are
//! what tidying a STEP file of the library comes to.
//! - renamed, it keeps its extension as it is written and every byte it holds,
//!   and no part file is made —
//!   `a_renamed_step_keeps_its_extension_as_written_and_its_bytes`;
//!   the name typed is cleaned as a part's is, and blanks alone are refused —
//!   `the_name_typed_for_a_step_is_cleaned_as_a_part_s_is`;
//!   a name a file of that extension bears is refused, whatever the case —
//!   `a_step_renamed_onto_another_step_is_refused_rather_than_written_over`;
//!   a part of that name is another file —
//!   `a_step_takes_a_name_a_part_bears_beside_it`;
//!   given the name it has, it stays, and given it in another case it follows —
//!   `a_step_renamed_to_the_name_it_has_stays_and_in_another_case_follows`
//! - found in review: where the disk tells the case apart, the same name in
//!   another case may be another file's, and the rename is refused rather than
//!   written over it —
//!   `a_step_renamed_in_another_case_onto_another_step_is_refused`; for a part
//!   of one's own too —
//!   `a_part_renamed_in_another_case_onto_another_part_is_refused`
//! - found in review: given the very name the field starts from, nothing is
//!   renamed, a STEP or a part, though the file bears characters a name typed
//!   here is cleaned of, or its extension twice —
//!   `a_file_given_the_name_its_field_starts_from_is_left_as_it_is`
//! - found in review: the extension a STEP already has, typed after its new
//!   name in any case, is that extension and not a piece of the name; another
//!   extension, or letters no dot parts from the name, are the name's —
//!   `a_step_s_own_extension_typed_after_its_new_name_is_not_doubled`; a part
//!   of one's own is named as before —
//!   `an_extension_typed_after_a_part_s_new_name_stays_a_piece_of_the_name`
//! - moved, it is listed in its new folder with every byte it holds —
//!   `a_step_moved_into_a_folder_is_listed_there_with_the_bytes_it_held`
//! - thrown away, it leaves the library, the part of the same name staying —
//!   `a_step_thrown_away_is_gone_from_the_library_and_the_part_beside_it_stays`

use super::*;

use crate::adapters::InMemoryFiles;
use crate::library;
use chrono::{DateTime, Utc};

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

fn library_with(name: &str) -> (InMemoryFiles, PathBuf) {
    let files = InMemoryFiles::default();
    let (_, path) =
        PartDocument::create_in(&files, Path::new("/CAO"), name, at("2026-01-02T09:00:00Z"))
            .expect("the part is written");
    (files, path)
}

#[test]
fn a_new_folder_shows_up_where_it_was_asked_for() {
    let files = InMemoryFiles::default();

    let made = create_folder(&files, Path::new("/CAO"), "Brides").expect("the folder is made");

    assert_eq!(made, PathBuf::from("/CAO/Brides"));
    assert_eq!(
        library::read(&files, Path::new("/CAO"))
            .expect("reads")
            .folders[0]
            .name,
        "Brides",
    );
}

#[test]
fn a_folder_asked_for_twice_is_refused_rather_than_merged_into_the_first() {
    let files = InMemoryFiles::default();
    create_folder(&files, Path::new("/CAO"), "Brides").expect("the folder is made");

    let again = create_folder(&files, Path::new("/CAO"), "Brides");

    assert!(matches!(again, Err(PartFileError::NameTaken(_))));
}

#[test]
fn a_folder_named_with_blanks_alone_is_refused() {
    let files = InMemoryFiles::default();

    let made = create_folder(&files, Path::new("/CAO"), "   ");

    assert!(matches!(made, Err(PartFileError::BlankName)));
}

#[test]
fn a_renamed_folder_keeps_the_parts_it_held() {
    let files = InMemoryFiles::default();
    PartDocument::create_in(
        &files,
        Path::new("/CAO/drafts"),
        "Support",
        at("2026-01-02T09:00:00Z"),
    )
    .expect("the part is written");

    let moved =
        rename_folder(&files, Path::new("/CAO/drafts"), "Kept").expect("the folder is renamed");

    assert_eq!(moved, PathBuf::from("/CAO/Kept"));
    let library = library::read(&files, Path::new("/CAO")).expect("reads");
    assert_eq!(library.folders[0].name, "Kept");
    assert_eq!(library.folders[0].parts[0].name, "Support");
}

#[test]
fn a_renamed_part_answers_to_the_new_name_inside_the_archive_too() {
    let (files, path) = library_with("Support");

    let moved = rename_part(&files, &files, &path, "Bride").expect("the part is renamed");

    assert_eq!(moved, PathBuf::from("/CAO/Bride.lpart"));
    assert_eq!(
        PartDocument::load(&files, &moved).expect("reads").name(),
        "Bride",
        "the panel would read one name and the title bar another",
    );
}

#[test]
fn a_renamed_part_leaves_nothing_behind_under_the_old_name() {
    let (files, path) = library_with("Support");

    rename_part(&files, &files, &path, "Bride").expect("the part is renamed");

    let library = library::read(&files, Path::new("/CAO")).expect("reads");
    let names: Vec<&str> = library
        .parts
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    assert_eq!(names, ["Bride"]);
}

#[test]
fn renaming_a_part_is_not_working_on_it_and_leaves_its_hour_alone() {
    let (files, path) = library_with("Support");
    let before = PartDocument::load(&files, &path)
        .expect("reads")
        .metadata
        .modified_at;

    let moved = rename_part(&files, &files, &path, "Bride").expect("the part is renamed");

    assert_eq!(
        PartDocument::load(&files, &moved)
            .expect("reads")
            .metadata
            .modified_at,
        before,
    );
}

#[test]
fn a_part_renamed_onto_one_already_there_is_refused_rather_than_written_over() {
    let (files, path) = library_with("Support");
    PartDocument::create_in(
        &files,
        Path::new("/CAO"),
        "Bride",
        at("2026-01-02T09:00:00Z"),
    )
    .expect("the part is written");

    let moved = rename_part(&files, &files, &path, "Bride");

    assert!(matches!(moved, Err(PartFileError::NameTaken(_))));
    assert!(
        PartDocument::load(&files, &path).is_ok(),
        "the part that was to be renamed is gone",
    );
}

#[test]
fn a_part_renamed_to_the_name_it_already_has_is_left_where_it_is() {
    let (files, path) = library_with("Support");

    let moved = rename_part(&files, &files, &path, "Support").expect("nothing to do");

    assert_eq!(moved, path);
    assert!(PartDocument::load(&files, &path).is_ok());
}

#[test]
fn a_renamed_part_is_moved_rather_than_copied_and_thrown_away() {
    let (files, path) = library_with("Support");

    rename_part(&files, &files, &path, "Bride").expect("the part is renamed");

    assert!(
        !files.exists(Path::new("/CAO/Support.lpart")),
        "a copy of the part is left behind at every rename",
    );
}

#[test]
fn a_folder_whose_name_differs_only_in_case_is_refused() {
    let files = InMemoryFiles::default();
    create_folder(&files, Path::new("/CAO"), "Brides").expect("the folder is made");

    let again = create_folder(&files, Path::new("/CAO"), "brides");

    assert!(
        matches!(again, Err(PartFileError::NameTaken(_))),
        "a filesystem that ignores case would hand back the folder already there",
    );
}

#[test]
fn a_part_can_be_renamed_to_the_name_it_has_in_another_case() {
    let (files, path) = library_with("Support");

    let moved = rename_part(&files, &files, &path, "support").expect("the part is renamed");

    assert_eq!(moved, PathBuf::from("/CAO/support.lpart"));
    assert_eq!(
        PartDocument::load(&files, &moved).expect("reads").name(),
        "support",
    );
}

#[test]
fn a_renamed_part_keeps_its_picture() {
    let (files, path) = library_with("Support");
    let mut document = PartDocument::load(&files, &path).expect("reads");
    let picture = crate::Picture::new(2, 2, (0..16).collect()).expect("a picture");
    document.set_picture(picture.clone());
    document
        .save(&files, &path, at("2026-01-02T09:00:00Z"))
        .expect("the part is written");

    let moved = rename_part(&files, &files, &path, "Bride").expect("the part is renamed");

    assert_eq!(
        PartDocument::load(&files, &moved).expect("reads").picture(),
        Some(&picture),
        "a rename reads the part and writes it back, and would drop it",
    );
}

#[test]
fn a_part_moved_into_a_folder_keeps_its_file_name_its_picture_and_its_name() {
    let (files, path) = library_with("Support");
    let mut document = PartDocument::load(&files, &path).expect("reads");
    let picture = crate::Picture::new(2, 2, (0..16).collect()).expect("a picture");
    document.set_picture(picture.clone());
    document
        .save(&files, &path, at("2026-01-02T09:00:00Z"))
        .expect("the part is written");
    let archive = files.read(&path).expect("reads");
    let brides = create_folder(&files, Path::new("/CAO"), "Brides").expect("the folder is made");

    let moved = move_part(&files, &path, &brides).expect("the part is moved");

    assert_eq!(moved, PathBuf::from("/CAO/Brides/Support.lpart"));
    assert!(
        !files.exists(&path),
        "a copy of the part is left behind where it was",
    );
    let document = PartDocument::load(&files, &moved).expect("reads");
    assert_eq!(document.name(), "Support");
    assert_eq!(document.picture(), Some(&picture));
    assert_eq!(
        files.read(&moved).expect("reads"),
        archive,
        "moving a part is not working on it: its archive holds what it held, its hour with it",
    );
}

#[test]
fn a_part_is_not_moved_into_a_folder_already_holding_one_of_that_name() {
    let (files, path) = library_with("Support");
    let (_, there) = PartDocument::create_in(
        &files,
        Path::new("/CAO/Brides"),
        "support",
        at("2026-03-04T10:00:00Z"),
    )
    .expect("the part is written");
    let occupant = files.read(&there).expect("reads");

    let moved = move_part(&files, &path, Path::new("/CAO/Brides"));

    assert!(
        matches!(moved, Err(PartFileError::NameTaken(_))),
        "`support` in `Brides` is the same file as `Support` on a disk that ignores case: \
         {moved:?}",
    );
    assert!(
        PartDocument::load(&files, &path).is_ok(),
        "the part that was to be moved is gone",
    );
    assert_eq!(
        files.read(&there).expect("reads"),
        occupant,
        "the part already in the folder was written over",
    );
}

#[test]
fn a_part_moved_into_the_folder_it_is_in_stays_where_it_is() {
    let (files, path) = library_with("Support");
    let archive = files.read(&path).expect("reads");

    let moved = move_part(&files, &path, Path::new("/CAO")).expect("nothing to do");

    assert_eq!(moved, path);
    assert_eq!(files.read(&path).expect("reads"), archive);
}

#[test]
fn a_part_thrown_away_is_gone_from_the_library() {
    let (files, path) = library_with("Support");

    discard(&files, &path).expect("the part is thrown away");

    assert!(
        library::read(&files, Path::new("/CAO"))
            .expect("reads")
            .parts
            .is_empty()
    );
}

const A_STEP: &[u8] = b"ISO-10303-21;\nHEADER;\nENDSEC;\nEND-ISO-10303-21;\n";
const ANOTHER_STEP: &[u8] = b"ISO-10303-21;\nDATA;\nENDSEC;\nEND-ISO-10303-21;\n";

fn a_file_at(files: &InMemoryFiles, path: &str, bytes: &[u8]) -> PathBuf {
    files.write(Path::new(path), bytes).expect("writes");
    PathBuf::from(path)
}

/// Every file directly in `/CAO`, listed by the library or not.
fn files_at_the_root(files: &InMemoryFiles) -> Vec<PathBuf> {
    files
        .entries(Path::new("/CAO"))
        .expect("reads")
        .into_iter()
        .filter(|entry| !entry.folder)
        .map(|entry| entry.path)
        .collect()
}

fn names_listed_at_the_root(files: &InMemoryFiles) -> Vec<String> {
    library::read(files, Path::new("/CAO"))
        .expect("reads")
        .parts
        .into_iter()
        .map(|part| part.name)
        .collect()
}

#[test]
fn a_renamed_step_keeps_its_extension_as_written_and_its_bytes() {
    for extension in ["step", "STEP", "stp", "Stp"] {
        let files = InMemoryFiles::default();
        let path = a_file_at(&files, &format!("/CAO/bracket.{extension}"), A_STEP);

        let moved = rename_part(&files, &files, &path, "Bride")
            .unwrap_or_else(|err| panic!("a .{extension} is not renamed: {err:?}"));

        assert_eq!(moved, PathBuf::from(format!("/CAO/Bride.{extension}")));
        assert_eq!(
            files_at_the_root(&files),
            std::slice::from_ref(&moved),
            "the renamed .{extension} is not the one file left",
        );
        assert_eq!(
            files.read(&moved).expect("reads"),
            A_STEP,
            "the renamed .{extension} does not hold what it held",
        );
    }
}

#[test]
fn the_name_typed_for_a_step_is_cleaned_as_a_part_s_is() {
    for (typed, cleaned) in [
        ("Arm/left", "/CAO/Arm_left.step"),
        (" Bride 2 ", "/CAO/Bride 2.step"),
    ] {
        let files = InMemoryFiles::default();
        let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);

        let moved = rename_part(&files, &files, &path, typed)
            .unwrap_or_else(|err| panic!("the STEP is not renamed {typed:?}: {err:?}"));

        assert_eq!(moved, PathBuf::from(cleaned), "once {typed:?} was typed");
    }

    let files = InMemoryFiles::default();
    let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);

    let blank = rename_part(&files, &files, &path, "   ");

    assert!(matches!(blank, Err(PartFileError::BlankName)), "{blank:?}");
    assert_eq!(files_at_the_root(&files), [path]);
}

#[test]
fn a_step_renamed_onto_another_step_is_refused_rather_than_written_over() {
    let files = InMemoryFiles::default();
    let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);
    let there = a_file_at(&files, "/CAO/Bride.STEP", ANOTHER_STEP);

    let moved = rename_part(&files, &files, &path, "bride");

    assert!(
        matches!(&moved, Err(PartFileError::NameTaken(taken)) if taken == Path::new("/CAO/bride.step")),
        "{moved:?}",
    );
    assert_eq!(
        [&path, &there].map(|at| files.read(at).expect("reads")),
        [A_STEP, ANOTHER_STEP],
        "the STEP that was to be renamed, then the one that bears the name",
    );
}

#[test]
fn a_step_takes_a_name_a_part_bears_beside_it() {
    let (files, part) = library_with("Bride");
    let archive = files.read(&part).expect("reads");
    let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);

    rename_part(&files, &files, &path, "Bride").expect("the STEP is renamed");

    assert_eq!(names_listed_at_the_root(&files), ["Bride", "Bride.step"]);
    assert_eq!(
        files.read(&part).expect("reads"),
        archive,
        "the part of that name was written over",
    );
}

#[test]
fn a_step_renamed_to_the_name_it_has_stays_and_in_another_case_follows() {
    let files = InMemoryFiles::default();
    let path = a_file_at(&files, "/CAO/Bracket.STEP", A_STEP);

    let same = rename_part(&files, &files, &path, "Bracket").expect("nothing to do");
    let once_the_same = files_at_the_root(&files);
    let other_case = rename_part(&files, &files, &path, "bracket").expect("the STEP is renamed");

    assert_eq!((&same, once_the_same), (&path, vec![path.clone()]));
    assert_eq!(other_case, PathBuf::from("/CAO/bracket.STEP"));
    assert_eq!(files_at_the_root(&files), std::slice::from_ref(&other_case));
    assert_eq!(files.read(&other_case).expect("reads"), A_STEP);
}

#[test]
fn a_step_renamed_in_another_case_onto_another_step_is_refused() {
    let files = InMemoryFiles::default();
    let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);
    let there = a_file_at(&files, "/CAO/Bracket.step", ANOTHER_STEP);

    let moved = rename_part(&files, &files, &path, "Bracket");

    assert!(
        matches!(&moved, Err(PartFileError::NameTaken(taken)) if *taken == there),
        "{moved:?}, leaving {:?}",
        files_at_the_root(&files),
    );
    assert_eq!(
        [&path, &there].map(|at| files.read(at).expect("reads")),
        [A_STEP, ANOTHER_STEP],
        "the STEP that was to be renamed, then the one that bears the name",
    );
}

#[test]
fn a_part_renamed_in_another_case_onto_another_part_is_refused() {
    let (files, path) = library_with("bracket");
    let (_, there) = PartDocument::create_in(
        &files,
        Path::new("/CAO"),
        "Bracket",
        at("2026-03-04T10:00:00Z"),
    )
    .expect("the part is written");
    let archives = [&path, &there].map(|at| files.read(at).expect("reads"));

    let moved = rename_part(&files, &files, &path, "Bracket");

    assert!(
        matches!(&moved, Err(PartFileError::NameTaken(taken)) if *taken == there),
        "{moved:?}, leaving {:?}",
        files_at_the_root(&files),
    );
    assert_eq!(
        [&path, &there].map(|at| files.read(at).expect("reads")),
        archives,
        "the part that was to be renamed, then the one that bears the name",
    );
}

#[test]
fn a_file_given_the_name_its_field_starts_from_is_left_as_it_is() {
    let (written, part) = library_with("bracket");
    let archive = written.read(&part).expect("reads");
    let named = [
        ("/CAO/bracket (1).step", A_STEP),
        ("/CAO/plate v2.1.step", A_STEP),
        ("/CAO/bracket.step.step", A_STEP),
        ("/CAO/bracket (1).lpart", &archive),
        ("/CAO/plate v2.1.lpart", &archive),
    ];

    let left = named.map(|(path, bytes)| {
        let files = InMemoryFiles::default();
        let path = a_file_at(&files, path, bytes);
        let starts_from = library::name_to_retype(&path);
        let moved = rename_part(&files, &files, &path, &starts_from)
            .unwrap_or_else(|err| panic!("{} is refused its own name: {err:?}", path.display()));
        let untouched = files.read(&path).is_ok_and(|held| held == bytes);
        (moved, files_at_the_root(&files), untouched)
    });

    assert_eq!(
        left,
        named.map(|(path, _)| (PathBuf::from(path), vec![PathBuf::from(path)], true)),
        "(where each file is said to be, the files there are, whether it holds what it held)",
    );
}

#[test]
fn a_step_s_own_extension_typed_after_its_new_name_is_not_doubled() {
    let typed_for = [
        ("bracket.step", "Bride.step", "Bride.step"),
        ("bracket.step", "Bride.STEP", "Bride.step"),
        ("BRACKET.STP", "Bride.stp", "Bride.STP"),
        ("bracket.step", "Bride 2.1.step", "Bride 2_1.step"),
        ("bracket.step", "bracket.step", "bracket.step"),
        ("bracket.step", "Bride.stp", "Bride_stp.step"),
        ("bracket.step", "Footstep", "Footstep.step"),
        ("bracket.step", "Ø 120", "Ø 120.step"),
    ];

    let renamed = typed_for.map(|(file, typed, _)| {
        let files = InMemoryFiles::default();
        let path = a_file_at(&files, &format!("/CAO/{file}"), A_STEP);
        rename_part(&files, &files, &path, typed)
            .unwrap_or_else(|err| panic!("{file} is not renamed {typed:?}: {err:?}"));
        (file, typed, names_listed_at_the_root(&files))
    });

    assert_eq!(
        renamed,
        typed_for.map(|(file, typed, name)| (file, typed, vec![name.to_owned()])),
        "(the file, what is typed for it, what the library then lists)",
    );
}

#[test]
fn an_extension_typed_after_a_part_s_new_name_stays_a_piece_of_the_name() {
    for (typed, renamed) in [
        ("Bride.lpart", "/CAO/Bride_lpart.lpart"),
        ("Bride.step", "/CAO/Bride_step.lpart"),
    ] {
        let (files, path) = library_with("Support");

        let moved = rename_part(&files, &files, &path, typed)
            .unwrap_or_else(|err| panic!("the part is not renamed {typed:?}: {err:?}"));

        assert_eq!(moved, PathBuf::from(renamed), "once {typed:?} was typed");
    }
}

#[test]
fn a_step_moved_into_a_folder_is_listed_there_with_the_bytes_it_held() {
    let files = InMemoryFiles::default();
    let path = a_file_at(&files, "/CAO/bracket.STEP", A_STEP);
    let brides = create_folder(&files, Path::new("/CAO"), "Brides").expect("the folder is made");

    let moved = move_part(&files, &path, &brides).expect("the STEP is moved");

    assert_eq!(files.read(&moved).expect("reads"), A_STEP);
    let library = library::read(&files, Path::new("/CAO")).expect("reads");
    assert!(library.parts.is_empty(), "{library:?}");
    assert_eq!(
        library.folders[0].parts,
        [library::Part {
            path: "/CAO/Brides/bracket.STEP".into(),
            name: "bracket.STEP".into(),
        }],
    );
}

#[test]
fn a_step_thrown_away_is_gone_from_the_library_and_the_part_beside_it_stays() {
    let (files, _) = library_with("bracket");
    let path = a_file_at(&files, "/CAO/bracket.step", A_STEP);
    let before = names_listed_at_the_root(&files);

    discard(&files, &path).expect("the STEP is thrown away");

    assert_eq!(
        [before, names_listed_at_the_root(&files)],
        [
            vec!["bracket".to_owned(), "bracket.step".to_owned()],
            vec!["bracket".to_owned()],
        ],
        "what the library lists before, then after",
    );
}
