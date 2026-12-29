//! A model opens a STEP or an STL file another program wrote, as the
//! application's « Importer » does: a reference, read and measured, which
//! nothing changes and nothing is written over.
//!
//! `open_part {path, mm_per_unit?}`: a `.step` or a `.stp`, in either case, is
//! read in millimetres; an `.stl` says no unit, so `mm_per_unit` is how many
//! millimetres one of its numbers is worth, asked for as the application asks
//! it. The answer has `name` and `path` as for a part, and `reference: true`,
//! which a part of one's own answers false; `describe_part` tells `reference`
//! too, with no step.
//!
//! `describe_body` reads every body of the file: `bodies` is how many, the
//! volume is that of all, the names run on from one body to the next, and
//! `measure` takes those of two. A mesh has no face, edge nor corner to name;
//! `closed` is false when it has a hole, its volume then being worth nothing,
//! which the application puts among its alerts.
//!
//! The words asserted of a refusal: `mm_per_unit` for an STL without it, for one
//! at 0 or under (`more than zero`) and for a STEP given it; `STEP` or `STL` for
//! a file that is not read, in plain words. The part open before stays open.
//!
//! - a STEP — `a_step_file_opens_as_a_reference_that_is_read_and_measured`,
//!   `a_step_file_is_known_by_its_extension_in_either_case`,
//!   `every_body_of_a_step_file_is_read_and_measured`
//! - an STL — `an_stl_file_opens_at_the_unit_said`,
//!   `a_mesh_with_a_hole_is_told_open`
//! - refusals — `a_unit_missing_or_out_of_place_is_refused`,
//!   `a_file_that_is_not_read_is_refused_in_plain_words`
//! - a part of one's own is told from both —
//!   `a_part_of_ones_own_is_no_reference`

mod a_model_at_work;

use std::path::Path;

use a_model_at_work::imports::{
    THE_STEP_FILE, THE_STL_FILE, a_step_file_open, an_stl_file_open, beside_a_file, names_no_case,
    read, the_block_in_step, the_block_in_stl, the_block_with_a_hole_in_its_mesh,
    two_solids_in_step,
};
use a_model_at_work::matter::{a_block, body, edges, faces, name_of, number, part, vector};
use a_model_at_work::steps::steps_told;
use glam::DVec3;
use larissa_part::Files;
use serde_json::{Value, json};

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() <= 1e-6 * other.abs().max(1.0)
}

#[test]
fn a_step_file_opens_as_a_reference_that_is_read_and_measured() {
    let file = the_block_in_step();
    let mut model = beside_a_file(THE_STEP_FILE, file.as_bytes());

    let report = model.done("open_part", json!({"path": THE_STEP_FILE}));

    assert_eq!(
        report.answer,
        Some(json!({"name": "bracket", "path": THE_STEP_FILE, "reference": true}))
    );
    let told = part(&mut model);
    assert_eq!(told["reference"], true, "{told}");
    assert_eq!(told["steps"], json!([]), "{told}");
    let body = body(&mut model);
    assert!(near(number(&body["volume"]), 12000.0), "{body}");
    assert_eq!(vector(&body["size"]), DVec3::new(40.0, 30.0, 10.0));
    assert_eq!(body["bodies"], 1, "{body}");
    assert_eq!(body["closed"], true, "{body}");
    assert_eq!(faces(&body).len(), 6);
    let longest = edges(&body)
        .into_iter()
        .find(|edge| near(number(&edge["length"]), 40.0))
        .expect("an edge of 40");
    let read_back = model.done("measure", json!({"of": [name_of(&longest)]}));
    assert!(near(
        number(&read_back.answer.expect("a measure")["length"]),
        40.0
    ));
    assert_eq!(
        read(&model, THE_STEP_FILE),
        file.as_bytes(),
        "the STEP file was written"
    );
}

#[test]
fn a_step_file_is_known_by_its_extension_in_either_case() {
    for path in ["/imports/bracket.stp", "/imports/BRACKET.STEP"] {
        let mut model = beside_a_file(path, the_block_in_step().as_bytes());
        let report = model.done("open_part", json!({"path": path}));
        assert_eq!(report.answer.expect("an answer")["reference"], true);
        assert!(near(number(&body(&mut model)["volume"]), 12000.0), "{path}");
    }
}

#[test]
fn every_body_of_a_step_file_is_read_and_measured() {
    let mut model = beside_a_file(THE_STEP_FILE, two_solids_in_step().as_bytes());
    model.done("open_part", json!({"path": THE_STEP_FILE}));

    let told = body(&mut model);

    assert_eq!(told["bodies"], 2, "{told}");
    let both = 12000.0 + std::f64::consts::PI * 25.0 * 10.0;
    assert!(near(number(&told["volume"]), both), "{told}");
    assert!(near(vector(&told["to"]).x, 65.0), "the post is left out");
    let round: Vec<Value> = faces(&told)
        .into_iter()
        .filter(|face| face["kind"] == "cylinder")
        .collect();
    assert!(!round.is_empty(), "the post has no face: {told}");
    let names: std::collections::BTreeSet<String> = faces(&told).iter().map(name_of).collect();
    assert_eq!(names.len(), faces(&told).len(), "a name is given twice");
    let area = model.done("measure", json!({"of": [name_of(&round[0])]}));
    let area = number(&area.answer.expect("a measure")["area"]);
    let whole = 2.0 * std::f64::consts::PI * 5.0 * 10.0 / round.len() as f64;
    assert!(near(area, whole), "{area} against {whole}");

    let rims = edges(&told)
        .into_iter()
        .filter(|edge| vector(&edge["from"]).x > 50.0 && vector(&edge["from"]).z < 1e-6)
        .filter(|edge| vector(&edge["to"]).z < 1e-6)
        .map(|edge| name_of(&edge))
        .collect::<Vec<_>>();
    let side = edges(&told)
        .into_iter()
        .find(|edge| {
            let (from, to) = (vector(&edge["from"]), vector(&edge["to"]));
            near(from.x, 40.0) && near(to.x, 40.0) && from.z < 1e-6 && to.z < 1e-6
        })
        .expect("the side of the block that faces the post");
    let nearest = rims
        .iter()
        .map(|rim| {
            let gap = model.done("measure", json!({"of": [name_of(&side), rim]}));
            number(&gap.answer.expect("a measure")["distance"])
        })
        .fold(f64::INFINITY, f64::min);
    assert!(near(nearest, 15.0), "from one body to the other: {nearest}");
}

