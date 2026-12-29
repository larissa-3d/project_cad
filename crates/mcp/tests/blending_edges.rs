//! A model rounds or chamfers edges of the part, as the edge panel does.
//!
//! Arguments of `blend_edges`: `edges`, a list of names `describe_body` gives;
//! `shape`, `fillet` or `chamfer`; `size`, millimetres or a formula text: the
//! radius, or how far back each face is cut. It is one step whatever the number
//! of edges, answers `{step, volume}`, and notes `blend_reduced` with `step`,
//! `asked` and `taken` when the faces gave less than asked.
//!
//! The words asserted of a refusal: an edge the part has not, or a name of
//! another kind, is named, with `describe_body`; one named twice says `twice`;
//! none at all, `at least one`; a size of nothing, `more than zero`; edges the
//! kernel declines, `cannot be built`, in no word of the code.
//!
//! - rounded and chamfered; several edges in one step; the file after reload —
//!   `an_edge_is_rounded_or_chamfered`,
//!   `several_edges_are_blended_in_one_step`
//! - a size the faces cannot give —
//!   `a_blend_laid_smaller_than_asked_says_so`
//! - millimetres whatever the scale; a formula —
//!   `a_size_is_in_millimetres_and_may_be_a_formula`
//! - refusals —
//!   `an_edge_the_part_has_not_is_refused_by_name`,
//!   `a_list_or_a_size_that_does_not_do_is_refused`,
//!   `a_blend_the_kernel_declines_is_refused_in_plain_words`

mod a_model_at_work;

use std::f64::consts::PI;

use a_model_at_work::corners::steps_in_effect;
use a_model_at_work::matter::{
    a_block, a_rectangle, body, edge_between, edges, holds_a_volume_of, is_in_plain_words, name_of,
    step_answered, the_long_top_edges,
};
use a_model_at_work::{Model, at, notes_of};
use larissa_part::Operation;
use serde_json::json;

/// What a blend of that size takes off a square edge, for each millimetre of
/// its length.
fn taken_off(shape: &str, size: f64) -> f64 {
    match shape {
        "fillet" => size * size * (1.0 - PI / 4.0),
        _ => size * size / 2.0,
    }
}

#[test]
fn an_edge_is_rounded_or_chamfered() {
    for shape in ["fillet", "chamfer"] {
        let mut model = a_block();
        let [edge, _] = the_long_top_edges(&mut model);

        let report = model.done(
            "blend_edges",
            json!({"edges": [edge], "shape": shape, "size": 2.0}),
        );

        assert_eq!(step_answered(&report), 4, "{report:?}");
        assert!(report.notes.is_empty(), "{:?}", report.notes);
        holds_a_volume_of(&mut model, 12000.0 - 40.0 * taken_off(shape, 2.0));
    }
}

#[test]
fn several_edges_are_blended_in_one_step() {
    for shape in ["fillet", "chamfer"] {
        let mut model = a_block();
        let both = the_long_top_edges(&mut model);

        model.done(
            "blend_edges",
            json!({"edges": both, "shape": shape, "size": 2.0}),
        );

        assert_eq!(steps_in_effect(&model), 4);
        assert!(
            matches!(model.last_step(), Operation::Blend { edges, .. } if edges.len() == 2),
            "{:?}",
            model.last_step()
        );
        holds_a_volume_of(&mut model, 12000.0 - 80.0 * taken_off(shape, 2.0));
        model.done("undo", json!({}));
        holds_a_volume_of(&mut model, 12000.0);
    }
}

#[test]
fn a_blend_laid_smaller_than_asked_says_so() {
    let mut model = a_block();
    let [edge, _] = the_long_top_edges(&mut model);

    let report = model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "chamfer", "size": 50.0}),
    );

    let notes = notes_of(&report);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["note"], "blend_reduced", "{notes:?}");
    assert_eq!(notes[0]["step"], 4, "{notes:?}");
    assert_eq!(notes[0]["asked"], 50.0, "{notes:?}");
    let taken = notes[0]["taken"].as_f64().expect("the size taken");
    assert!(
        (taken - 10.0).abs() < 1e-6,
        "the block is 10 thick: {notes:?}"
    );
    holds_a_volume_of(&mut model, 12000.0 - 40.0 * taken_off("chamfer", 10.0));
}

#[test]
fn a_size_is_in_millimetres_and_may_be_a_formula() {
    let mut model = a_rectangle();
    model.done(
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 80.0}),
    );
    model.done("set_variable", json!({"name": "round", "value": 1.0}));
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    let read = body(&mut model);
    let edge = name_of(&edge_between(&read, [0.0, 0.0, 10.0], [80.0, 0.0, 10.0]));

    model.done(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": "round * 2"}),
    );
    holds_a_volume_of(&mut model, 48000.0 - 80.0 * taken_off("fillet", 2.0));

    model.done("set_variable", json!({"name": "round", "value": 1.5}));
    holds_a_volume_of(&mut model, 48000.0 - 80.0 * taken_off("fillet", 3.0));
}

#[test]
fn an_edge_the_part_has_not_is_refused_by_name() {
    let mut model = a_block();
    let [edge, _] = the_long_top_edges(&mut model);

    for name in ["edge 99", "edge 0", "face 1", "the top one"] {
        let said = model.refused(
            "blend_edges",
            json!({"edges": [edge, name], "shape": "fillet", "size": 2.0}),
        );
        assert!(
            said.contains(name) && said.contains("describe_body"),
            "{name}: {said}"
        );
    }

    model.done("undo", json!({}));
    let said = model.refused(
        "blend_edges",
        json!({"edges": [edge], "shape": "fillet", "size": 2.0}),
    );
    assert!(
        said.contains(&edge) && said.contains("describe_body"),
        "gone with the step undone: {said}"
    );
}

#[test]
fn a_list_or_a_size_that_does_not_do_is_refused() {
    let mut model = a_block();
    let [edge, _] = the_long_top_edges(&mut model);

    for (edges, size, words) in [
        (json!([edge, edge]), 2.0, "twice"),
        (json!([]), 2.0, "at least one"),
        (json!([edge]), 0.0, "more than zero"),
        (json!([edge]), -2.0, "more than zero"),
    ] {
        let said = model.refused(
            "blend_edges",
            json!({"edges": edges, "shape": "fillet", "size": size}),
        );
        assert!(said.contains(words), "{edges} of {size}: {said}");
    }
}

#[test]
fn a_blend_the_kernel_declines_is_refused_in_plain_words() {
    let mut model = Model::with_a_sketch();
    model.done(
        "draw_ellipse",
        json!({
            "sketch": 1,
            "center": at(60.0, 10.0),
            "first_end": at(80.0, 10.0),
            "reach": at(60.0, 20.0),
        }),
    );
    model.done(
        "extrude",
        json!({"sketch": 1, "distance": 10.0, "mode": "add"}),
    );
    holds_a_volume_of(&mut model, PI * 20.0 * 10.0 * 10.0);
    let rim = name_of(&edges(&body(&mut model))[0]);

    let said = model.refused(
        "blend_edges",
        json!({"edges": [rim], "shape": "chamfer", "size": 1.0}),
    );

    assert!(said.contains("cannot be built"), "{said}");
    is_in_plain_words(&said);
}
