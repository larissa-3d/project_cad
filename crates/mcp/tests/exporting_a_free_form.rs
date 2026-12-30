//! A model exports a part read from a STEP file whose faces lie on B-spline
//! surfaces: its exact solid is written, and its triangles are.
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is a model's half.
//! - It is exported to STEP: `export_step`, which refused it for its surface
//!   until now, writes the bulging box —
//!   `a_part_with_a_free_form_face_is_written_in_step_and_in_stl`

mod a_model_at_work;
#[path = "../../solid/tests/patches/mod.rs"]
mod patches;

use a_model_at_work::imports::{THE_STEP_FILE, beside_a_file, read};
use larissa_solid::{Body, step, stl};
use serde_json::json;

#[test]
fn a_part_with_a_free_form_face_is_written_in_step_and_in_stl() {
    let (solid, triangles) = ("/exports/bulge.step", "/exports/bulge.stl");
    let mut model = beside_a_file(THE_STEP_FILE, patches::bulging_box().as_bytes());
    model.done("open_part", json!({"path": THE_STEP_FILE}));

    model.done("export_step", json!({"path": solid}));
    model.done("export_stl", json!({"path": triangles}));

    let text = String::from_utf8(read(&model, solid)).expect("a STEP file is text");
    let solids = step::read(&text, 1.0).expect("the file is read again");
    let volume: f64 = solids.iter().map(Body::volume).sum();
    assert!(
        solids.len() == 1 && (volume - patches::BULGING_BOX_VOLUME).abs() <= 1e-9 * volume,
        "the file holds {} solids of {volume} mm³",
        solids.len()
    );
    let volume =
        (stl::read(&read(&model, triangles), 1.0).expect("the triangles are read")).volume();
    assert!(
        (volume - patches::BULGING_BOX_VOLUME).abs() <= 0.01 * volume,
        "the triangles enclose {volume}"
    );
}
