//! A model looks at the part: `look_at_part {views?, names?, only?, sketch?}`
//! changes nothing and comes back with a picture per view, drawn by whoever
//! has a GPU behind the port `larissa_mcp::Pictures`.
//!
//! ```text
//! pub enum View { Front, Top, Side, ThreeQuarter }     // "front", "top", "side", "three_quarter"
//! pub enum Thing {                                     // `body`: rank in PartDocument::bodies
//!     Face { body: usize, face: usize },               // as Body::faces numbers it
//!     Edge { body: usize, edge: EdgeName },
//!     Corner { body: usize, corner: VertexName },
//!     Dimension { sketch: usize, target: DimensionTarget },   // rank in PartDocument::sketches
//! }
//! pub struct Named { pub name: String, pub thing: Thing }
//! pub struct Asked<'a> {
//!     pub part: &'a PartDocument,
//!     pub views: Vec<View>,
//!     pub names: Vec<Named>,        // what is to be written, the names resolved here
//!     pub sketch: Option<usize>,    // the one given, drawn whole over the matter
//!     pub sketches: Vec<usize>,     // the others to draw, where the matter hides them not
//!     pub lit: bool,                // whether those are lit too, which `only` asks
//! }
//! pub struct Taken { pub view: View, pub png: Vec<u8>, pub written: Vec<String>,
//!                    pub hidden: Vec<String>, pub left_off: Vec<String>,
//!                    pub not_drawn: Vec<String> }
//! pub enum NoPicture { NoGpu, .. }
//! pub trait Pictures {
//!     fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture>;
//!     fn thumbnail(&mut self, part: &PartDocument) -> Option<larissa_part::Picture>;
//! }
//! Session::with_pictures(self, pictures: impl Pictures + Send + 'static) -> Self
//! Report::pictures: Vec<Shown>      // `Shown { view: View, png: Vec<u8> }`, never in the JSON
//! ```
//!
//! All of these derive `Debug` and `PartialEq` where they can, `View` `Copy`.
//! The answer is `{"views": [{"view", "written", "hidden", "left_off",
//! "not_drawn"}]}`, a list of names each, empty ones included; what is said
//! besides when something is left out is in `what_a_picture_leaves_out.rs`. A session given no `Pictures` has
//! no GPU: the refusal says no graphics processor is there and that `read_part`
//! still works. That of an empty part says there is nothing to see.
//!
//! - all four views, with the names of the faces and of the edges, when nothing
//!   is said — `left_to_itself_it_shows_four_views_with_faces_and_edges_named`
//! - the views asked, in the order asked — `the_views_asked_are_those_given`
//! - `names` picks the kinds written, `sketch` says whose dimensions; given
//!   alone it asks for them, and dimensions without it are refused —
//!   `each_kind_of_name_is_asked_for_by_name`,
//!   `the_dimensions_are_those_of_the_sketch_given`
//! - `only` writes just those and lights them; not with `names` —
//!   `only_writes_just_those_and_lights_them`,
//!   `only_and_names_are_not_given_together`
//! - each name handed over stands for what the commands call so, over every
//!   body of an import too — `a_name_written_is_of_what_the_commands_call_so`
//! - what nobody drew, a view nobody knows, and a part with nothing in it are
//!   refused — `what_is_not_there_is_refused_by_name`,
//!   `a_part_with_nothing_to_see_is_refused`
//! - a drawing alone is worth a picture — `a_drawing_alone_is_shown`
//! - what each view shows, hides and leaves off is told apart —
//!   `each_view_tells_what_it_shows_what_it_hides_and_what_it_leaves_off`
//! - without a GPU it says so in plain words, and the rest goes on —
//!   `without_a_gpu_it_is_said_and_the_text_still_works`
//! - looking changes nothing, and no picture is in the JSON of the report —
//!   `looking_changes_nothing_and_the_report_holds_no_picture`

mod a_model_at_work;

use std::sync::{Arc, Mutex};

use a_model_at_work::imports::{THE_STEP_FILE, a_drawing_alone, two_solids_in_step};
use a_model_at_work::matter::{body, edges, faces, is_in_plain_words, name_of, vector};
use a_model_at_work::rich_part::a_rich_part;
use a_model_at_work::{Disk, Model};
use glam::DVec3;
use larissa_mcp::{Asked, NoPicture, Pictures, Report, Taken, Thing, View};
use larissa_part::{Files, PartDocument, Picture};
use larissa_sketch::DimensionTarget;
use serde_json::{Value, json};