#[test]
fn an_stl_file_opens_at_the_unit_said() {
    let file = the_block_in_stl();
    for (unit, scale) in [(json!(1.0), 1.0), (json!(25.4), 25.4)] {
        let mut model = beside_a_file(THE_STL_FILE, &file);

        let report = model.done(
            "open_part",
            json!({"path": THE_STL_FILE, "mm_per_unit": unit}),
        );

        assert_eq!(report.answer.expect("an answer")["reference"], true);
        let told = body(&mut model);
        assert!(
            near(number(&told["volume"]), 12000.0 * scale * scale * scale),
            "{told}"
        );
        assert!(near(vector(&told["size"]).x, 40.0 * scale), "{told}");
        assert_eq!(told["closed"], true, "{told}");
        assert_eq!(told["faces"], json!([]), "a mesh has no face to name");
        let said = model.refused("measure", json!({"of": ["face 1"]}));
        assert!(said.contains("face 1"), "{said}");
        assert_eq!(read(&model, THE_STL_FILE), file, "the STL file was written");
    }
}

#[test]
fn a_mesh_with_a_hole_is_told_open() {
    let mut model = beside_a_file(THE_STL_FILE, &the_block_with_a_hole_in_its_mesh());
    model.done(
        "open_part",
        json!({"path": THE_STL_FILE, "mm_per_unit": 1.0}),
    );

    assert_eq!(body(&mut model)["closed"], false);
}

#[test]
fn a_unit_missing_or_out_of_place_is_refused() {
    let mut model = a_block();
    model
        .disk
        .write(Path::new(THE_STL_FILE), &the_block_in_stl())
        .expect("the file is laid");
    model
        .disk
        .write(Path::new(THE_STEP_FILE), the_block_in_step().as_bytes())
        .expect("the file is laid");
    for (asked, words) in [
        (json!({"path": THE_STL_FILE}), ["mm_per_unit", "STL"]),
        (
            json!({"path": THE_STL_FILE, "mm_per_unit": 0.0}),
            ["mm_per_unit", "more than zero"],
        ),
        (
            json!({"path": THE_STL_FILE, "mm_per_unit": -1.0}),
            ["mm_per_unit", "more than zero"],
        ),
        (
            json!({"path": THE_STEP_FILE, "mm_per_unit": 1.0}),
            ["mm_per_unit", "STL"],
        ),
    ] {
        let said = model.refused("open_part", asked.clone());
        for word in words {
            assert!(said.contains(word), "{asked}: {said}");
        }
    }
    assert_eq!(part(&mut model)["name"], "Bracket", "it was closed");
}

#[test]
fn a_file_that_is_not_read_is_refused_in_plain_words() {
    let step = the_block_in_step();
    let stl = the_block_in_stl();
    let no_solid = {
        let (header, _) = step.split_once("DATA;").expect("a data section");
        format!("{header}DATA;\nENDSEC;\nEND-ISO-10303-21;\n")
    };
    for (path, bytes, kind) in [
        (THE_STEP_FILE, b"a letter to a friend".as_slice(), "STEP"),
        (
            THE_STEP_FILE,
            step.as_bytes()[..step.len() / 2].as_ref(),
            "STEP",
        ),
        (THE_STEP_FILE, no_solid.as_bytes(), "STEP"),
        (THE_STL_FILE, b"".as_slice(), "STL"),
        (THE_STL_FILE, stl[..stl.len() - 20].as_ref(), "STL"),
    ] {
        let mut model = a_block();
        model
            .disk
            .write(Path::new(path), bytes)
            .expect("the file is laid");
        let mut asked = json!({"path": path});
        if kind == "STL" {
            asked["mm_per_unit"] = json!(1.0);
        }
        let said = model.refused("open_part", asked);
        assert!(said.contains(kind), "{said}");
        names_no_case(&said);
    }
    let mut model = a_block();
    let said = model.refused("open_part", json!({"path": "/imports/nothing.step"}));
    assert!(said.contains("/imports/nothing.step"), "{said}");
}

#[test]
fn a_part_of_ones_own_is_no_reference() {
    let mut model = a_block();
    assert_eq!(part(&mut model)["reference"], false);
    let path = model.path().to_path_buf();
    let opened = model.done("open_part", json!({"path": path}));
    assert_eq!(opened.answer.expect("an answer")["reference"], false);
    let told = body(&mut model);
    assert_eq!(
        (&told["bodies"], &told["closed"]),
        (&json!(1), &json!(true))
    );
    assert_eq!(steps_told(&mut model).len(), 3);
    for mut reference in [a_step_file_open(), an_stl_file_open()] {
        assert!(steps_told(&mut reference).is_empty());
    }
}
