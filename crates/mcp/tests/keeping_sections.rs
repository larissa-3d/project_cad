//! A model keeps, changes and deletes sections, as the section panel and the
//! part tree do. A section is a way of looking: it is no step, and leaves the
//! matter as it was.
//!
//! `save_section {plane | face, distance?, tilt_about_x?, tilt_about_y?,
//! in_front?, behind?}`: `plane` is `xy`, `xz` or `yz`, `face` a flat face of
//! `describe_body`; `distance` in millimetres along the normal of the plane;
//! the tilts in degrees about the plane's own x and y; each side `hidden`,
//! `see_through` or `opaque`. Left out, what the panel opens with: the middle
//! of the part for a plane, on the face for a face, no tilt, `in_front` hidden
//! and `behind` opaque. Makes `section 1`, the number the tree shows it under,
//! never given twice; answers how the cut lies: `origin`, `x_axis`, `y_axis`,
//! `normal`.
//!
//! `change_section {section, …}` takes the same, what is left out staying; a
//! new plane or face with no distance starts from its middle or on it, as in
//! the panel. `delete_section {section, leave_sketches?}`: the tree asks first
//! when a sketch stands on it, which `leave_sketches: true` answers; the sketch
//! stays where it is, following nothing more.
//!
//! `describe_part` lists `sections`: `section`, `on` (`xy`, `xz`, `yz`, `face`
//! or `plane`), `distance`, `tilt_about_x`, `tilt_about_y`, `in_front`,
//! `behind`, `sketches` laid on it, and `broken`, true when its face is gone;
//! then `origin`, `x_axis`, `y_axis` and `normal` of the cut, unless broken.
//! A command that takes the face of a section notes `section_lost {section}`.
//!
//! The words asserted of a refusal: neither or both of `plane` and `face`, the
//! two words; a curved face, `flat`; a face that is not there,
//! `describe_body`; a section that is not there, `no section 2`; nothing to
//! change, `distance`; what it already is, `already`; a section a sketch stands
//! on, `sketch 2` and `leave_sketches`.
//!
//! - saved — `a_section_is_saved_as_the_panel_opens_it`,
//!   `a_section_takes_its_distance_its_tilts_and_its_sides`,
//!   `a_section_on_a_face_goes_with_the_face`,
//!   `a_distance_is_in_millimetres`
//! - told — `the_part_lists_its_sections`,
//!   `a_section_that_loses_its_face_is_noted_and_told_broken`
//! - changed — `a_section_changes_and_the_rest_stays`,
//!   `a_new_plane_starts_from_the_middle`,
//!   `a_section_laid_on_another_face_keeps_its_pivot`
//! - deleted — `a_section_is_deleted_and_its_number_is_not_given_again`,
//!   `a_section_a_sketch_stands_on_asks_first`
//! - refusals — `a_section_on_nothing_it_can_lie_on_is_refused`,
//!   `a_change_or_a_deletion_that_does_not_do_is_refused`

mod a_model_at_work;

use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, a_rectangle, body, face_looking, faces, holds_a_volume_of,
    name_of, the_top, vector,
};
use a_model_at_work::sections::{
    a_block_with_a_section, a_section_under_the_top, sections_in_the_file, sections_told,
    the_section,
};
use a_model_at_work::steps::steps_told;
use a_model_at_work::{Model, notes_of};
use glam::DVec3;
use larissa_part::SavedSection;
use larissa_part::history::SideDrawing;
use larissa_sketch::WorkPlane;
use serde_json::{Value, json};

fn near(one: DVec3, other: DVec3) -> bool {
    one.distance(other) < 1e-9
}

fn cut_of(section: &SavedSection) -> WorkPlane {
    section.cutting_plane().expect("the section cuts something")
}

/// Holds what the model is told to what the file cuts, on a part of one
/// millimetre per unit.
fn tells_the_cut(said: &Value, section: &SavedSection) {
    let cut = cut_of(section);
    for (field, wanted) in [
        ("origin", cut.origin),
        ("x_axis", cut.u),
        ("y_axis", cut.v),
        ("normal", cut.normal()),
    ] {
        assert!(near(vector(&said[field]), wanted), "{field} of {said}");
    }
}

#[test]
fn a_section_is_saved_as_the_panel_opens_it() {
    let mut model = a_block();

    let report = model.done("save_section", json!({"plane": "xy"}));

    assert_eq!(report.made, ["section 1"]);
    assert!(report.notes.is_empty(), "{report:?}");
    let section = the_section(&model);
    assert_eq!(section.plane, WorkPlane::XY);
    assert_eq!(section.offset, 5.0);
    assert!(near(section.pivot, DVec3::new(20.0, 15.0, 5.0)));
    assert_eq!(
        (section.in_front, section.behind),
        (SideDrawing::Hidden, SideDrawing::Opaque)
    );
    tells_the_cut(report.answer.as_ref().expect("how it lies"), &section);
    assert_eq!(steps_told(&mut model).len(), 3, "a section took a step");
    holds_a_volume_of(&mut model, 12000.0);

    model.done("undo", json!({}));
    assert!(sections_in_the_file(&model).is_empty());

    let mut empty = Model::with_a_part();
    empty.done("save_section", json!({"plane": "yz"}));
    assert_eq!(the_section(&empty).offset, 0.0);
}

