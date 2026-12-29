//! What `look_at_part` leaves out is said, and never at length: names past a
//! number are counted, sketches not drawn are named, and a sketch given is
//! always drawn (#1368, after its review).
//!
//! - past 150 names of a kind in a view, as in `read_part`, the rest is a
//!   count, those written being kept first. A view then holds, besides its
//!   lists, `more`: by list, then by kind, how many were cut from it, as in
//!   `{"more": {"hidden": {"faces": 52}}}`; without a cut there is no `more` —
//!   `past_a_number_the_names_of_a_kind_are_counted`
//! - the sketch given is drawn with or without dimensions, and one whose step is
//!   broken is drawn as if nothing were made from it. Those made into matter are
//!   not, and are named once for all the views, in `sketches_not_drawn`, which is
//!   left out when there are none — `a_sketch_not_drawn_is_named_once`,
//!   `a_sketch_with_no_dimension_is_drawn_when_it_is_given`,
//!   `a_sketch_whose_step_is_broken_is_drawn`
//! - `sketch` beside names that hold no dimension means nothing, and is refused
//!   in words — `a_sketch_given_for_nothing_is_refused`
//!
//! That the picture then shows the sketch is in
//! `crates/app/tests/the_pictures_a_model_gets.rs`. A step that raised nothing
//! without being broken — no test: every command that would lay one refuses it.

mod a_model_at_work;

use std::sync::{Arc, Mutex};

use a_model_at_work::imports::{a_drawing_alone, beside_a_file};
use a_model_at_work::matter::{
    a_block, a_block_with_a_pocket, holds_a_volume_of, is_in_plain_words,
};
use a_model_at_work::rich_part::a_rich_part;
use a_model_at_work::{Model, at, texts};
use glam::{DVec2, DVec3};
use larissa_mcp::{Asked, NoPicture, Pictures, Taken};
use larissa_part::{PartDocument, Picture};
use larissa_solid::Body;
use larissa_solid::profile::{Contour, Frame, Loop, Profile};
use serde_json::{Value, json};

const MOST_NAMED: usize = 150;
const LISTS: [&str; 4] = ["written", "hidden", "left_off", "not_drawn"];

#[derive(Clone, Debug, PartialEq)]
struct Order {
    names: usize,
    sketch: Option<usize>,
    sketches: Vec<usize>,
}

/// Writes a name in five, leaves one off, does not draw one, and hides the rest.
#[derive(Clone, Default)]
struct Drawer(Arc<Mutex<Vec<Order>>>);

impl Pictures for Drawer {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        self.0.lock().expect("the orders").push(Order {
            names: asked.names.len(),
            sketch: asked.sketch,
            sketches: asked.sketches.clone(),
        });
        let of = |shares: &[usize]| {
            let names = asked.names.iter().enumerate();
            let those = names.filter(|(rank, _)| shares.contains(&(rank % 5)));
            those.map(|(_, named)| named.name.clone()).collect()
        };
        let views = asked.views.iter().map(|view| Taken {
            view: *view,
            png: Vec::new(),
            written: of(&[0]),
            left_off: of(&[1]),
            not_drawn: of(&[2]),
            hidden: of(&[3, 4]),
        });
        Ok(views.collect())
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        None
    }
}

fn seen_by(drawer: &Drawer, model: &Model) -> Model {
    let session = Model::session_on(&model.disk).with_pictures(drawer.clone());
    let mut looking = Model::served_by(session, model.disk.clone());
    looking.done("open_part", json!({"path": model.path()}));
    looking
}

fn looked_at(model: &Model, arguments: Value) -> (Order, Value) {
    let drawer = Drawer::default();
    let report = seen_by(&drawer, model).done("look_at_part", arguments);
    let order = drawer.0.lock().expect("the orders").remove(0);
    (order, report.answer.expect("an answer"))
}

