//! A B-spline surface a STEP file writes badly is malformed, by its number, and
//! no way of writing one badly makes the reader panic.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! bullets on files no exporter means to write.
//! - a weight of nought, a wrong count: malformed, by the number of the
//!   surface; and so are knots that do not grow —
//!   `a_patch_whose_weights_counts_or_knots_do_not_hold_together_is_malformed`
//! - no broken file panics: every value of a patch's entity taken away or
//!   written as something else — `no_patch_written_badly_panics`

mod patches;

use larissa_solid::brep::Declined;
use larissa_solid::step::{self, Unread};

use patches::draft::Unit;
use patches::{bulging_box, line_of, rounded_box, surface_under, the_round};

#[test]
fn a_patch_whose_weights_counts_or_knots_do_not_hold_together_is_malformed() {
    let plain = bulging_box();
    let round = rounded_box(Unit::Millimetres, &the_round());
    let half = format!("{:?}", std::f64::consts::FRAC_1_SQRT_2);
    let weights = format!("((1.0,1.0),({half},{half}),(1.0,1.0))");
    for (what, text, name, from, to) in [
        (
            "a weight of nought",
            &round,
            "Round",
            &*weights,
            "((1.0,1.0),(0.,0.7),(1.0,1.0))",
        ),
        (
            "a weight under nought",
            &round,
            "Round",
            &weights,
            "((1.0,1.0),(-0.7,0.7),(1.0,1.0))",
        ),
        (
            "a weight past any number",
            &round,
            "Round",
            &weights,
            "((1.0,1.0),(1.E400,0.7),(1.0,1.0))",
        ),
        (
            "a weight missing",
            &round,
            "Round",
            &weights,
            "((1.0,1.0),(0.7),(1.0,1.0))",
        ),
        (
            "a row of weights missing",
            &round,
            "Round",
            &weights,
            "((1.0,1.0),(1.0,1.0))",
        ),
        (
            "a knot counted once too few",
            &plain,
            "Top",
            "(3,3),(3,3)",
            "(3,2),(3,3)",
        ),
        (
            "a knot counted once too many",
            &plain,
            "Top",
            "(3,3),(3,3)",
            "(3,3),(4,3)",
        ),
        (
            "a knot counted no time",
            &plain,
            "Top",
            "(3,3),(3,3)",
            "(3,3,0),(3,3)",
        ),
        (
            "more counts than a machine holds",
            &plain,
            "Top",
            "(3,3),(3,3)",
            "(18446744073709551616,3),(3,3)",
        ),
        (
            "a count for a knot not there",
            &plain,
            "Top",
            "(3,3),(3,3)",
            "(3,2,1),(3,3)",
        ),
        ("a degree of nought", &plain, "Top", "('',2,2,", "('',0,2,"),
        (
            "a degree past its poles",
            &plain,
            "Top",
            "('',2,2,",
            "('',2,3,",
        ),
        (
            "more degrees than a machine holds",
            &plain,
            "Top",
            "('',2,2,",
            "('',2,18446744073709551616,",
        ),
        (
            "knots running back",
            &plain,
            "Top",
            "(0.0,1.0),(0.0,1.0)",
            "(1.0,0.0),(0.0,1.0)",
        ),
        (
            "knots standing still",
            &plain,
            "Top",
            "(0.0,1.0),(0.0,1.0)",
            "(0.0,1.0),(1.0,1.0)",
        ),
        (
            "a knot past any number",
            &plain,
            "Top",
            "(0.0,1.0),(0.0,1.0)",
            "(0.0,1.E400),(0.0,1.0)",
        ),
    ] {
        let surface = surface_under(text, name);
        let line = line_of(text, surface);
        let broken = line.replacen(from, to, 1);
        assert_ne!(broken, line, "{what} is not written: {line}");

        let unread = step::read(&text.replace(line, &broken), 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::Malformed {
                entity: Some(surface)
            }),
            "{what}"
        );
    }

    let surface = surface_under(&plain, "Top");
    let line = line_of(&plain, surface);
    let (head, rest) = line.split_once(",(#").expect("the rows of poles follow");
    let (_, short) = rest.split_once(',').expect("a second pole");
    let ragged = format!("{head},({short}");
    assert_eq!(
        step::read(&plain.replace(line, &ragged), 1.0).err(),
        Some(Unread::Malformed {
            entity: Some(surface)
        }),
        "a row of poles one short of the others: {ragged}"
    );
}

/// Where each value of a record opens and closes, its lists' own values
/// besides.
fn values(record: &str) -> Vec<std::ops::Range<usize>> {
    let (mut opened, mut found) = (Vec::new(), Vec::new());
    for (at, character) in record.char_indices() {
        match character {
            '(' => opened.push(at + 1),
            ',' | ')' => {
                let Some(from) = opened.pop() else { continue };
                found.push(from..at);
                if character == ',' {
                    opened.push(at + 1);
                }
            }
            _ => {}
        }
    }
    found
}

/// Whatever is written there the file opens or is declined; what is held is
/// that the reader did not panic, which it would say by `Declined::Panicked`.
#[test]
fn no_patch_written_badly_panics() {
    let written = [
        (bulging_box(), "Top"),
        (rounded_box(Unit::Millimetres, &the_round()), "Round"),
    ];
    let mut tried = 0;
    for (text, name) in &written {
        let surface = surface_under(text, name);
        let line = line_of(text, surface);
        let itself = format!("#{surface}");
        for at in values(line) {
            for other in [
                "", "$", "()", "-1", "0", "1.E308", "1.E400", "#999999", &itself,
            ] {
                let broken = format!("{}{other}{}", &line[..at.start], &line[at.end..]);
                let read = step::read(&text.replace(line, &broken), 1.0);
                tried += 1;
                assert!(
                    !matches!(read, Err(Unread::Declined(Declined::Panicked))),
                    "the reader panics on {broken}"
                );
            }
        }
        for cut in [line.len() / 4, line.len() / 2, line.len() - 3] {
            let cut = text.replace(line, &line[..cut]);
            assert!(
                step::read(&cut, 1.0).is_err(),
                "a file whose patch is cut short opens"
            );
        }
    }
    assert!(tried > 300, "only {tried} ways to write a patch badly");
}
