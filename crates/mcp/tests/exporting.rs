//! A model writes the part out for another program, as « Exporter en STEP » and
//! « Exporter en STL » do: what it writes is what the application writes, held
//! byte for byte in `crates/app/src/export/tests.rs` by
//! `an_export_by_command_is_that_of_the_application`.
//!
//! `export_step {path, overwrite?}` writes the exact solid; `export_stl {path,
//! fineness?, overwrite?}` its triangles, `coarse`, `normal` when left out, or
//! `fine`. Both in millimetres, and answer the `path` written. Neither is a
//! step: the part, its file and what can be redone stay as they were.
//!
//! The words asserted of a refusal, which writes nothing: a file already there
//! without `overwrite: true`, `already` and `overwrite`; a path of another
//! extension, a part's among them whatever `overwrite` says, `.step` or `.stl`;
//! the very file the open reference was read from, `open`; a part with no
//! matter, `no matter`; a mesh in STEP, `export_stl`; triangles that do not
//! cover the part, `fineness` and the one that does, the first of those the
//! application suggests, or `no fineness`; nothing open, `open_part`.
//!
//! - written — `a_step_export_is_read_back_at_the_same_volume`,
//!   `an_stl_export_is_read_back_the_nearer_the_finer`,
//!   `an_export_is_in_millimetres_and_leaves_the_part_alone`,
//!   `a_reference_is_exported_whole`
//! - refusals — `a_file_already_there_is_kept_unless_overwrite`,
//!   `the_file_of_a_part_is_never_the_target`,
//!   `a_part_that_cannot_be_written_says_why`,
//!   `triangles_that_do_not_cover_the_part_name_a_fineness_that_does`,
//!   `a_write_the_disk_refuses_is_told`

mod a_model_at_work;

use std::f64::consts::PI;
use std::path::Path;

use a_model_at_work::imports::{
    THE_STEP_FILE, THE_STL_FILE, a_drawing_alone, a_step_file_open, an_stl_file_open,
    beside_a_file, names_no_case, read, the_block_in_stl, two_solids_in_step,
};
use a_model_at_work::matter::{a_block_with_a_pocket, a_rectangle, circle};
use a_model_at_work::{Model, notes_of};
use larissa_part::Files;
use larissa_solid::{Body, step, stl};
use serde_json::json;

const STEP: &str = "/exports/bracket.step";
const STL: &str = "/exports/bracket.stl";

fn step_written(model: &Model, path: &str) -> Vec<Body> {
    let text = String::from_utf8(read(model, path)).expect("a STEP is text");
    step::read(&text, 1.0).expect("the STEP file is read")
}

fn stl_written(model: &Model, path: &str) -> Body {
    stl::read(&read(model, path), 1.0).expect("the STL file is read")
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() <= 1e-6 * other.abs()
}

/// A disc of that radius, 10 high.
fn a_disc(radius: f64) -> Model {
    let mut model = Model::with_a_sketch();
    circle(&mut model, 1, (0.0, 0.0), radius);
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    model
}

#[test]
fn a_step_export_is_read_back_at_the_same_volume() {
    let mut model = a_block_with_a_pocket();

    let report = model.done("export_step", json!({"path": STEP}));

    assert_eq!(report.answer, Some(json!({"path": STEP})));
    assert!(notes_of(&report).is_empty(), "{report:?}");
    let bodies = step_written(&model, STEP);
    assert_eq!(bodies.len(), 1);
    assert!(near(bodies[0].volume(), 12000.0 - PI * 25.0 * 4.0));
    assert!(!bodies[0].is_mesh(), "the solid is written as triangles");
}

#[test]
fn an_stl_export_is_read_back_the_nearer_the_finer() {
    let mut model = a_disc(20.0);
    let whole = PI * 400.0 * 10.0;
    let mut missing = Vec::new();
    for (fineness, gap) in [("coarse", 0.1), ("normal", 0.02), ("fine", 0.005)] {
        let path = format!("/exports/{fineness}.stl");
        let report = model.done("export_stl", json!({"path": path, "fineness": fineness}));
        assert_eq!(report.answer, Some(json!({"path": path})));
        let left_out = whole - stl_written(&model, &path).volume();
        // A gap all round the rim, at the most.
        let most = 2.0 * PI * 20.0 * 10.0 * gap;
        assert!(
            left_out > 0.0 && left_out <= most,
            "{fineness} leaves out {left_out}, more than {most}"
        );
        missing.push(left_out);
    }
    assert!(
        missing.is_sorted_by(|coarser, finer| coarser > finer),
        "{missing:?}"
    );

    model.done("export_stl", json!({"path": STL}));
    assert_eq!(
        read(&model, STL),
        read(&model, "/exports/normal.stl"),
        "left out, the fineness is not the normal one"
    );
}

