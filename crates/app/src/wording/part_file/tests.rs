//! What app · wording/part_file.rs is held to.
//!
//! Closes #1148 — the whole transcription is in
//! `crates/part/tests/a_part_is_saved_as_lpart.rs`; this is the sentence the
//! interface says for a file refused by its extension.
//! - found in review: a file refused for its extension is named by its path,
//!   as every fate of the disk is —
//!   `a_file_refused_for_its_extension_names_its_path`

use std::collections::BTreeSet;

use super::*;

#[test]
fn an_archive_missing_an_entry_says_which_one_is_missing() {
    let said = say(
        &Catalogue::french(),
        &PartFileError::MissingEntry("piece.json".into()),
    );

    assert!(
        said.contains("piece.json"),
        "the reader is told which entry is missing: {said}",
    );
}

#[test]
fn a_part_named_with_blanks_alone_is_told_what_it_is_missing() {
    let said = say(&Catalogue::french(), &PartFileError::BlankName);

    assert!(
        said.contains("nom"),
        "the reader is told a name is wanted: {said}"
    );
}

#[test]
fn a_name_already_taken_names_it_rather_than_the_whole_road_to_it() {
    let said = say(
        &Catalogue::french(),
        &PartFileError::NameTaken("/CAO/drafts/Bride.lpart".into()),
    );

    assert!(said.contains("Bride"), "{said}");
    assert!(
        !said.contains("/CAO/drafts"),
        "the reader is shown a path where a name was enough: {said}",
    );
}

#[test]
fn a_part_from_a_later_schema_says_which_version_wrote_it() {
    let said = say(&Catalogue::french(), &PartFileError::UnsupportedVersion(2));

    assert!(
        said.contains("v2"),
        "the reader is told which version wrote the part: {said}",
    );
}

#[test]
fn every_fate_the_disk_reports_names_the_path_and_reads_differently() {
    let fates = [
        FileError::Absent("/parts/a.lpart".into()),
        FileError::Refused("/parts/a.lpart".into()),
        FileError::Interrupted("/parts/a.lpart".into()),
    ];

    let lang = Catalogue::french();
    let said: BTreeSet<String> = fates
        .into_iter()
        .map(|fate| say(&lang, &PartFileError::File(fate)))
        .inspect(|said| assert!(said.contains("/parts/a.lpart"), "{said}"))
        .collect();

    assert_eq!(
        said.len(),
        3,
        "two fates of the disk read the same: {said:?}"
    );
}

#[test]
fn a_file_refused_for_its_extension_names_its_path() {
    let said = say(
        &Catalogue::french(),
        &PartFileError::UnsupportedExtension("/parts/Support.zip".into()),
    );

    assert!(
        said.contains("/parts/Support.zip"),
        "the reader is not told which file was refused: {said}",
    );
}

#[test]
fn a_file_that_is_not_a_part_archive_says_so_instead_of_showing_the_zip_error() {
    use larissa_part::Files as _;

    let files = larissa_part::InMemoryFiles::default();
    let path = std::path::Path::new("/parts/a.lpart");
    files
        .write(path, b"PK\x03\x04 and nothing behind it")
        .expect("the file is written");

    let error = larissa_part::PartDocument::load(&files, path).expect_err("not an archive");

    assert!(
        matches!(error, PartFileError::Archive(_)),
        "the guard in PartDocument::load changed and this no longer reaches the zip: {error:?}",
    );
    let lang = Catalogue::french();
    assert_ne!(
        say(&lang, &error),
        error.to_string(),
        "the reader is shown what the zip library said",
    );
    assert!(
        say(&lang, &error).contains("archive"),
        "{}",
        say(&lang, &error)
    );
}

#[test]
fn contents_that_are_not_readable_json_say_so_without_the_words_of_the_parser() {
    let broken = serde_json::from_str::<u32>("not json at all").expect_err("a parse error");

    let said = say(&Catalogue::french(), &PartFileError::Json(broken));

    assert!(
        said.contains("pièce"),
        "the reader is told it is the part that failed: {said}",
    );
    assert!(
        !said.contains("expected"),
        "the reader is shown what the parser said: {said}",
    );
}