#[test]
fn a_section_takes_its_distance_its_tilts_and_its_sides() {
    let mut model = a_block();

    let report = model.done(
        "save_section",
        json!({
            "plane": "xy", "distance": 5.0, "tilt_about_x": 90.0,
            "in_front": "see_through", "behind": "hidden",
        }),
    );

    let section = the_section(&model);
    let cut = cut_of(&section);
    // Turned upright about the middle of the block, which it still passes.
    assert!(near(cut.normal(), DVec3::NEG_Y), "{cut:?}");
    assert!((cut.origin.y - 15.0).abs() < 1e-9, "{cut:?}");
    assert_eq!(
        (section.in_front, section.behind),
        (SideDrawing::SeeThrough, SideDrawing::Hidden)
    );
    tells_the_cut(report.answer.as_ref().expect("how it lies"), &section);

    model.done("save_section", json!({"plane": "xy", "tilt_about_y": 90.0}));
    let second = sections_in_the_file(&model)[1];
    assert!(near(cut_of(&second).normal(), DVec3::X), "{second:?}");
}

#[test]
fn a_section_on_a_face_goes_with_the_face() {
    let mut model = a_section_under_the_top();
    let section = the_section(&model);
    assert!(section.on.is_some(), "{section:?}");
    assert!((cut_of(&section).origin.z - 6.0).abs() < 1e-9);

    model.done("set_variable", json!({"name": "depth", "value": 20.0}));

    assert!((cut_of(&the_section(&model)).origin.z - 16.0).abs() < 1e-9);

    let mut on_it = a_block();
    let top = the_top(&mut on_it);
    on_it.done("save_section", json!({"face": top}));
    let section = the_section(&on_it);
    assert_eq!(section.offset, 0.0);
    assert!(near(section.pivot, DVec3::new(20.0, 15.0, 10.0)));
}

#[test]
fn a_distance_is_in_millimetres() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );

    let report = model.done("save_section", json!({"plane": "xy", "distance": 4.0}));

    assert_eq!(the_section(&model).offset, 2.0, "two millimetres a unit");
    let lies = report.answer.expect("how it lies");
    assert_eq!(vector(&lies["origin"]).z, 4.0);
    assert_eq!(sections_told(&mut model)[0]["distance"], 4.0);

    let whole = model.done("save_section", json!({"plane": "xy"}));
    let lies = whole.answer.expect("how it lies");
    assert_eq!(vector(&lies["origin"]).z, 5.0, "the middle of the part");
}

#[test]
fn the_part_lists_its_sections() {
    let mut model = a_block();
    assert!(sections_told(&mut model).is_empty());
    model.done(
        "save_section",
        json!({
            "plane": "xz", "distance": -15.0, "tilt_about_y": 10.0, "in_front": "see_through",
        }),
    );
    let top = the_top(&mut model);
    model.done("save_section", json!({"face": top, "distance": -4.0}));

    let told = sections_told(&mut model);

    assert_eq!(told.len(), 2, "{told:?}");
    for (field, wanted) in [
        ("section", json!(1)),
        ("on", json!("xz")),
        ("distance", json!(-15.0)),
        ("tilt_about_x", json!(0.0)),
        ("tilt_about_y", json!(10.0)),
        ("in_front", json!("see_through")),
        ("behind", json!("opaque")),
        ("sketches", json!([])),
        ("broken", json!(false)),
    ] {
        assert_eq!(told[0][field], wanted, "{field} of {}", told[0]);
    }
    assert_eq!(told[1]["section"], 2);
    assert_eq!(told[1]["on"], "face");
    for (said, section) in told.iter().zip(sections_in_the_file(&model)) {
        tells_the_cut(said, &section);
    }
}

#[test]
fn a_section_that_loses_its_face_is_noted_and_told_broken() {
    let mut model = a_section_under_the_top();

    let report = model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));

    let notes = notes_of(&report);
    assert!(
        notes.contains(&json!({"note": "section_lost", "section": 1})),
        "{notes:?}"
    );
    let told = sections_told(&mut model);
    assert_eq!(told[0]["broken"], true, "{told:?}");
    assert!(told[0].get("origin").is_none_or(Value::is_null), "{told:?}");
}

#[test]
fn a_section_changes_and_the_rest_stays() {
    let mut model = a_block();
    model.done(
        "save_section",
        json!({"plane": "xy", "distance": 5.0, "in_front": "opaque"}),
    );
    model.done("start_sketch", json!({"section": 1}));

    let report = model.done("change_section", json!({"section": 1, "distance": 2.0}));

    let section = the_section(&model);
    assert_eq!(section.offset, 2.0);
    assert_eq!(section.plane, WorkPlane::XY);
    assert_eq!(section.in_front, SideDrawing::Opaque);
    tells_the_cut(report.answer.as_ref().expect("how it lies"), &section);
    let sketch = model.in_the_file().sketches()[1].plane;
    assert!(
        (sketch.origin.z - 2.0).abs() < 1e-9,
        "the sketch on it stayed: {sketch:?}"
    );

    model.done(
        "change_section",
        json!({"section": 1, "behind": "hidden", "tilt_about_y": 5.0}),
    );
    let section = the_section(&model);
    assert_eq!(section.offset, 2.0);
    assert_eq!(section.behind, SideDrawing::Hidden);
    assert_eq!(section.tilt_about_v_degrees, 5.0);
}

