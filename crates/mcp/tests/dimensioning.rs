//! A model puts a value on what is drawn with `set_dimension`, and moves where
//! it is written with `move_dimension`, as the application's « Cote » does.
//!
//! Arguments of `set_dimension`: `sketch`; `of`, the names of what is measured,
//! exactly as `describe_sketch` lists them for a dimension (`["line 2"]`,
//! `["point 1", "point 4"]`, `["line 1", "line 3"]`, `["line 1", "x axis"]`,
//! `["point 1", "point 2", "x axis"]` for the gap along an axis); `value`, a
//! number in millimetres (degrees for an angle) or a formula text such as
//! `"width / 2"`; `kind`, optional, one of `length`, `distance`,
//! `projected_distance`, `angle`, `radius`, `diameter`, `sweep` — left out, it is
//! what the application's tool takes from the same things (a line is a length,
//! two points a distance, a circle a diameter, an arc a radius, two lines or a
//! line and an axis an angle); `at`, optional, where the value is written, in
//! millimetres, which for an angle also says which of the angles the two lines
//! make is meant. `move_dimension`: `sketch`, `dimension` (`"dimension 2"`),
//! `at`.
//!
//! `describe_sketch` lists each dimension as `{name, dimension, of, value,
//! driven, at}` and, when it was written as a formula, `formula` as typed. The
//! report of `set_dimension` names a dimension it made, and answers
//! `{dimension, value}` always; a note `readout_only {dimension, measured}`
//! says a value drives nothing because the sketch was already settled.
//!
//! - the first length gives the part its scale, said by a note, and
//!   coordinates are millimetres of that scale from then on —
//!   `the_first_length_gives_the_part_its_scale_and_coordinates_follow_it`
//! - a later length moves the drawing —
//!   `a_length_after_the_scale_moves_the_drawing`
//! - an angle never gives the scale —
//!   `a_first_angle_does_not_give_the_part_a_scale`
//! - typing again replaces the value, and the same value again is refused —
//!   `typing_a_dimension_again_replaces_its_value`
//! - a formula is kept as typed, over a variable too, an unusable one is
//!   refused by name —
//!   `a_formula_is_kept_as_it_was_typed`,
//!   `a_formula_over_a_variable_is_kept_and_follows_it`,
//!   `an_unusable_formula_is_refused_by_what_is_wrong_with_it`
//! - a value that cannot hold is refused and nothing is recorded —
//!   `a_value_that_cannot_hold_is_refused_and_nothing_is_recorded`
//! - a redundant dimension is kept as a readout of the value measured —
//!   `a_redundant_dimension_is_kept_as_a_readout_of_what_is_measured`
//! - a value of nothing or less is refused —
//!   `a_value_of_nothing_or_less_is_refused`,
//!   `an_angle_no_two_lines_can_make_is_refused`
//! - what no dimension relates, an unknown name and a wrong kind are refused
//!   by name —
//!   `what_no_dimension_measures_is_refused_by_name`
//! - an angle between two lines that cross opens four ways, and the model says
//!   which by where the value is written —
//!   `the_place_of_an_angle_says_which_of_its_four_openings_is_meant`
//! - a dimension is written where asked, and moved there —
//!   `a_dimension_is_written_where_it_is_asked`,
//!   `a_dimension_is_moved_where_it_is_asked`,
//!   `a_dimension_nobody_laid_cannot_be_moved`
//! - one command is one step —
//!   `a_dimension_is_one_step_undone_whole`

mod a_model_at_work;

use std::path::Path;

use a_model_at_work::a_drawing::{described, dimensions_of, direction_of, point_at};
use a_model_at_work::{
    Disk, FOLDER, Model, at, ends_of, entry, is_near, line, place_of, same_place,
};
use chrono::DateTime;
use glam::DVec2;
use larissa_mcp::Report;
use larissa_part::{Formula, Operation, PartDocument, VariableChange};
use serde_json::{Value, json};

fn notes_of(report: &Report) -> Vec<Value> {
    serde_json::to_value(&report.notes)
        .expect("notes are written")
        .as_array()
        .expect("a list of notes")
        .clone()
}

fn value_of(sketch: &Value, dimension: &str) -> f64 {
    entry(sketch, "dimensions", dimension)["value"]
        .as_f64()
        .expect("a dimension has a value")
}

