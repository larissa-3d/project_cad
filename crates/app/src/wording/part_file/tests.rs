//! What app · wording/part_file.rs is held to.
//!
//! Closes #1148 — the whole transcription is in
//! `crates/part/tests/a_part_is_saved_as_lpart.rs`; this is the sentence the
//! interface says for a file refused by its extension.
//! - found in review: a file refused for its extension is named by its path,
//!   as every fate of the disk is —
//!   `a_file_refused_for_its_extension_names_its_path`
//!
//! Closes #1185 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_step.rs`; this is the sentence the
//! interface says for a STEP the reader declines at a face.
//! - A STEP with a B-spline face is declined, and the message names the face —
//!   the sentence gives the face's number in the file, its name, and the
//!   keyword of the surface it stands on —
//!   `a_step_declined_at_a_face_is_told_by_the_face_s_number_name_and_surface`;
//!   a face the file leaves unnamed is told by its number and its surface
//!   alone, with no empty name quoted —
//!   `a_step_declined_at_a_face_of_no_name_is_told_by_its_number_and_surface`
//! - found on the way: every other way the reader declines a file reaches the
//!   user through the same arm, and each is told apart from the others,
//!   naming what the reader stopped at —
//!   `every_other_way_a_step_file_is_declined_is_told_apart_naming_what_it_stops_at`
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; this is the sentence the
//! interface says for an STL file the reader refuses.
//! - A file with a corrupt header is refused with a named error — each of the
//!   reader's cases is told in a sentence of its own, carrying the length,
//!   the count, the line or the facet the reader names, and none is the
//!   sentence of a part whose content could not be processed —
//!   `every_way_an_stl_file_is_refused_is_told_apart_carrying_its_number`
//!
//! Closes #1215 — the whole transcription is in
//! `crates/solid/tests/a_step_file_of_several_solids.rs`; this is the sentence
//! the interface says for a STEP whose placement is not read.
//! - A placement form the reader cannot read is declined, for a file of one
//!   solid too, so the sentence counts no solids —
//!   `a_step_of_solids_moved_into_place_is_told_it_is_the_placement_that_is_not_read`
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is the sentence the interface says for a STEP refused by its corners.
//! - A file whose corners are past the cap is refused on opening, with a
//!   reason of its own: it names the corner by an edge that ends there —
//!   `a_step_refused_for_a_corner_is_told_which_edge_the_corner_ends`; told
//!   apart, the three naming one edge, from an edge off its faces and from a
//!   trim off its corner —
//!   `every_other_way_a_step_file_is_declined_is_told_apart_naming_what_it_stops_at`
//!
//! Closes #1329 — the whole transcription is in
//! `crates/solid/tests/a_step_solid_with_no_face_is_refused_read_or_written.rs`;
//! this is the sentence the interface says for a STEP of an empty solid.
//! - Reading: a solid whose `CLOSED_SHELL` lists no face is refused by a reason
//!   of its own, said in French in the window like the others: the solid is
//!   empty, by the number of its shell —
//!   `a_step_of_a_solid_with_no_face_is_told_which_shell_is_empty`; told apart
//!   from every other —
//!   `every_other_way_a_step_file_is_declined_is_told_apart_naming_what_it_stops_at`
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! sentences the interface says.
//! - What the application says of the surfaces it reads is true again: where it
//!   lists them, the B-spline surfaces are among them —
//!   `the_surfaces_the_kernel_is_said_to_read_hold_the_b_splines`
//! - A patch the kernel cannot hold is declined by name, with the face and the
//!   reason — each of the five reasons is a sentence of its own, naming the
//!   face by its number and its name, or by its number alone —
//!   `a_step_declined_for_a_patch_is_told_which_face_and_what_is_wrong_with_it`

use std::collections::BTreeSet;

use larissa_solid::Declined;
use larissa_solid::step::{PatchFlaw, Unread};
use larissa_solid::stl;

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

fn declined(unread: Unread) -> String {
    say(&Catalogue::french(), &PartFileError::Unread(unread))
}

#[test]
fn a_step_declined_at_a_face_is_told_by_the_face_s_number_name_and_surface() {
    let said = declined(Unread::UnheldSurface {
        face: 88,
        name: "Top".into(),
        keyword: "B_SPLINE_SURFACE_WITH_KNOTS".into(),
    });

    for told in ["#88", "« Top »", "B_SPLINE_SURFACE_WITH_KNOTS"] {
        assert!(said.contains(told), "the reader is not told {told}: {said}");
    }
    for held in ["plans", "cylindres", "cônes", "sphères", "tores"] {
        assert!(
            said.contains(held),
            "the reader is not told the kernel holds {held}: {said}"
        );
    }
}

#[test]
fn a_step_declined_at_a_face_of_no_name_is_told_by_its_number_and_surface() {
    let said = declined(Unread::UnheldSurface {
        face: 88,
        name: String::new(),
        keyword: "B_SPLINE_SURFACE_WITH_KNOTS".into(),
    });

    for told in ["#88", "B_SPLINE_SURFACE_WITH_KNOTS"] {
        assert!(said.contains(told), "the reader is not told {told}: {said}");
    }
    assert!(
        !said.contains("« »") && !said.contains("«»"),
        "the reader is shown an empty name: {said}"
    );
}

#[test]
fn the_surfaces_the_kernel_is_said_to_read_hold_the_b_splines() {
    for name in ["Top", ""] {
        let said = declined(Unread::UnheldSurface {
            face: 88,
            name: name.into(),
            keyword: "OFFSET_SURFACE".into(),
        });

        for held in [
            "plans",
            "cylindres",
            "cônes",
            "sphères",
            "tores",
            "B-spline",
        ] {
            assert!(
                said.contains(held),
                "the reader is not told the kernel holds {held}: {said}"
            );
        }
    }
}