/// What was asked of the port, each thing read back off the part handed with
/// it: a face by the place on it, an edge by its two ends, in millimetres.
#[derive(Clone, Debug, PartialEq)]
enum Stands {
    Face(DVec3),
    Edge([DVec3; 2]),
    Corner(DVec3),
    Dimension(usize, DimensionTarget),
}

#[derive(Clone, Debug)]
struct Order {
    views: Vec<View>,
    things: Vec<(String, Stands)>,
    lit: bool,
}

impl Order {
    fn names(&self) -> Vec<String> {
        self.things.iter().map(|(name, _)| name.clone()).collect()
    }
}

#[derive(Clone, Default)]
struct Drawer {
    orders: Arc<Mutex<Vec<Order>>>,
    has_no_gpu: bool,
}

impl Drawer {
    fn the_order(&self) -> Order {
        let orders = self.orders.lock().expect("the orders");
        assert_eq!(orders.len(), 1, "one order was expected: {orders:?}");
        orders[0].clone()
    }
}

fn stands(part: &PartDocument, thing: &Thing) -> Stands {
    let scale = part.scale();
    match thing {
        Thing::Face { body, face } => {
            let point = part.bodies()[*body].point_on(*face).expect("a face");
            Stands::Face(point.at * scale)
        }
        Thing::Edge { body, edge } => {
            let edges = part.bodies()[*body].edges();
            let found = edges.iter().find(|laid| laid.name == *edge);
            Stands::Edge(found.expect("an edge").ends.map(|end| end * scale))
        }
        Thing::Corner { body, corner } => {
            let corners = part.bodies()[*body].drawn_vertices();
            let found = corners.iter().find(|drawn| drawn.name == *corner);
            Stands::Corner(found.expect("a corner").point * scale)
        }
        Thing::Dimension { sketch, target } => Stands::Dimension(*sketch, *target),
    }
}

fn the_png_of(view: View) -> Vec<u8> {
    format!("the picture of {view:?}").into_bytes()
}

impl Pictures for Drawer {
    /// The first name is written, the second hidden and the third left off, one
    /// further on in each view.
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        if self.has_no_gpu {
            return Err(NoPicture::NoGpu);
        }
        let order = Order {
            views: asked.views.clone(),
            things: asked
                .names
                .iter()
                .map(|named| (named.name.clone(), stands(asked.part, &named.thing)))
                .collect(),
            lit: asked.lit,
        };
        let names = order.names();
        self.orders.lock().expect("the orders").push(order);
        let nth = |rank: usize| names.get(rank).cloned().into_iter().collect::<Vec<_>>();
        let taken = asked.views.iter().enumerate().map(|(rank, view)| Taken {
            view: *view,
            png: the_png_of(*view),
            written: nth(rank),
            hidden: nth(rank + 1),
            left_off: nth(rank + 2),
            not_drawn: nth(rank + 3),
        });
        Ok(taken.collect())
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        None
    }
}

/// That model's part as its file holds it, open for a model that can look.
fn seen_by(drawer: &Drawer, model: &Model) -> Model {
    let disk = model.disk.clone();
    let session = Model::session_on(&disk).with_pictures(drawer.clone());
    let mut looking = Model::served_by(session, disk);
    looking.done("open_part", json!({"path": model.path()}));
    looking
}

fn looked_at(model: &Model, arguments: Value) -> (Order, Report) {
    let drawer = Drawer::default();
    let report = seen_by(&drawer, model).done("look_at_part", arguments);
    (drawer.the_order(), report)
}

const ALL_FOUR: [View; 4] = [View::Front, View::Top, View::Side, View::ThreeQuarter];

fn named(list: Vec<Value>) -> Vec<String> {
    list.iter().map(name_of).collect()
}

#[test]
fn left_to_itself_it_shows_four_views_with_faces_and_edges_named() {
    let mut model = a_rich_part();
    let (order, report) = looked_at(&model, json!({}));

    assert_eq!(order.views, ALL_FOUR);
    let body = body(&mut model);
    let mut expected = named(faces(&body));
    expected.extend(named(edges(&body)));
    assert_eq!(order.names(), expected, "faces, then edges");
    assert!(!order.lit, "nothing is lit when nothing is picked out");
    let shown: Vec<(View, Vec<u8>)> = report
        .pictures
        .into_iter()
        .map(|shown| (shown.view, shown.png))
        .collect();
    assert_eq!(shown, ALL_FOUR.map(|view| (view, the_png_of(view))));
}

#[test]
fn the_views_asked_are_those_given() {
    let model = a_rich_part();
    let asked = json!({"views": ["three_quarter", "side"]});

    let (order, report) = looked_at(&model, asked);

    assert_eq!(order.views, [View::ThreeQuarter, View::Side]);
    assert_eq!(report.pictures.len(), 2);
}