#[test]
fn the_first_length_gives_the_part_its_scale_and_coordinates_follow_it() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );

    assert_eq!(report.made, ["dimension 1"]);
    let notes = notes_of(&report);
    assert_eq!(notes.len(), 1, "one note, the scale: {notes:?}");
    assert_eq!(notes[0]["note"], "scale_defined");
    assert!(
        is_near(
            notes[0]["millimeters_per_unit"].as_f64().unwrap_or(0.0),
            2.0
        ),
        "the line of 40 units is 80 mm, so a unit is worth two: {notes:?}"
    );
    let sketch = described(&mut model);
    let ends = ends_of(&sketch, "line 1");
    assert!(
        same_place(ends[0], DVec2::new(20.0, 20.0)) && same_place(ends[1], DVec2::new(100.0, 20.0)),
        "coordinates are not in the part's millimetres now: {ends:?}"
    );
    let laid = entry(&sketch, "dimensions", "dimension 1");
    assert_eq!(laid["dimension"], "length");
    assert_eq!(laid["of"], json!(["line 1"]));
    assert_eq!(laid["driven"], false);
    assert!(is_near(laid["value"].as_f64().unwrap_or(0.0), 80.0));
    let said = model.refused("draw_point", json!({"sketch": 1, "at": at(100.0, 20.0)}));
    assert!(
        said.contains("point 2"),
        "a place in the new millimetres is not read as such: {said}"
    );
}

#[test]
fn a_length_after_the_scale_moves_the_drawing() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (50.0, 30.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 2"], "value": 60.0}),
    );

    assert_eq!(report.made, ["dimension 2"]);
    assert!(
        notes_of(&report).is_empty(),
        "the scale was set already: {:?}",
        report.notes
    );
    let sketch = described(&mut model);
    let ends = ends_of(&sketch, "line 2");
    assert!(
        is_near(ends[0].distance(ends[1]), 60.0),
        "the line was not drawn out to what was typed: {ends:?}"
    );
    let first = ends_of(&sketch, "line 1");
    assert!(
        is_near(first[0].distance(first[1]), 40.0),
        "the other line moved: {first:?}"
    );
}

#[test]
fn a_first_angle_does_not_give_the_part_a_scale() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((50.0, 10.0), (50.0, 40.0)));

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1", "line 2"], "value": 60.0}),
    );

    assert!(
        notes_of(&report).is_empty(),
        "an angle says nothing of the scale: {:?}",
        report.notes
    );
    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    assert_eq!(notes_of(&report)[0]["note"], "scale_defined");
}

#[test]
fn typing_a_dimension_again_replaces_its_value() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 55.0}),
    );

    assert!(
        report.made.is_empty(),
        "the same dimension was made again: {:?}",
        report.made
    );
    assert_eq!(
        report
            .answer
            .as_ref()
            .map(|answer| answer["dimension"].clone()),
        Some(json!("dimension 1"))
    );
    let sketch = described(&mut model);
    assert_eq!(dimensions_of(&sketch).len(), 1, "two dimensions: {sketch}");
    assert!(is_near(value_of(&sketch, "dimension 1"), 55.0));
    let ends = ends_of(&sketch, "line 1");
    assert!(is_near(ends[0].distance(ends[1]), 55.0));
    let said = model.refused(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 55.0}),
    );
    assert!(
        said.contains("already"),
        "the same value again is not said to change nothing: {said}"
    );
}

#[test]
fn a_formula_is_kept_as_it_was_typed() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done("draw_line", line((10.0, 30.0), (50.0, 30.0)));

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": "8 * 5"}),
    );
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 2"], "value": 30.0}),
    );

    let sketch = described(&mut model);
    let written = entry(&sketch, "dimensions", "dimension 1");
    assert!(is_near(written["value"].as_f64().unwrap_or(0.0), 40.0));
    assert_eq!(written["formula"], "8 * 5");
    let plain = entry(&sketch, "dimensions", "dimension 2");
    assert!(
        plain.get("formula").is_none_or(Value::is_null),
        "a plain number is not a formula: {plain}"
    );
}