#[test]
fn an_export_is_in_millimetres_and_leaves_the_part_alone() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    model.done("save_section", json!({"plane": "xy"}));
    model.done("undo", json!({}));
    let before = model.standing();
    assert!(before.as_ref().is_some_and(|part| part.can_redo));

    model.done("export_step", json!({"path": STEP}));
    model.done("export_stl", json!({"path": STL}));

    let volume = 80.0 * 60.0 * 10.0;
    assert!(near(step_written(&model, STEP)[0].volume(), volume));
    assert!(near(stl_written(&model, STL).volume(), volume));
    assert_eq!(before, model.standing(), "an export changed the part");
}

#[test]
fn a_reference_is_exported_whole() {
    let mut two = beside_a_file(THE_STEP_FILE, two_solids_in_step().as_bytes());
    two.done("open_part", json!({"path": THE_STEP_FILE}));
    two.done("export_step", json!({"path": STEP}));
    assert_eq!(step_written(&two, STEP).len(), 2, "a body was left out");

    let mut mesh = an_stl_file_open();
    mesh.done("export_stl", json!({"path": STL, "fineness": "coarse"}));
    assert_eq!(
        stl_written(&mesh, STL).triangles(),
        stl::read(&the_block_in_stl(), 1.0)
            .expect("the file is read")
            .triangles(),
        "a mesh is written as other triangles than its own"
    );
}

#[test]
fn a_file_already_there_is_kept_unless_overwrite() {
    let mut model = a_block_with_a_pocket();
    for (tool, path) in [("export_step", STEP), ("export_stl", STL)] {
        model
            .disk
            .write(Path::new(path), b"mine")
            .expect("the file is laid");
        for asked in [
            json!({"path": path}),
            json!({"path": path, "overwrite": false}),
        ] {
            let said = model.refused(tool, asked);
            assert!(
                said.contains("already") && said.contains("overwrite"),
                "{said}"
            );
        }
        assert_eq!(read(&model, path), b"mine", "{tool} wrote over it");

        model.done(tool, json!({"path": path, "overwrite": true}));
        assert_ne!(read(&model, path), b"mine");
    }
}

#[test]
fn the_file_of_a_part_is_never_the_target() {
    let mut model = a_block_with_a_pocket();
    let part = model.path().to_path_buf();
    for (tool, extension) in [("export_step", ".step"), ("export_stl", ".stl")] {
        for path in [
            part.as_path(),
            Path::new("/parts/other.lpart"),
            Path::new("/exports/bracket"),
        ] {
            let said = model.refused(tool, json!({"path": path, "overwrite": true}));
            assert!(said.contains(extension), "{}: {said}", path.display());
        }
    }
    assert!(!model.disk.exists(Path::new("/parts/other.lpart")));

    let mut step = a_step_file_open();
    let mut mesh = an_stl_file_open();
    for (model, tool, path) in [
        (&mut step, "export_step", THE_STEP_FILE),
        (&mut mesh, "export_stl", THE_STL_FILE),
    ] {
        let said = model.refused(tool, json!({"path": path, "overwrite": true}));
        assert!(said.contains("open"), "{said}");
    }
}

#[test]
fn a_part_that_cannot_be_written_says_why() {
    let mut empty = a_drawing_alone();
    for (tool, path) in [("export_step", STEP), ("export_stl", STL)] {
        let said = empty.refused(tool, json!({"path": path}));
        assert!(said.contains("no matter"), "{said}");
        assert!(!empty.disk.exists(Path::new(path)));
    }
    let mut mesh = an_stl_file_open();
    let said = mesh.refused("export_step", json!({"path": STEP}));
    assert!(said.contains("export_stl"), "{said}");
    names_no_case(&said);
    assert!(!mesh.disk.exists(Path::new(STEP)));

    let said = Model::new().refused("export_step", json!({"path": STEP}));
    assert!(said.contains("open_part"), "{said}");
}

#[test]
fn triangles_that_do_not_cover_the_part_name_a_fineness_that_does() {
    let mut wide = a_disc(2000.0);
    let said = wide.refused("export_stl", json!({"path": STL, "fineness": "fine"}));
    assert!(said.contains("fineness"), "{said}");
    names_no_case(&said);
    let suggested = ["normal", "coarse"]
        .into_iter()
        .find(|fineness| said.contains(fineness))
        .unwrap_or_else(|| panic!("no other fineness is suggested: {said}"));
    assert!(!wide.disk.exists(Path::new(STL)));
    wide.done("export_stl", json!({"path": STL, "fineness": suggested}));

    let mut wider = a_disc(25_000.0);
    for fineness in ["coarse", "normal", "fine"] {
        let said = wider.refused("export_stl", json!({"path": STL, "fineness": fineness}));
        assert!(said.contains("no fineness"), "{fineness}: {said}");
    }
}

#[test]
fn a_write_the_disk_refuses_is_told() {
    let mut model = a_block_with_a_pocket();
    model.disk.refuse_writes(true);
    for (tool, path) in [("export_step", STEP), ("export_stl", STL)] {
        let said = model.refused(tool, json!({"path": path}));
        assert!(said.contains(path), "{said}");
    }
}
