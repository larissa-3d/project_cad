//! A model erases what is drawn, what is measured and what is held, with
//! `erase`, as the application's Delete does on a selection.
//!
//! Arguments of `erase`: `sketch`; `of`, the names of what goes, all kinds
//! together: `"line 2"`, `"point 5"`, `"circle 1"`, `"arc 1"`, `"ellipse 1"`,
//! `"dimension 3"`, `"rule 2"`, `"cut 1"` as `describe_sketch` lists them. The
//! origin cannot be erased.
//!
//! What leaned on what goes goes too, as it does by hand: a point takes the
//! lines and curves that end on it, a line takes the dimensions and rules that
//! speak of it. The report answers `{erased}` with the names asked, and a note
//! `also_erased {names}` lists what went besides, by the names the sketch had
//! before the command (numbers of dimensions and rules close up afterwards,
//! so describe again).
//!
//! A corner cut named is taken off before the rest is erased, in one step: it
//! waits for the commands that make cuts, and is held where they are written.
//!
//! - a line goes and leaves its ends —
//!   `a_line_is_erased_and_its_ends_stay`
//! - what leaned on it goes with it, and the report says so —
//!   `a_point_takes_with_it_what_leans_on_it_and_the_report_says_so`,
//!   `a_line_takes_its_dimensions_and_rules_with_it_and_the_report_says_so`
//! - a dimension or a rule alone, the geometry staying as it stands, the
//!   others renumbered —
//!   `a_dimension_or_a_rule_is_erased_alone`,
//!   `the_numbers_of_dimensions_close_up_after_an_erase`
//! - everything named is one step —
//!   `everything_named_is_erased_in_one_step_and_undone_whole`
//! - what is not there, or cannot go, is refused by name and nothing happens —
//!   `what_cannot_be_erased_is_refused_by_name`
//! - what is left may move again —
//!   `erasing_a_dimension_frees_what_it_held`

mod a_model_at_work;

use a_model_at_work::a_drawing::{described, dimensions_of, rules_of};
use a_model_at_work::{Model, ends_of, is_near, line, texts};
use larissa_mcp::Report;
use larissa_part::Operation;
use serde_json::{Value, json};

fn two_lines_at_a_corner() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((50.0, 10.0), (50.0, 40.0)));
    model
}

fn notes_of(report: &Report) -> Vec<Value> {
    serde_json::to_value(&report.notes)
        .expect("notes are written")
        .as_array()
        .expect("a list of notes")
        .clone()
}

fn also_erased(report: &Report) -> Vec<String> {
    notes_of(report)
        .iter()
        .filter(|note| note["note"] == "also_erased")
        .flat_map(|note| texts(&note["names"]).into_iter().map(String::from))
        .collect()
}

fn names_of(sketch: &Value, list: &str) -> Vec<String> {
    sketch[list]
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| entry["name"].as_str().expect("a name").to_string())
        .collect()
}

#[test]
fn a_line_is_erased_and_its_ends_stay() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    let report = model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));

    assert!(report.made.is_empty());
    assert_eq!(report.answer, Some(json!({"erased": ["line 1"]})));
    assert!(
        also_erased(&report).is_empty(),
        "nothing leaned on the line: {:?}",
        report.notes
    );
    let sketch = described(&mut model);
    assert!(names_of(&sketch, "lines").is_empty());
    let points = names_of(&sketch, "points");
    assert!(
        points.contains(&"point 1".to_string()) && points.contains(&"point 2".to_string()),
        "the ends of the line went with it: {points:?}"
    );
    assert!(matches!(
        model.last_step(),
        Operation::EraseMany { sketch: 0, .. }
    ));
}

#[test]
fn a_point_takes_with_it_what_leans_on_it_and_the_report_says_so() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    let report = model.done("erase", json!({"sketch": 1, "of": ["point 2"]}));

    let mut also = also_erased(&report);
    also.sort_unstable();
    assert_eq!(
        also,
        ["dimension 1", "line 1", "line 2"],
        "the report does not name what went with the corner: {:?}",
        report.notes
    );
    let sketch = described(&mut model);
    assert!(names_of(&sketch, "lines").is_empty());
    assert!(dimensions_of(&sketch).is_empty());
}