#[test]
fn each_kind_of_name_is_asked_for_by_name() {
    let mut model = a_rich_part();
    let body = body(&mut model);
    let corners = named(body["corners"].as_array().expect("corners").clone());

    for (kinds, expected) in [
        (json!(["faces"]), named(faces(&body))),
        (json!(["edges"]), named(edges(&body))),
        (json!(["corners"]), corners),
        (json!([]), Vec::new()),
    ] {
        let (order, _) = looked_at(&model, json!({"names": kinds}));
        assert_eq!(order.names(), expected, "asked for {kinds}");
    }
}

#[test]
fn the_dimensions_are_those_of_the_sketch_given() {
    let model = a_rich_part();
    let first = model.in_the_file().sketches()[0].dimensions().to_vec();
    let expected: Vec<_> = first
        .iter()
        .enumerate()
        .map(|(rank, laid)| {
            let name = format!("dimension {}", rank + 1);
            (name, Stands::Dimension(0, laid.target))
        })
        .collect();
    assert_eq!(expected.len(), 2);

    for asked in [
        json!({"names": ["dimensions"], "sketch": 1}),
        json!({"sketch": 1}),
        json!({"only": ["dimension 1", "dimension 2"], "sketch": 1}),
    ] {
        let (order, _) = looked_at(&model, asked.clone());
        assert_eq!(order.things, expected, "{asked}");
    }
    let (second, _) = looked_at(&model, json!({"sketch": 2}));
    assert_eq!(second.names(), ["dimension 1"]);
    assert!(matches!(second.things[0].1, Stands::Dimension(1, _)));

    let drawer = Drawer::default();
    let mut looking = seen_by(&drawer, &model);
    for asked in [
        json!({"names": ["dimensions"]}),
        json!({"only": ["dimension 1"]}),
    ] {
        let said = looking.refused("look_at_part", asked);
        assert!(said.contains("sketch"), "it asks for no sketch: {said}");
    }
    let said = looking.refused("look_at_part", json!({"sketch": 9}));
    assert!(said.contains("no sketch 9"), "{said}");
    let said = looking.refused(
        "look_at_part",
        json!({"only": ["dimension 7"], "sketch": 1}),
    );
    assert!(said.contains("dimension 7"), "{said}");
}

#[test]
fn only_writes_just_those_and_lights_them() {
    let model = a_rich_part();

    let (order, _) = looked_at(&model, json!({"only": ["edge 7", "face 2", "corner 1"]}));

    assert_eq!(order.names(), ["edge 7", "face 2", "corner 1"]);
    assert!(order.lit, "what is picked out is lit");
    assert_eq!(order.views, ALL_FOUR);
}

#[test]
fn only_and_names_are_not_given_together() {
    let drawer = Drawer::default();
    let mut model = seen_by(&drawer, &a_rich_part());

    let said = model.refused(
        "look_at_part",
        json!({"only": ["edge 7"], "names": ["faces"]}),
    );

    assert!(said.contains("only") && said.contains("names"), "{said}");
}

/// Holds each thing of an order to what `describe_body` says of its name.
fn is_what_the_commands_call_so(order: &Order, body: &Value) {
    assert!(!order.things.is_empty());
    let near = |one: DVec3, other: DVec3| one.distance(other) < 1e-6;
    for (name, stands) in &order.things {
        let entry = |list: &str| {
            let list = body[list].as_array().expect("a list");
            let found = list.iter().find(|entry| entry["name"] == name.as_str());
            found.unwrap_or_else(|| panic!("no {name}")).clone()
        };
        let is_so = match stands {
            Stands::Face(at) => near(*at, vector(&entry("faces")["point"])),
            Stands::Corner(at) => near(*at, vector(&entry("corners")["at"])),
            Stands::Edge([from, to]) => {
                let edge = entry("edges");
                near(*from, vector(&edge["from"])) && near(*to, vector(&edge["to"]))
            }
            Stands::Dimension(..) => false,
        };
        assert!(is_so, "{name} is handed over as {stands:?}");
    }
}

#[test]
fn a_name_written_is_of_what_the_commands_call_so() {
    let mut rich = a_rich_part();
    let everything = json!({"names": ["faces", "edges", "corners"]});
    let (order, _) = looked_at(&rich, everything.clone());
    is_what_the_commands_call_so(&order, &body(&mut rich));

    let disk = Disk::empty();
    disk.write(THE_STEP_FILE.as_ref(), two_solids_in_step().as_bytes())
        .expect("the file is laid");
    let mut two = Model::on(disk);
    two.done("open_part", json!({"path": THE_STEP_FILE}));
    let body = body(&mut two);
    let (order, _) = looked_at(&two, everything);
    assert!(
        order.names().contains(&"face 7".to_string()),
        "the second solid has no name: {:?}",
        order.names()
    );
    is_what_the_commands_call_so(&order, &body);
}