#[test]
fn a_step_declined_for_a_patch_is_told_which_face_and_what_is_wrong_with_it() {
    let flaws = [
        PatchFlaw::Closed,
        PatchFlaw::Creased,
        PatchFlaw::Folded,
        PatchFlaw::Pointed,
        PatchFlaw::Costly,
    ];
    let mut told = BTreeSet::from([declined(Unread::Declined(Declined::Unsupported))]);
    for name in ["Top", ""] {
        for why in flaws {
            let said = declined(Unread::UnheldPatch {
                face: 88,
                name: name.into(),
                why,
            });
            assert!(
                !said.contains("part_file.") && !said.contains(&format!("{why:?}")),
                "{why:?} is told by a key or by a word of the code: {said}"
            );
            assert!(
                said.contains("#88"),
                "{why:?} does not name the face by its number: {said}"
            );
            assert_eq!(
                said.contains("« Top »"),
                !name.is_empty(),
                "{why:?} on a face named {name:?}: {said}"
            );
            assert!(
                !said.contains("« »") && !said.contains("«»"),
                "the reader is shown an empty name: {said}"
            );
            told.insert(said);
        }
    }

    assert_eq!(
        told.len(),
        11,
        "two flaws of a patch read the same, or as a solid not built: {told:?}"
    );
}

#[test]
fn a_step_of_solids_moved_into_place_is_told_it_is_the_placement_that_is_not_read() {
    let said = declined(Unread::PlacedSolids);

    assert_eq!(
        said,
        "Ce fichier STEP place un solide d'une façon qui n'est pas encore lue : \
         il ne peut donc pas être ouvert."
    );
}

#[test]
fn a_step_refused_for_a_corner_is_told_which_edge_the_corner_ends() {
    let said = declined(Unread::CornerOffItsEdges { edge: 94 });

    assert_eq!(
        said,
        "Le sommet au bout de l'arête #94 de ce fichier STEP en est trop éloigné : \
         le solide ne se ferme pas à cet endroit."
    );
}

#[test]
fn a_step_of_a_solid_with_no_face_is_told_which_shell_is_empty() {
    let said = declined(Unread::EmptyShell { shell: 166 });

    assert_eq!(
        said,
        "Le solide que décrit ce fichier STEP est vide : sa coque #166 n'a aucune face."
    );
}

#[test]
fn every_other_way_a_step_file_is_declined_is_told_apart_naming_what_it_stops_at() {
    let ways: [(Unread, &[&str]); 12] = [
        (Unread::Malformed { entity: Some(12) }, &["#12"]),
        (Unread::Malformed { entity: None }, &[]),
        (Unread::NoSolid, &[]),
        (Unread::PlacedSolids, &["place"]),
        (
            Unread::Unheld {
                entity: 31,
                keyword: "TRIMMED_CURVE".into(),
            },
            &["#31", "TRIMMED_CURVE"],
        ),
        (Unread::UnheldUnit { entity: 431 }, &["#431"]),
        (Unread::EdgeOffItsFaces { edge: 585 }, &["#585"]),
        (Unread::TrimOffItsVertex { edge: 585 }, &["#585"]),
        (Unread::CornerOffItsEdges { edge: 585 }, &["#585"]),
        (Unread::FaceInsideOut { face: 17 }, &["#17"]),
        (Unread::EmptyShell { shell: 166 }, &["#166"]),
        (Unread::Declined(Declined::Unsupported), &[]),
    ];

    let mut said: BTreeSet<String> = BTreeSet::from([declined(Unread::UnheldSurface {
        face: 88,
        name: "Top".into(),
        keyword: "B_SPLINE_SURFACE_WITH_KNOTS".into(),
    })]);
    for (unread, told) in ways {
        let sentence = declined(unread.clone());
        assert!(
            !sentence.starts_with("part_file."),
            "{unread:?} is told by a key the catalogue does not hold: {sentence}"
        );
        for each in told {
            assert!(
                sentence.contains(each),
                "{unread:?} does not tell the reader {each}: {sentence}"
            );
        }
        said.insert(sentence);
    }

    assert_eq!(
        said.len(),
        13,
        "two ways a STEP file is declined read the same: {said:?}"
    );
}

fn refused(unread: stl::Unread) -> String {
    say(&Catalogue::french(), &PartFileError::UnreadStl(unread))
}

#[test]
fn every_way_an_stl_file_is_refused_is_told_apart_carrying_its_number() {
    let lang = Catalogue::french();
    let ways: [(stl::Unread, &[&str]); 5] = [
        (stl::Unread::TooShort { length: 61 }, &["61"]),
        (
            stl::Unread::CountOffItsLength {
                count: 12,
                length: 664,
            },
            &["12", "664"],
        ),
        (stl::Unread::Unfinished, &[]),
        (stl::Unread::UnreadLine { line: 27 }, &["27"]),
        (stl::Unread::NotFinite { facet: 41 }, &["41"]),
    ];

    let mut said = BTreeSet::new();
    for (unread, told) in ways {
        let sentence = refused(unread);
        assert_ne!(
            sentence,
            lang.t("part_file.json_unreadable"),
            "{unread:?} is told as a part whose content could not be processed",
        );
        assert!(
            !sentence.starts_with("part_file."),
            "{unread:?} is told by a key the catalogue does not hold: {sentence}"
        );
        for each in told {
            assert!(
                sentence.contains(each),
                "{unread:?} does not tell the reader {each}: {sentence}"
            );
        }
        said.insert(sentence);
    }

    assert_eq!(
        said.len(),
        5,
        "two ways an STL file is refused read the same: {said:?}"
    );
}