fn a_part_with_a_variable(name: &str, value: f64) -> Model {
    let when = DateTime::from_timestamp(1_700_000_000, 0).expect("a date that exists");
    let disk = Disk::empty();
    let (mut part, path) =
        PartDocument::create_in(&disk, Path::new(FOLDER), "Plate", when).expect("a part");
    part.change_variable(VariableChange::Added {
        name: name.to_string(),
        formula: Formula::from(value),
    })
    .expect("a variable");
    part.save(&disk, &path, when).expect("the part is saved");
    let mut model = Model::on(disk);
    model.done("open_part", json!({"path": path}));
    model.done("start_sketch", json!({"plane": "xy"}));
    model
}

#[test]
fn a_formula_over_a_variable_is_kept_and_follows_it() {
    let mut model = a_part_with_a_variable("width", 60.0);
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": "width / 2"}),
    );

    let sketch = described(&mut model);
    let laid = entry(&sketch, "dimensions", "dimension 1");
    assert!(is_near(laid["value"].as_f64().unwrap_or(0.0), 30.0));
    assert_eq!(laid["formula"], "width / 2");
    let ends = ends_of(&sketch, "line 1");
    assert!(is_near(ends[0].distance(ends[1]), 30.0), "{ends:?}");
}

#[test]
fn an_unusable_formula_is_refused_by_what_is_wrong_with_it() {
    let mut model = a_part_with_a_variable("width", 60.0);
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    for (text, word) in [
        ("wdth / 2", "wdth"),
        ("", "empty"),
        ("(width / 2", "parenthesis"),
        ("width / 0", "number"),
    ] {
        let said = model.refused(
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1"], "value": text}),
        );
        assert!(
            said.contains(word),
            "the refusal of {text:?} does not say {word}: {said}"
        );
    }
}

#[test]
fn a_value_that_cannot_hold_is_refused_and_nothing_is_recorded() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (40.0, 10.0)));
    model.done("draw_line", line((40.0, 10.0), (25.0, 30.0)));
    model.done("draw_line", line((25.0, 30.0), (10.0, 10.0)));
    for (side, value) in [("line 1", 30.0), ("line 2", 20.0)] {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": [side], "value": value}),
        );
    }

    let said = model.refused(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 3"], "value": 100.0}),
    );

    assert!(
        said.contains("cannot hold"),
        "the refusal does not say the value cannot hold: {said}"
    );
    let sketch = described(&mut model);
    assert_eq!(dimensions_of(&sketch).len(), 2, "a dimension was kept");
    let ends = ends_of(&sketch, "line 3");
    assert!(
        ends[0].distance(ends[1]) < 40.0,
        "the drawing was left half moved: {ends:?}"
    );
}

#[test]
fn a_redundant_dimension_is_kept_as_a_readout_of_what_is_measured() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_rectangle",
        json!({"sketch": 1, "corner": at(0.0, 0.0), "opposite": at(40.0, 30.0)}),
    );
    let drawn = described(&mut model);
    let (across, up, far) = (
        point_at(&drawn, 40.0, 0.0),
        point_at(&drawn, 0.0, 30.0),
        point_at(&drawn, 40.0, 30.0),
    );
    for (corner, value) in [(&across, 40.0), (&up, 30.0)] {
        model.done(
            "set_dimension",
            json!({"sketch": 1, "of": ["origin", corner], "value": value}),
        );
    }

    let report = model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["origin", &far], "value": 99.0}),
    );

    let notes = notes_of(&report);
    let readout = notes
        .iter()
        .find(|note| note["note"] == "readout_only")
        .unwrap_or_else(|| panic!("no note says the value drives nothing: {notes:?}"));
    assert_eq!(readout["dimension"], "dimension 3");
    assert!(
        is_near(readout["measured"].as_f64().unwrap_or(0.0), 50.0),
        "the note does not give the value measured: {readout}"
    );
    let sketch = described(&mut model);
    let kept = entry(&sketch, "dimensions", "dimension 3");
    assert_eq!(kept["driven"], true);
    assert!(
        is_near(kept["value"].as_f64().unwrap_or(0.0), 50.0),
        "the readout shows what was typed, not what is measured: {kept}"
    );
    assert!(
        is_near(place_of(&sketch, &far).distance(DVec2::ZERO), 50.0),
        "a readout moved the drawing"
    );
}