#[test]
fn what_is_not_there_is_refused_by_name() {
    let drawer = Drawer::default();
    let mut model = seen_by(&drawer, &a_rich_part());

    for (asked, word) in [
        (json!({"only": ["edge 99"]}), "edge 99"),
        (json!({"only": ["face 1", "face 0"]}), "face 0"),
        (json!({"only": ["corner 99"]}), "corner 99"),
        (json!({"only": ["the lid"]}), "the lid"),
        (json!({"only": []}), "only"),
        (json!({"views": []}), "views"),
        (json!({"views": ["behind"]}), "behind"),
        (json!({"names": ["screws"]}), "screws"),
        (json!({"zoom": 2}), "zoom"),
    ] {
        let said = model.refused("look_at_part", asked.clone());
        assert!(
            said.contains(word),
            "{asked}: the refusal is not of {word}: {said}"
        );
        is_in_plain_words(&said);
    }
    let orders = drawer.orders.lock().expect("the orders");
    assert!(orders.is_empty(), "drawn all the same: {orders:?}");
}

#[test]
fn a_part_with_nothing_to_see_is_refused() {
    let drawer = Drawer::default();
    let mut empty = seen_by(&drawer, &Model::with_a_part());

    let said = empty.refused("look_at_part", json!({}));

    assert!(
        said.contains("nothing to see"),
        "it does not say the part is empty: {said}"
    );
    assert!(drawer.orders.lock().expect("the orders").is_empty());
    let nothing_open = Model::new()
        .ask("look_at_part", json!({}))
        .expect_err("nothing was looked at")
        .to_string();
    assert!(nothing_open.contains("no part is open"), "{nothing_open}");
}

#[test]
fn a_drawing_alone_is_shown() {
    let (order, report) = looked_at(&a_drawing_alone(), json!({"views": ["top"]}));

    assert!(order.things.is_empty(), "{order:?}");
    assert_eq!(report.pictures.len(), 1);
}

#[test]
fn each_view_tells_what_it_shows_what_it_hides_and_what_it_leaves_off() {
    let model = a_rich_part();

    let (_, report) = looked_at(
        &model,
        json!({"views": ["front", "three_quarter"], "names": ["faces"]}),
    );

    assert_eq!(
        report.answer,
        Some(json!({
            "views": [
                {
                    "view": "front",
                    "written": ["face 1"], "hidden": ["face 2"], "left_off": ["face 3"],
                    "not_drawn": ["face 4"],
                },
                {
                    "view": "three_quarter",
                    "written": ["face 2"], "hidden": ["face 3"], "left_off": ["face 4"],
                    "not_drawn": ["face 5"],
                },
            ],
            "sketches_not_drawn": ["sketch 1", "sketch 2"],
        }))
    );
    let (_, report) = looked_at(&model, json!({"views": ["top"], "names": []}));
    assert_eq!(
        report.answer,
        Some(json!({
            "views": [
                {"view": "top", "written": [], "hidden": [], "left_off": [], "not_drawn": []},
            ],
            "sketches_not_drawn": ["sketch 1", "sketch 2"],
        }))
    );
}

#[test]
fn without_a_gpu_it_is_said_and_the_text_still_works() {
    let blind = Drawer {
        has_no_gpu: true,
        ..Drawer::default()
    };
    let rich = a_rich_part();
    let given_none = rich.copy();

    for mut model in [seen_by(&blind, &rich), given_none] {
        let said = model.refused("look_at_part", json!({}));

        assert!(
            said.contains("graphics") && said.contains("read_part"),
            "it does not say what is missing and what still works: {said}"
        );
        assert!(!said.contains("NoGpu"), "a case is said: {said}");
        assert!(model.done("read_part", json!({})).answer.is_some());
        model.done("undo", json!({}));
    }
}

#[test]
fn looking_changes_nothing_and_the_report_holds_no_picture() {
    let drawer = Drawer::default();
    let mut model = seen_by(&drawer, &a_rich_part());
    let before = model.standing();

    let report = model.done("look_at_part", json!({}));

    assert_eq!(before, model.standing(), "looking wrote something");
    let said = serde_json::to_value(&report).expect("a report is written");
    let fields: Vec<&String> = said.as_object().expect("an object").keys().collect();
    assert_eq!(fields, ["answer", "done", "version"], "{said}");
}