#[test]
fn a_line_takes_its_dimensions_and_rules_with_it_and_the_report_says_so() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 2"], "value": 30.0}),
    );

    let report = model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));

    let mut also = also_erased(&report);
    also.sort_unstable();
    assert_eq!(
        also,
        ["dimension 1", "rule 1"],
        "the report does not name what spoke of the line: {:?}",
        report.notes
    );
    let sketch = described(&mut model);
    assert_eq!(names_of(&sketch, "lines"), ["line 2"]);
    assert_eq!(dimensions_of(&sketch).len(), 1);
    assert!(rules_of(&sketch).is_empty());
}

#[test]
fn a_dimension_or_a_rule_is_erased_alone() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    let before = described(&mut model);

    model.done("erase", json!({"sketch": 1, "of": ["dimension 1"]}));
    let without_dimension = described(&mut model);
    assert!(dimensions_of(&without_dimension).is_empty());
    assert_eq!(rules_of(&without_dimension).len(), 1);
    assert_eq!(
        ends_of(&without_dimension, "line 1"),
        ends_of(&before, "line 1"),
        "erasing a dimension moved the drawing"
    );

    model.done("erase", json!({"sketch": 1, "of": ["rule 1"]}));
    let without_both = described(&mut model);
    assert!(rules_of(&without_both).is_empty());
    assert_eq!(
        names_of(&without_both, "lines"),
        ["line 1", "line 2"],
        "erasing a rule took a line"
    );
}

#[test]
fn the_numbers_of_dimensions_close_up_after_an_erase() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (50.0, 30.0)));
    for (side, value) in [("line 1", 40.0), ("line 2", 25.0)] {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": [side], "value": value}),
        );
    }

    model.done("erase", json!({"sketch": 1, "of": ["dimension 1"]}));

    let sketch = described(&mut model);
    let left = dimensions_of(&sketch);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["name"], "dimension 1");
    assert_eq!(left[0]["of"], json!(["line 2"]));
    assert!(is_near(left[0]["value"].as_f64().unwrap_or(0.0), 25.0));
}

#[test]
fn everything_named_is_erased_in_one_step_and_undone_whole() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "add_rule",
        json!({"sketch": 1, "rule": "perpendicular", "of": ["line 1", "line 2"]}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    let before = described(&mut model);
    let steps = model.standing().expect("a part is open").in_effect;

    model.done(
        "erase",
        json!({"sketch": 1, "of": ["line 2", "dimension 1", "rule 1"]}),
    );

    assert_eq!(model.standing().expect("a part").in_effect, steps + 1);
    let after = described(&mut model);
    assert_eq!(names_of(&after, "lines"), ["line 1"]);
    assert!(dimensions_of(&after).is_empty() && rules_of(&after).is_empty());
    model.done("undo", json!({}));
    assert_eq!(
        described(&mut model),
        before,
        "one undo did not bring it all back"
    );
}

#[test]
fn what_cannot_be_erased_is_refused_by_name() {
    let mut model = two_lines_at_a_corner();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    let cases = [
        (json!(["line 9"]), "line 9"),
        (json!(["dimension 4"]), "dimension 4"),
        (json!(["rule 5"]), "rule 5"),
        (json!(["cut 1"]), "cut 1"),
        (json!(["origin"]), "origin"),
        (json!(["banana"]), "banana"),
        (json!(["line 1", "line 9"]), "line 9"),
        (json!([]), "nothing"),
    ];
    for (of, word) in cases {
        let said = model.refused("erase", json!({"sketch": 1, "of": of}));
        assert!(
            said.contains(word),
            "the refusal of {of} does not say {word}: {said}"
        );
    }
}

#[test]
fn erasing_a_dimension_frees_what_it_held() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    let held = described(&mut model)["degrees_of_freedom"].as_u64();

    model.done("erase", json!({"sketch": 1, "of": ["dimension 1"]}));

    let freed = described(&mut model)["degrees_of_freedom"].as_u64();
    assert!(
        freed > held,
        "{held:?} degrees of freedom before, {freed:?} after"
    );
}