#[test]
fn a_value_of_nothing_or_less_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(100.0, 50.0), "radius": 8.0}),
    );

    for (of, value) in [
        (json!(["line 1"]), json!(0.0)),
        (json!(["line 1"]), json!(-4.0)),
        (json!(["line 1"]), json!("5 - 5")),
        (json!(["circle 1"]), json!(0.0)),
    ] {
        let said = model.refused(
            "set_dimension",
            json!({"sketch": 1, "of": of, "value": value}),
        );
        assert!(
            said.contains("more than zero"),
            "{of} at {value} is not refused for being nothing: {said}"
        );
    }
}

#[test]
fn an_angle_no_two_lines_can_make_is_refused() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 10.0), (40.0, 10.0)));
    model.done("draw_line", line((10.0, 0.0), (30.0, 20.0)));

    for value in [0.0, 180.0, 200.0] {
        let said = model.refused(
            "set_dimension",
            json!({"sketch": 1, "of": ["line 1", "line 2"], "value": value}),
        );
        assert!(
            said.contains("angle"),
            "{value} degrees between two lines is not refused as an angle: {said}"
        );
    }
}

#[test]
fn what_no_dimension_measures_is_refused_by_name() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (40.0, 10.0)));
    model.done("draw_line", line((10.0, 20.0), (40.0, 20.0)));
    model.done(
        "draw_circle",
        json!({"sketch": 1, "center": at(100.0, 50.0), "radius": 8.0}),
    );
    model.done(
        "draw_arc",
        json!({
            "sketch": 1,
            "center": at(100.0, 100.0),
            "start": at(110.0, 100.0),
            "end": at(100.0, 110.0),
        }),
    );

    let cases = [
        (json!({"of": ["line 9"], "value": 5}), vec!["line 9"]),
        (
            json!({"of": ["origin", "point 99"], "value": 5}),
            vec!["point 99"],
        ),
        (
            json!({"of": ["line 1", "circle 1"], "value": 5}),
            vec!["line 1", "circle 1"],
        ),
        (
            json!({"of": ["line 1"], "kind": "radius", "value": 5}),
            vec!["radius", "line 1"],
        ),
        (
            json!({"of": ["arc 1"], "kind": "diameter", "value": 5}),
            vec!["arc 1"],
        ),
        (
            json!({"of": ["circle 1"], "kind": "sweep", "value": 5}),
            vec!["circle 1"],
        ),
        (
            json!({"of": ["line 1", "line 2"], "value": 30}),
            vec!["parallel"],
        ),
        (
            json!({"of": ["point 1", "line 1"], "value": 30}),
            vec!["point 1", "line 1"],
        ),
        (
            json!({"of": ["line 1", "line 2", "circle 1"], "value": 30}),
            vec!["of"],
        ),
    ];
    for (mut asked, words) in cases {
        asked["sketch"] = json!(1);
        let said = model.refused("set_dimension", asked.clone());
        for word in words {
            assert!(
                said.contains(word),
                "the refusal of {asked} does not say {word}: {said}"
            );
        }
    }
    let said = model.refused(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "kind": "lenght", "value": 5}),
    );
    assert!(
        said.contains("lenght"),
        "an unknown kind is not named: {said}"
    );
}

fn the_angle_between_two_crossing_lines() -> Model {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((0.0, 10.0), (40.0, 10.0)));
    model.done("draw_line", line((10.0, 0.0), (30.0, 20.0)));
    model
}

/// How far the second line leans from the first, which runs along x, as the
/// acute angle of the two lines.
fn lean_of_the_second_line(sketch: &Value) -> f64 {
    let along = direction_of(sketch, "line 1");
    assert!(
        along.y.abs() < 1e-6 && along.x > 0.0,
        "the first line, which a value never turns, moved: {along}"
    );
    let across = direction_of(sketch, "line 2");
    let across = if across.y < 0.0 { -across } else { across };
    across.y.atan2(across.x).to_degrees()
}

