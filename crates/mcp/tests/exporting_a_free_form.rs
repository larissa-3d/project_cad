//! A model exports a part read from a STEP file whose faces lie on B-spline
//! surfaces: it is refused for that surface, and its triangles are written.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; this is what a model
//! is told.
//! - found in review: `export_step` says a surface is not written yet, no curve
//!   that is not fitted, and names the export that works, which does —
//!   `a_free_form_face_is_refused_in_step_for_its_surface_and_written_in_stl`

mod a_model_at_work;
#[path = "../../solid/tests/patches/mod.rs"]
mod patches;

use std::path::Path;

use a_model_at_work::imports::{THE_STEP_FILE, beside_a_file, names_no_case, read};
use larissa_part::Files;
use larissa_solid::stl;
use serde_json::json;

#[test]
fn a_free_form_face_is_refused_in_step_for_its_surface_and_written_in_stl() {
    let (step, stl) = ("/exports/bulge.step", "/exports/bulge.stl");
    let mut model = beside_a_file(THE_STEP_FILE, patches::bulging_box().as_bytes());
    model.done("open_part", json!({"path": THE_STEP_FILE}));

    let said = model.refused("export_step", json!({"path": step}));

    names_no_case(&said);
    assert!(!model.disk.exists(Path::new(step)), "a file was written");
    assert!(
        said.contains("surface") && said.contains("export_stl") && !said.contains("curve"),
        "{said}"
    );
    model.done("export_stl", json!({"path": stl}));
    let volume = (stl::read(&read(&model, stl), 1.0).expect("the triangles are read")).volume();
    assert!(
        (volume - patches::BULGING_BOX_VOLUME).abs() <= 0.01 * volume,
        "the triangles enclose {volume}"
    );
}