/// An upright prism of 200 sides: 202 faces and 600 edges.
fn a_prism() -> Model {
    const SIDES: usize = 200;
    let corners: Vec<DVec2> = (0..SIDES)
        .map(|side| {
            let round = side as f64 / SIDES as f64 * std::f64::consts::TAU;
            DVec2::from_angle(round) * 100.0
        })
        .collect();
    let profile = Profile {
        exact: Some((Contour::straight(corners.clone()), Vec::new())),
        sampled: Loop::straight(&corners),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let prism = Body::default()
        .tool_raised(&profile, frame, DVec3::Z * 30.0)
        .expect("the prism is raised");
    let written = larissa_solid::step::of(&prism, 1.0).expect("the prism is written");
    let mut model = beside_a_file("/imports/prism.step", written.as_bytes());
    model.done("open_part", json!({"path": "/imports/prism.step"}));
    model
}

fn named_in(view: &Value, list: &str, kind: &str) -> usize {
    let names = texts(&view[list]).into_iter();
    names
        .filter(|name| name.split(' ').next() == Some(kind))
        .count()
}

#[test]
fn past_a_number_the_names_of_a_kind_are_counted() {
    let (order, answer) = looked_at(&a_prism(), json!({}));
    assert_eq!(order.names, 202 + 600);

    let views = answer["views"].as_array().expect("the views");
    assert_eq!(views.len(), 4);
    for view in views {
        for (kind, plural, there_are, written) in
            [("face", "faces", 202, 41), ("edge", "edges", 600, 120)]
        {
            let named: usize = LISTS.map(|list| named_in(view, list, kind)).iter().sum();
            let counted = LISTS.map(|list| view["more"][list][plural].as_u64().unwrap_or(0));
            let counted = counted.iter().sum::<u64>() as usize;
            assert_eq!(
                named, MOST_NAMED,
                "{named} {plural} of {there_are} are named"
            );
            assert_eq!(named + counted, there_are, "{plural}: {}", view["more"]);
            assert_eq!(named_in(view, "written", kind), written);
        }
    }

    let (_, answer) = looked_at(&a_block(), json!({}));
    assert!(answer["views"][0].get("more").is_none(), "{answer}");
}

#[test]
fn a_sketch_not_drawn_is_named_once() {
    let rich = a_rich_part();

    let (order, answer) = looked_at(&rich, json!({}));
    assert_eq!((order.sketch, order.sketches), (None, vec![2]));
    assert_eq!(
        answer["sketches_not_drawn"],
        json!(["sketch 1", "sketch 2"])
    );

    let (order, answer) = looked_at(&rich, json!({"sketch": 1}));
    assert_eq!((order.sketch, order.sketches), (Some(0), vec![2]));
    assert_eq!(answer["sketches_not_drawn"], json!(["sketch 2"]));
}

#[test]
fn a_sketch_with_no_dimension_is_drawn_when_it_is_given() {
    let (order, answer) = looked_at(&a_block(), json!({"sketch": 1}));

    assert_eq!(order.sketch, Some(0), "the sketch given is not handed over");
    assert!(answer.get("sketches_not_drawn").is_none(), "{answer}");

    let (order, answer) = looked_at(&a_drawing_alone(), json!({}));
    assert_eq!((order.sketch, order.sketches), (None, vec![0]));
    assert!(answer.get("sketches_not_drawn").is_none(), "{answer}");
}

#[test]
fn a_sketch_whose_step_is_broken_is_drawn() {
    let mut model = a_block();
    model.done("erase", json!({"sketch": 1, "of": ["line 1"]}));
    assert!(model.in_the_file().body().is_empty(), "the block stands");

    let (order, answer) = looked_at(&model, json!({}));

    assert_eq!(order.sketches, [0], "the picture is blank");
    assert!(answer.get("sketches_not_drawn").is_none(), "{answer}");
}

#[test]
fn a_sketch_whose_cut_takes_nothing_is_drawn() {
    let mut model = a_block_with_a_pocket();
    model.done(
        "move_elements",
        json!({"sketch": 2, "elements": ["circle 1"], "by": at(200.0, 0.0)}),
    );
    holds_a_volume_of(&mut model, 12000.0);

    let (order, answer) = looked_at(&model, json!({}));

    assert_eq!(order.sketches, [1], "the cut's sketch is among those drawn");
    assert_eq!(
        answer["sketches_not_drawn"],
        json!(["sketch 1"]),
        "{answer}"
    );
}

#[test]
fn a_sketch_given_for_nothing_is_refused() {
    let drawer = Drawer::default();
    let mut model = seen_by(&drawer, &a_rich_part());

    for asked in [
        json!({"sketch": 1, "names": ["faces", "edges"]}),
        json!({"sketch": 1, "only": ["edge 7", "face 2"]}),
    ] {
        let said = model.refused("look_at_part", asked.clone());
        assert!(
            said.contains("sketch") && said.contains("dimension"),
            "{asked}: it does not say what sketch goes with: {said}"
        );
        is_in_plain_words(&said);
    }
    assert!(drawer.0.lock().expect("the orders").is_empty());

    for asked in [
        json!({"sketch": 1, "names": ["faces", "dimensions"]}),
        json!({"sketch": 1, "only": ["edge 7", "dimension 1"]}),
    ] {
        model.done("look_at_part", asked);
    }
}
