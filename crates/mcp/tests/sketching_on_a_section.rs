//! A model starts a sketch on the cut of a section it kept, as a click on that
//! cut does: `start_sketch {section}`, in place of `plane` or `face`. The sketch
//! lies as the section's cut does, its normal the section's, and goes with the
//! section when it changes.
//!
//! The words asserted of a refusal: a section that is not there, `no section 9`;
//! one whose face is gone, `section 1` and `change_section`, which mends it; two
//! of `plane`, `face` and `section`, the word `section`.
//!
//! - on the cut — `a_sketch_on_a_section_lies_on_its_cut`,
//!   `what_is_cut_from_a_section_stands_on_it`
//! - refusals — `a_section_that_cuts_nothing_takes_no_sketch`

mod a_model_at_work;

use a_model_at_work::matter::{circle, holds_a_volume_of, step_answered, vector};
use a_model_at_work::sections::{a_block_with_a_section, a_section_under_the_top, sections_told};
use a_model_at_work::steps::step_of;
use glam::DVec3;
use larissa_part::Operation;
use serde_json::json;

#[test]
fn a_sketch_on_a_section_lies_on_its_cut() {
    let mut model = a_block_with_a_section();

    let report = model.done("start_sketch", json!({"section": 1}));

    assert_eq!(report.made, ["sketch 2"]);
    let lies = report.answer.expect("how it lies");
    assert_eq!(vector(&lies["origin"]), DVec3::new(0.0, 0.0, 5.0));
    assert_eq!(vector(&lies["x_axis"]), DVec3::X);
    assert_eq!(vector(&lies["normal"]), DVec3::Z);
    assert!(
        matches!(
            model.last_step(),
            Operation::CreateSketchOnSection { section: 0, .. }
        ),
        "{:?}",
        model.last_step()
    );
    let step = step_of(&mut model, 4);
    assert_eq!(
        (&step["kind"], &step["on"], &step["sketch"]),
        (&json!("sketch"), &json!("section"), &json!(2))
    );
    assert_eq!(sections_told(&mut model)[0]["sketches"], json!([2]));
}

#[test]
fn what_is_cut_from_a_section_stands_on_it() {
    let mut model = a_block_with_a_section();
    model.done("start_sketch", json!({"section": 1}));
    circle(&mut model, 2, (20.0, 15.0), 5.0);
    let report = model.done(
        "extrude",
        json!({"sketch": 2, "distance": 20.0, "mode": "cut"}),
    );
    assert_eq!(step_answered(&report), 6, "{report:?}");
    let disc = std::f64::consts::PI * 25.0;
    holds_a_volume_of(&mut model, 12000.0 - disc * 5.0);

    model.done("change_section", json!({"section": 1, "distance": 8.0}));

    holds_a_volume_of(&mut model, 12000.0 - disc * 2.0);
}

#[test]
fn a_section_that_cuts_nothing_takes_no_sketch() {
    let mut model = a_section_under_the_top();
    let said = model.refused("start_sketch", json!({"section": 9}));
    assert!(said.contains("no section 9"), "{said}");
    let said = model.refused("start_sketch", json!({"section": 1, "plane": "xy"}));
    assert!(said.contains("section"), "{said}");

    model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));
    let said = model.refused("start_sketch", json!({"section": 1}));
    assert!(
        said.contains("section 1") && said.contains("change_section"),
        "{said}"
    );
}
