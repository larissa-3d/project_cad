//! A step the kernel built though a surface of it leans so little off square or
//! parallel that a change too small to see may change it: the application marks
//! it with a yellow alert, a model reads a note `built_on_a_hair` with its
//! `step` and the `degrees`.
//!
//! The case is the one `the_exact_kernel_cuts_at_a_slant.rs` holds in
//! `larissa_part`: a shaft 20 across, cut by a slice turned a hundredth of a
//! degree.
//!
//! - noted once, by the command that built it —
//!   `a_slice_turned_a_hundredth_of_a_degree_is_noted_once`
//! - with `harmless`, true under a millionth of a degree: no one means a lean so
//!   small, which is the rounding of a drawing settled and shifts nothing one
//!   could measure — `a_lean_too_small_to_be_meant_is_said_harmless`; false for
//!   the hundredth above
//! - no note at all for a lean the kernel itself reads as none, about 3e-8 of a
//!   degree (#1422), as the solver leaves one —
//!   `a_lean_the_kernel_reads_as_none_is_not_noted`

mod a_model_at_work;

use a_model_at_work::matter::{circle, rectangle};
use a_model_at_work::{Model, line, notes_of};
use serde_json::{Value, json};

#[test]
fn a_slice_turned_a_hundredth_of_a_degree_is_noted_once() {
    let mut model = Model::with_a_sketch();
    circle(&mut model, 1, (0.0, 0.0), 10.0);
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 30.0, "mode": "add"}),
    );
    model.done("start_sketch", json!({"plane": "xz"}));
    rectangle(&mut model, 2, (-20.0, 0.0), (20.0, 40.0));

    let report = model.done(
        "revolve",
        json!({"sketch": 2, "axis": "x axis", "angle": 0.01, "mode": "cut"}),
    );

    let notes = notes_of(&report);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "built_on_a_hair", "{notes:?}");
    assert_eq!(notes[0]["step"], 6, "{notes:?}");
    let degrees = notes[0]["degrees"].as_f64().expect("the lean");
    assert!((degrees - 0.01).abs() < 1e-9, "{notes:?}");
    assert_eq!(notes[0]["harmless"], false, "{notes:?}");

    let after = model.done("draw_line", line((100.0, 0.0), (130.0, 0.0)));
    assert!(after.notes.is_empty(), "noted again: {:?}", after.notes);
}

/// A block 80 by 60 by 50 bored along its first way, one of its corners drawn
/// `off` millimetres aside: the notes of the bore.
fn bored_with_a_corner_off_by(off: f64) -> Vec<Value> {
    let mut model = Model::with_a_sketch();
    let corners = [(0.0, 0.0), (80.0, 0.0), (80.0 + off, 60.0), (0.0, 60.0)];
    for (rank, from) in corners.into_iter().enumerate() {
        model.done("draw_line", line(from, corners[(rank + 1) % 4]));
    }
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 50.0, "mode": "add"}),
    );
    model.done("start_sketch", json!({"plane": "yz"}));
    circle(&mut model, 2, (30.0, 25.0), 5.0);

    let report = model.done(
        "extrude",
        json!({"sketch": 2, "distance": 90.0, "mode": "cut"}),
    );
    notes_of(&report)
}

#[test]
fn a_lean_too_small_to_be_meant_is_said_harmless() {
    let notes = bored_with_a_corner_off_by(4e-7);

    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "built_on_a_hair", "{notes:?}");
    let degrees = notes[0]["degrees"].as_f64().expect("the lean");
    let drawn = (4e-7_f64 / 60.0).to_degrees();
    assert!((degrees - drawn).abs() < 1e-3 * drawn, "{notes:?}");
    assert_eq!(notes[0]["harmless"], true, "{notes:?}");
}

#[test]
fn a_lean_the_kernel_reads_as_none_is_not_noted() {
    let notes = bored_with_a_corner_off_by(1e-10);

    assert!(notes.is_empty(), "{notes:?}");
}