#[test]
fn the_place_of_an_angle_says_which_of_its_four_openings_is_meant() {
    let towards_the_right = json!({"sketch": 1, "of": ["line 1", "line 2"], "value": 60.0});

    let mut as_drawn = the_angle_between_two_crossing_lines();
    as_drawn.done("set_dimension", towards_the_right.clone());
    let sketch = described(&mut as_drawn);
    assert!(
        is_near(lean_of_the_second_line(&sketch), 60.0),
        "the angle as drawn, 45 degrees, is not the one set: {sketch}"
    );

    let mut right = the_angle_between_two_crossing_lines();
    let mut asked = towards_the_right.clone();
    asked["at"] = at(30.0, 12.0);
    right.done("set_dimension", asked);
    let sketch = described(&mut right);
    assert!(
        is_near(lean_of_the_second_line(&sketch), 60.0),
        "the opening towards the right was not the one set: {sketch}"
    );

    let mut left = the_angle_between_two_crossing_lines();
    left.done(
        "set_dimension",
        json!({
            "sketch": 1,
            "of": ["line 1", "line 2"],
            "value": 100.0,
            "at": at(10.0, 12.0),
        }),
    );
    let sketch = described(&mut left);
    assert!(
        is_near(lean_of_the_second_line(&sketch), 80.0),
        "the opening towards the left, of 135 degrees, was not the one set: {sketch}"
    );

    let written_at = entry(&sketch, "dimensions", "dimension 1")["at"].clone();
    let report = left.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1", "line 2"], "value": 110.0, "at": written_at}),
    );
    assert!(
        report.made.is_empty(),
        "the place the description gives did not lead back to the same angle: {:?}",
        report.made
    );
    let sketch = described(&mut left);
    assert_eq!(dimensions_of(&sketch).len(), 1, "a second angle was laid");
    assert!(is_near(lean_of_the_second_line(&sketch), 70.0));
}

fn where_it_is_written(sketch: &Value, dimension: &str) -> DVec2 {
    let at = &entry(sketch, "dimensions", dimension)["at"];
    DVec2::new(
        at["x"].as_f64().expect("a dimension is written somewhere"),
        at["y"].as_f64().expect("a dimension is written somewhere"),
    )
}

#[test]
fn a_dimension_is_written_where_it_is_asked() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0, "at": at(30.0, 25.0)}),
    );

    let sketch = described(&mut model);
    let written = where_it_is_written(&sketch, "dimension 1");
    assert!(
        written.distance(DVec2::new(30.0, 25.0)) < 1e-2,
        "the value is not written where it was asked: {written}"
    );
}

#[test]
fn a_dimension_is_moved_where_it_is_asked() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );
    let before = described(&mut model);
    let by_default = where_it_is_written(&before, "dimension 1");

    model.done(
        "move_dimension",
        json!({"sketch": 1, "dimension": "dimension 1", "at": at(70.0, 5.0)}),
    );

    assert!(matches!(
        model.last_step(),
        Operation::MoveDimension { sketch: 0, .. }
    ));
    let sketch = described(&mut model);
    let moved = where_it_is_written(&sketch, "dimension 1");
    assert!(
        moved.distance(DVec2::new(70.0, 5.0)) < 1e-2 && moved.distance(by_default) > 1.0,
        "the value was not moved to the place asked: {by_default} then {moved}"
    );
    assert!(is_near(value_of(&sketch, "dimension 1"), 40.0));
    assert_eq!(ends_of(&sketch, "line 1"), ends_of(&before, "line 1"));
}

#[test]
fn a_dimension_nobody_laid_cannot_be_moved() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40.0}),
    );

    for (named, word) in [
        ("dimension 7", "dimension 7"),
        ("dimension 0", "dimension 0"),
        ("line 1", "dimension"),
    ] {
        let said = model.refused(
            "move_dimension",
            json!({"sketch": 1, "dimension": named, "at": at(5.0, 5.0)}),
        );
        assert!(
            said.contains(word),
            "the refusal of {named} does not say {word}: {said}"
        );
    }
}

#[test]
fn a_dimension_is_one_step_undone_whole() {
    let mut model = Model::with_a_sketch();
    model.done("draw_line", line((10.0, 10.0), (50.0, 10.0)));
    let before = model.standing().expect("a part is open").in_effect;

    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );

    assert_eq!(
        model.standing().expect("a part is open").in_effect,
        before + 1
    );
    model.done("undo", json!({}));
    let sketch = described(&mut model);
    assert!(dimensions_of(&sketch).is_empty());
    let ends = ends_of(&sketch, "line 1");
    assert!(same_place(ends[1], DVec2::new(50.0, 10.0)), "{ends:?}");
    model.done("redo", json!({}));
    assert_eq!(dimensions_of(&described(&mut model)).len(), 1);
}