#[test]
fn a_new_plane_starts_from_the_middle() {
    let mut model = a_block_with_a_section();

    model.done("change_section", json!({"section": 1, "plane": "yz"}));

    let section = the_section(&model);
    assert_eq!(section.plane, WorkPlane::YZ);
    assert_eq!(section.offset, 20.0);

    let top = the_top(&mut model);
    model.done("change_section", json!({"section": 1, "face": top}));
    let section = the_section(&model);
    assert!(section.on.is_some());
    assert!((cut_of(&section).origin.z - 10.0).abs() < 1e-9);
    model.done("change_section", json!({"section": 1, "plane": "xy"}));
    assert!(the_section(&model).on.is_none(), "it still holds the face");
}

/// The point the cut is tilted about, brought onto the new face: from the
/// middle of the part again, it would stand at half the height.
#[test]
fn a_section_laid_on_another_face_keeps_its_pivot() {
    let mut model = a_block();
    let top = the_top(&mut model);
    model.done("save_section", json!({"face": top}));
    assert!(near(
        the_section(&model).pivot,
        DVec3::new(20.0, 15.0, 10.0)
    ));
    let side = name_of(&face_looking(&body(&mut model), DVec3::NEG_Y));

    model.done("change_section", json!({"section": 1, "face": side}));

    let section = the_section(&model);
    assert!(near(cut_of(&section).normal(), DVec3::NEG_Y), "{section:?}");
    assert!(
        near(section.pivot, DVec3::new(20.0, 0.0, 10.0)),
        "{section:?}"
    );
}

#[test]
fn a_section_is_deleted_and_its_number_is_not_given_again() {
    let mut model = a_block_with_a_section();

    model.done("delete_section", json!({"section": 1}));
    assert!(sections_in_the_file(&model).is_empty());

    let report = model.done("save_section", json!({"plane": "xy"}));
    assert_eq!(report.made, ["section 2"]);
    assert_eq!(sections_told(&mut model)[0]["section"], 2);
}

#[test]
fn a_section_a_sketch_stands_on_asks_first() {
    let mut model = a_block_with_a_section();
    model.done("start_sketch", json!({"section": 1}));

    let said = model.refused("delete_section", json!({"section": 1}));
    assert!(
        said.contains("sketch 2") && said.contains("leave_sketches"),
        "{said}"
    );

    model.done(
        "delete_section",
        json!({"section": 1, "leave_sketches": true}),
    );
    assert!(sections_in_the_file(&model).is_empty());
    let part = model.in_the_file();
    assert_eq!(part.sketches().len(), 2, "the sketch went with it");
    assert!((part.sketches()[1].plane.origin.z - 5.0).abs() < 1e-9);
}

#[test]
fn a_section_on_nothing_it_can_lie_on_is_refused() {
    let mut model = a_block_with_a_pocket();
    let top = the_top(&mut model);
    let wall = faces(&body(&mut model))
        .into_iter()
        .find(|face| face["kind"] == "cylinder")
        .expect("the pocket has a round wall");

    for asked in [json!({}), json!({"plane": "xy", "face": top})] {
        let said = model.refused("save_section", asked.clone());
        assert!(
            said.contains("plane") && said.contains("face"),
            "{asked}: {said}"
        );
    }
    let said = model.refused("save_section", json!({"face": name_of(&wall)}));
    assert!(said.contains("flat"), "{said}");
    let said = model.refused("save_section", json!({"face": "face 99"}));
    assert!(
        said.contains("face 99") && said.contains("describe_body"),
        "{said}"
    );
}

#[test]
fn a_change_or_a_deletion_that_does_not_do_is_refused() {
    let mut model = a_block_with_a_section();
    for (asked, words) in [
        (json!({"section": 2, "distance": 1.0}), "no section 2"),
        (json!({"section": 0, "distance": 1.0}), "no section 0"),
        (json!({"section": 1}), "distance"),
        (json!({"section": 1, "distance": 5.0}), "already"),
        (json!({"section": 1, "in_front": "hidden"}), "already"),
    ] {
        let said = model.refused("change_section", asked.clone());
        assert!(said.contains(words), "{asked}: {said}");
    }
    let said = model.refused("delete_section", json!({"section": 2}));
    assert!(said.contains("no section 2"), "{said}");

    model.done("delete_section", json!({"section": 1}));
    let said = model.refused("change_section", json!({"section": 1, "distance": 1.0}));
    assert!(said.contains("no section 1"), "deleted: {said}");
}
