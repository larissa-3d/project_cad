//! A model makes a part of its own from the STEP file it has open, as « Rendre
//! modifiable » does, over `PartDocument::made_editable_in`: a part file whose
//! first step is the import, open in place of the reference, on which it then
//! draws and raises. The STEP file is never written.
//!
//! `make_import_editable {path?}`: `path` is the `.lpart` to write; left out,
//! the name of the import in the folder parts are kept in. Answers `name` and
//! `path`, with `reference: false`, as opening the part does.
//!
//! The words asserted of a refusal, which leaves the reference open: a file
//! that is no part's, `.lpart`; one already there, `already` and `path`; several
//! bodies, how many; a mesh, `STL`; a part of one's own, `already`; nothing
//! open, `open_part`. A STEP longer than a part keeps — no test: it takes a
//! file of 256 MiB; the case is held in `larissa_part`.
//!
//! - made — `an_import_becomes_a_part_a_model_builds_on`,
//!   `the_part_is_written_where_it_is_asked`
//! - what it stands on stays — `the_import_is_never_undone`
//! - refusals — `an_import_that_cannot_be_made_editable_says_why`,
//!   `a_place_that_does_not_do_is_refused_and_another_can_be_asked`,
//!   `there_is_nothing_to_make_editable_in_a_part_of_ones_own`,
//!   `a_write_the_disk_refuses_leaves_the_import_open`

mod a_model_at_work;

use std::path::Path;

use a_model_at_work::imports::{
    THE_STEP_FILE, a_step_file_open, an_import_made_editable, an_stl_file_open, beside_a_file,
    names_no_case, read, the_block_in_step, two_solids_in_step,
};
use a_model_at_work::matter::{a_block, holds_a_volume_of, part, rectangle, the_top};
use a_model_at_work::steps::steps_told;
use a_model_at_work::{FOLDER, Model};
use larissa_part::Files;
use serde_json::json;

#[test]
fn an_import_becomes_a_part_a_model_builds_on() {
    let mut model = a_step_file_open();

    let report = model.done("make_import_editable", json!({}));

    assert_eq!(
        report.answer,
        Some(json!({
            "name": "bracket", "path": format!("{FOLDER}/bracket.lpart"), "reference": false,
        }))
    );
    assert_eq!(steps_told(&mut model), [(1, "import".to_string())]);
    holds_a_volume_of(&mut model, 12000.0);

    let top = the_top(&mut model);
    model.done("start_sketch", json!({"face": top}));
    rectangle(&mut model, 1, (10.0, 10.0), (20.0, 20.0));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 5.0, "mode": "add"}),
    );

    holds_a_volume_of(&mut model, 12500.0);
    assert_eq!(
        model.in_the_file().stands_on_an_import(),
        Some("bracket.step")
    );
    assert_eq!(
        read(&model, THE_STEP_FILE),
        the_block_in_step().as_bytes(),
        "the STEP file was written"
    );
    let mut again = model.beside();
    again.done("open_part", json!({"path": model.path()}));
    holds_a_volume_of(&mut again, 12500.0);
}

#[test]
fn the_part_is_written_where_it_is_asked() {
    let mut model = a_step_file_open();

    let report = model.done(
        "make_import_editable",
        json!({"path": "/elsewhere/Console.lpart"}),
    );

    assert_eq!(report.answer.expect("an answer")["name"], "Console");
    assert_eq!(model.path(), Path::new("/elsewhere/Console.lpart"));
    assert_eq!(part(&mut model)["name"], "Console");
    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn the_import_is_never_undone() {
    let mut model = an_import_made_editable();
    model.done("start_sketch", json!({"plane": "xy"}));
    model.done("undo", json!({}));

    let said = model.refused("undo", json!({}));

    assert!(said.contains("0 can"), "{said}");
    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn an_import_that_cannot_be_made_editable_says_why() {
    let mut two = beside_a_file(THE_STEP_FILE, two_solids_in_step().as_bytes());
    two.done("open_part", json!({"path": THE_STEP_FILE}));
    let said = two.refused("make_import_editable", json!({}));
    assert!(said.contains("2 bodies"), "{said}");
    names_no_case(&said);

    let mut mesh = an_stl_file_open();
    let said = mesh.refused("make_import_editable", json!({}));
    assert!(said.contains("STL"), "{said}");
    names_no_case(&said);

    for model in [&two, &mesh] {
        let written = Path::new(FOLDER).join("bracket.lpart");
        assert!(!model.disk.exists(&written), "a part was left behind");
    }
}

#[test]
fn a_place_that_does_not_do_is_refused_and_another_can_be_asked() {
    let mut model = a_step_file_open();
    let there = Path::new("/parts/bracket.lpart");
    model
        .disk
        .write(there, b"another part")
        .expect("the file is laid");
    for path in [THE_STEP_FILE, "/parts/bracket.step", "/parts/bracket"] {
        let said = model.refused("make_import_editable", json!({"path": path}));
        assert!(said.contains(".lpart"), "{path}: {said}");
    }
    for asked in [json!({}), json!({"path": there})] {
        let said = model.refused("make_import_editable", asked.clone());
        assert!(
            said.contains("already") && said.contains("path"),
            "{asked}: {said}"
        );
    }
    assert_eq!(read(&model, there), b"another part", "it was written over");
    assert_eq!(part(&mut model)["reference"], true, "it is no longer open");

    model.done(
        "make_import_editable",
        json!({"path": "/parts/another.lpart"}),
    );
    holds_a_volume_of(&mut model, 12000.0);
}

#[test]
fn there_is_nothing_to_make_editable_in_a_part_of_ones_own() {
    let mut own = a_block();
    let said = own.refused("make_import_editable", json!({}));
    assert!(said.contains("already"), "{said}");
    let mut made = an_import_made_editable();
    let said = made.refused(
        "make_import_editable",
        json!({"path": "/parts/twice.lpart"}),
    );
    assert!(said.contains("already"), "{said}");
    assert!(!made.disk.exists(Path::new("/parts/twice.lpart")));

    let said = Model::new().refused("make_import_editable", json!({}));
    assert!(said.contains("open_part"), "{said}");
}

#[test]
fn a_write_the_disk_refuses_leaves_the_import_open() {
    let mut model = a_step_file_open();
    model.disk.refuse_writes(true);
    let said = model.refused("make_import_editable", json!({}));
    assert!(said.contains("bracket.lpart"), "{said}");
    assert_eq!(part(&mut model)["reference"], true);
    model.disk.refuse_writes(false);
    model.done("make_import_editable", json!({}));
}
