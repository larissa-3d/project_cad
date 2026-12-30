//! What app · wording/export.rs is held to.
//!
//! Closes #580.
//! - a body the triangles cannot cover at the level asked is not written, and
//!   the message says so — the message says nothing was written and names
//!   the level found to fit —
//!   `an_export_the_triangles_cannot_cover_says_nothing_was_written_and_names_the_level_that_fits`;
//!   or that none does —
//!   `an_export_no_level_covers_says_nothing_was_written_and_that_no_level_fits`
//!
//! Closes #581.
//! - a part on the flats is refused: the message says no STEP was written and
//!   that the part's surfaces are not exact — the flats are gone (#579), and
//!   what is refused so since is a drawing clipped behind a plane, made of
//!   facets and of no exact surface —
//!   `a_body_of_no_exact_surface_is_told_no_step_is_written_because_it_is_not_exact`
//!
//! Closes #1329 — the whole transcription is in
//! `crates/solid/tests/a_step_solid_with_no_face_is_refused_read_or_written.rs`;
//! this is the sentence the interface says for the export of an empty part.
//! - Writing: exporting a body with no face is refused with its own reason: no
//!   STEP was written, the part holding no matter —
//!   `a_part_holding_no_matter_is_told_no_step_is_written_because_it_holds_none`
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; this is the sentence
//! the interface says for the export of a part with a free-form face.
//! - found in review: it is a surface of the part that is not written yet, and
//!   no curve that is not fitted — no test: #1469 writes the surface
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is the sentence the interface keeps for a free form.
//! - It is exported to STEP: a B-spline surface is written, so that only an
//!   edge along a B-spline is still told of —
//!   `a_part_with_a_free_form_edge_is_told_it_is_an_edge_that_is_not_written`

use larissa_prefs::Command;

use super::*;
use crate::lang::Catalogue;
use crate::wording::command::label;

const LEVELS: [Command; 3] = [
    Command::ExportStlCoarse,
    Command::ExportStlNormal,
    Command::ExportStlFine,
];

#[test]
fn an_export_the_triangles_cannot_cover_says_nothing_was_written_and_names_the_level_that_fits() {
    let lang = Catalogue::french();

    for asked in LEVELS {
        for fits in LEVELS.into_iter().filter(|level| *level != asked) {
            let said = uncovered(&lang, asked, Some(fits));

            assert!(
                said.contains("n'a pas été écrit"),
                "the reader is told no file was written: {said}",
            );
            assert!(
                said.contains(&format!("« {} »", label(&lang, fits))),
                "asked {asked:?}, the reader is told {fits:?} fits: {said}",
            );
        }
    }
}

#[test]
fn an_export_no_level_covers_says_nothing_was_written_and_that_no_level_fits() {
    let lang = Catalogue::french();

    for asked in LEVELS {
        let said = uncovered(&lang, asked, None);

        assert!(
            said.contains("n'a pas été écrit"),
            "the reader is told no file was written: {said}",
        );
        for other in LEVELS.into_iter().filter(|level| *level != asked) {
            assert!(
                !said.contains(&format!("« {} »", label(&lang, other))),
                "asked {asked:?}, no level fits and {other:?} is suggested: {said}",
            );
        }
        assert!(
            LEVELS
                .into_iter()
                .filter(|level| *level != asked)
                .all(|fits| uncovered(&lang, asked, Some(fits)) != said),
            "that no level fits reads as a level suggested: {said}",
        );
    }
}

#[test]
fn a_body_of_no_exact_surface_is_told_no_step_is_written_because_it_is_not_exact() {
    let said = unwritten(&Catalogue::french(), Unwritten::Faceted);

    assert!(
        said.contains("n'a pas été écrit"),
        "the reader is told no file was written: {said}",
    );
    assert!(
        said.contains("STEP"),
        "the reader is told which export: {said}"
    );
    assert!(
        said.contains("exact"),
        "the reader is told the body is not exact: {said}",
    );
}

#[test]
fn a_part_holding_no_matter_is_told_no_step_is_written_because_it_holds_none() {
    let said = unwritten(&Catalogue::french(), Unwritten::Empty);

    assert_eq!(
        said,
        "Le fichier STEP n'a pas été écrit : la pièce ne contient pas de matière."
    );
}

#[test]
fn a_part_with_a_free_form_edge_is_told_it_is_an_edge_that_is_not_written() {
    let said = unwritten(&Catalogue::french(), Unwritten::FreeForm);

    for told in ["STEP", "n'a pas été écrit", "arête", "STL"] {
        assert!(said.contains(told), "the reader is not told {told}: {said}");
    }
    assert!(
        !said.contains("surface") && !said.contains("export."),
        "the reader is told of a surface, which is written, or shown a key: {said}"
    );
}
