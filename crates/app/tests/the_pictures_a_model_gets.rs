//! The pictures of a part as a GPU draws them for a model:
//! `larissa_app::picture::Photographer`, which is `larissa_mcp::Pictures`.
//!
//! `Photographer::new()` opens nothing: the device is opened, with no window,
//! at the first picture, and `NoPicture::NoGpu` is answered when there is none.
//! The names are placed by `picture::labels::place`, from the very
//! `labels::Eye::of(part, names, view, width, height)` of the picture's own size.
//!
//! These want a GPU adapter. Without one they print that they were skipped and
//! pass, unless `CAO_REQUIRE_GPU=1` is set, which turns the skip into a
//! failure, as `crates/render/tests/lit_edges.rs` has it.
//!
//! - a PNG for each view, about 1000 pixels on its long side, no two alike —
//!   `each_view_is_a_picture_of_its_own`
//! - names are really written on it — `the_names_are_written_on_the_picture`
//! - the edges of the matter are drawn darker than its faces, so that its shape
//!   reads — `the_edges_of_the_matter_are_drawn_dark`
//! - what is picked out is lit where it stands and the rest is left as it was —
//!   `a_face_picked_out_is_lit`, `an_edge_picked_out_is_lit`
//! - what the matter hides is never lit through it, however thin the matter: a
//!   thing hidden whole changes nothing, and an edge half hidden is lit over the
//!   other half — `an_edge_hidden_by_a_thin_plate_is_not_lit`,
//!   `an_edge_half_hidden_is_lit_where_it_shows`
//! - the sketch given is drawn over the matter with no dimension asked, and the
//!   others handed over are drawn — `the_sketch_given_is_drawn_over_the_matter`
//! - what it says it wrote is what the placing says —
//!   `what_is_said_to_be_written_is_what_was_placed`

use egui::{Pos2, pos2};
use glam::DVec3;
use larissa_app::picture::Photographer;
use larissa_app::picture::labels::Eye;
use larissa_mcp::{Asked, Command, Named, NoPicture, Pictures, Session, Taken, Thing, View};
use larissa_part::{InMemoryFiles, PartDocument};
use serde_json::{Value, json};

fn made_by(commands: &[(&str, Value)]) -> PartDocument {
    let mut session = Session::new(
        InMemoryFiles::default(),
        chrono::Utc::now,
        Some("/parts".into()),
    );
    let first = [("create_part", json!({"name": "Bracket"}))];
    for (name, arguments) in first.iter().chain(commands) {
        Command::read(name, arguments.clone())
            .and_then(|command| session.carry_out(command))
            .unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
    }
    session.document().expect("a part is open").clone()
}

/// Boxes standing on the ground, each from a corner to the opposite, that high.
fn boxes(sizes: &[([f64; 2], [f64; 2], f64)]) -> PartDocument {
    let commands = sizes
        .iter()
        .zip(1..)
        .flat_map(|((from, to, height), sketch)| {
            let corner = json!({"x": from[0], "y": from[1]});
            let opposite = json!({"x": to[0], "y": to[1]});
            [
                ("start_sketch", json!({"plane": "xy"})),
                (
                    "draw_rectangle",
                    json!({"sketch": sketch, "corner": corner, "opposite": opposite}),
                ),
                (
                    "extrude",
                    json!({"sketch": sketch, "distance": height, "mode": "add"}),
                ),
            ]
        });
    made_by(&commands.collect::<Vec<_>>())
}

/// 40 along x, 30 along y, 20 up.
fn a_box() -> PartDocument {
    boxes(&[([0.0, 0.0], [40.0, 30.0], 20.0)])
}

struct Image {
    taken: Taken,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Image {
    fn of(taken: Taken) -> Self {
        let read = eframe::icon_data::from_png_bytes(&taken.png).expect("a PNG that reads");
        Self {
            taken,
            width: read.width,
            height: read.height,
            rgba: read.rgba,
        }
    }

    fn at(&self, at: Pos2) -> [i32; 3] {
        let (x, y) = (at.x.round() as u32, at.y.round() as u32);
        assert!(x < self.width && y < self.height, "{at} is off the picture");
        let start = ((y * self.width + x) * 4) as usize;
        [0, 1, 2].map(|channel| i32::from(self.rgba[start + channel]))
    }

    fn light_at(&self, at: Pos2) -> i32 {
        self.at(at).iter().sum()
    }

    /// The pixels plainly of another colour than in the other picture.
    fn changed_since(&self, other: &Self) -> Vec<Pos2> {
        assert_eq!((self.width, self.height), (other.width, other.height));
        (0..self.height)
            .flat_map(|y| (0..self.width).map(move |x| pos2(x as f32, y as f32)))
            .filter(|at| are_apart(self.at(*at), other.at(*at)))
            .collect()
    }

    fn place(&self, part: &PartDocument, at: DVec3) -> Pos2 {
        let eye = Eye::of(part, &[], self.taken.view, self.width, self.height);
        let aspect = self.width as f32 / self.height as f32;
        let ndc = eye
            .camera
            .view_projection(aspect)
            .project_point3(at.as_vec3());
        pos2(
            (ndc.x + 1.0) * 0.5 * self.width as f32,
            (1.0 - ndc.y) * 0.5 * self.height as f32,
        )
    }
}

fn are_apart(one: [i32; 3], other: [i32; 3]) -> bool {
    let apart = one
        .iter()
        .zip(other)
        .map(|(one, other)| (one - other).abs());
    apart.max().is_some_and(|most| most >= 24)
}

/// Nothing where there is no GPU to draw with, which is said and is a failure
/// where one is required.
fn drawn(part: &PartDocument, views: &[View], names: &[Named], lit: bool) -> Option<Vec<Image>> {
    taken(&Asked {
        part,
        views: views.to_vec(),
        names: names.to_vec(),
        sketch: None,
        sketches: Vec::new(),
        lit,
    })
}

fn taken(asked: &Asked<'_>) -> Option<Vec<Image>> {
    match Photographer::new().take(asked) {
        Ok(taken) => Some(taken.into_iter().map(Image::of).collect()),
        Err(NoPicture::NoGpu) => {
            assert!(
                std::env::var("CAO_REQUIRE_GPU").as_deref() != Ok("1"),
                "no GPU adapter was found though CAO_REQUIRE_GPU=1 asks for one",
            );
            println!("skipped: no GPU adapter here to draw a picture with");
            None
        }
        Err(other) => panic!("the picture was not taken: {other:?}"),
    }
}

fn seen_from(part: &PartDocument, view: View, names: &[Named], lit: bool) -> Option<Image> {
    drawn(part, &[view], names, lit).map(|mut images| images.remove(0))
}

fn the_face_looking(part: &PartDocument, way: DVec3) -> Named {
    let faces = part.body().faces();
    let looks = |face: &usize| {
        let point = part.body().point_on(*face).expect("a face");
        point.normal.distance(way) < 1e-6
    };
    let rank = faces.iter().position(looks).expect("a face looks that way");
    Named {
        name: format!("face {}", rank + 1),
        thing: Thing::Face {
            body: 0,
            face: faces[rank],
        },
    }
}

/// The edge whose middle that is.
fn the_edge_at(part: &PartDocument, middle: DVec3) -> Named {
    let edges = part.body().edges();
    let rank = edges
        .iter()
        .position(|edge| edge.ends[0].midpoint(edge.ends[1]).distance(middle) < 1e-6)
        .expect("an edge has its middle there");
    Named {
        name: format!("edge {}", rank + 1),
        thing: Thing::Edge {
            body: 0,
            edge: edges[rank].name.clone(),
        },
    }
}

const ALL_FOUR: [View; 4] = [View::Front, View::Top, View::Side, View::ThreeQuarter];

#[test]
fn each_view_is_a_picture_of_its_own() {
    let Some(images) = drawn(&a_box(), &ALL_FOUR, &[], false) else {
        return;
    };

    let views: Vec<View> = images.iter().map(|image| image.taken.view).collect();
    assert_eq!(views, ALL_FOUR);
    for (rank, image) in images.iter().enumerate() {
        let long = image.width.max(image.height);
        assert!(
            (900..=1200).contains(&long),
            "{} by {}",
            image.width,
            image.height
        );
        let ground = image.at(pos2(1.0, 1.0));
        let middle = image.at(pos2(image.width as f32 / 2.0, image.height as f32 / 2.0));
        assert!(
            are_apart(ground, middle),
            "{:?}: nothing stands in the middle",
            image.taken.view
        );
        for other in &images[rank + 1..] {
            assert!(
                image.taken.png != other.taken.png,
                "{:?} and {:?} are one picture",
                image.taken.view,
                other.taken.view
            );
        }
    }
}

#[test]
fn the_names_are_written_on_the_picture() {
    let part = a_box();
    let names = [
        the_face_looking(&part, DVec3::NEG_Y),
        the_edge_at(&part, DVec3::new(20.0, 0.0, 20.0)),
    ];
    let Some(bare) = seen_from(&part, View::Front, &[], false) else {
        return;
    };
    let again = seen_from(&part, View::Front, &[], false).expect("a GPU is there");
    let written = seen_from(&part, View::Front, &names, false).expect("a GPU is there");

    assert!(
        again.changed_since(&bare).is_empty(),
        "the same picture is not drawn twice alike"
    );
    let changed = written.changed_since(&bare).len();
    let whole = (bare.width * bare.height) as usize;
    assert!(
        (100..whole / 5).contains(&changed),
        "two names change {changed} pixels of {whole}"
    );
}

#[test]
fn the_edges_of_the_matter_are_drawn_dark() {
    let part = a_box();
    let Some(image) = seen_from(&part, View::ThreeQuarter, &[], false) else {
        return;
    };

    for (edge, faces) in [
        (
            DVec3::new(20.0, 0.0, 20.0),
            [DVec3::new(20.0, 0.0, 14.0), DVec3::new(20.0, 6.0, 20.0)],
        ),
        (
            DVec3::new(40.0, 0.0, 10.0),
            [DVec3::new(34.0, 0.0, 10.0), DVec3::new(40.0, 6.0, 10.0)],
        ),
    ] {
        let at = image.place(&part, edge);
        let around = (-3..=3).flat_map(|x| (-3..=3).map(move |y| egui::vec2(x as f32, y as f32)));
        let darkest = around.map(|by| image.light_at(at + by)).min();
        let darkest = darkest.expect("pixels");
        for face in faces {
            let beside = image.light_at(image.place(&part, face));
            assert!(
                darkest * 10 < beside * 7,
                "the edge at {edge} is {darkest} and the face beside it {beside}"
            );
        }
    }
}

#[test]
fn a_face_picked_out_is_lit() {
    let part = a_box();
    let top = [the_face_looking(&part, DVec3::Z)];
    let Some(plain) = seen_from(&part, View::ThreeQuarter, &top, false) else {
        return;
    };
    let lit = seen_from(&part, View::ThreeQuarter, &top, true).expect("a GPU is there");

    let changes = |at: DVec3| {
        let at = lit.place(&part, at);
        are_apart(lit.at(at), plain.at(at))
    };
    let across = |x: f64, y: f64| DVec3::new(x * 40.0, y * 30.0, 20.0);
    let spots = [0.1, 0.3, 0.5, 0.7, 0.9].map(|x| [0.1, 0.5, 0.9].map(|y| across(x, y)));
    let shining = spots.iter().flatten().filter(|at| changes(**at)).count();
    assert!(shining >= 12, "{shining} spots of 15 of the top are lit");
    for beside in [DVec3::new(10.0, 0.0, 5.0), DVec3::new(40.0, 20.0, 5.0)] {
        assert!(!changes(beside), "a side of the box is lit, at {beside}");
    }
}

#[test]
fn an_edge_picked_out_is_lit() {
    let part = a_box();
    let edge = [the_edge_at(&part, DVec3::new(20.0, 0.0, 20.0))];
    let Some(plain) = seen_from(&part, View::ThreeQuarter, &edge, false) else {
        return;
    };
    let lit = seen_from(&part, View::ThreeQuarter, &edge, true).expect("a GPU is there");

    let changed = lit.changed_since(&plain);
    let along = |x: f64| lit.place(&part, DVec3::new(x, 0.0, 20.0));
    let shining = [4.0, 12.0, 20.0, 28.0, 36.0]
        .into_iter()
        .filter(|x| changed.iter().any(|at| at.distance(along(*x)) <= 3.0))
        .count();
    assert!(shining >= 4, "{shining} spots of 5 along the edge are lit");
    let elsewhere = lit.place(&part, DVec3::new(20.0, 30.0, 20.0));
    assert!(
        !changed.iter().any(|at| at.distance(elsewhere) <= 3.0),
        "the edge across the top is lit too"
    );
}

#[test]
fn what_is_said_to_be_written_is_what_was_placed() {
    let part = a_box();
    let names = [DVec3::NEG_Y, DVec3::Y, DVec3::Z].map(|way| the_face_looking(&part, way));
    let Some(image) = seen_from(&part, View::Front, &names, false) else {
        return;
    };

    assert_eq!(image.taken.written, [names[0].name.clone()]);
    let mut hidden = image.taken.hidden.clone();
    hidden.sort();
    let mut expected = [names[1].name.clone(), names[2].name.clone()];
    expected.sort();
    assert_eq!(hidden, expected);
    assert!(image.taken.left_off.is_empty());
}

#[test]
fn an_edge_hidden_by_a_thin_plate_is_not_lit() {
    let plate = boxes(&[([0.0, 0.0], [200.0, 200.0], 0.5)]);
    for (view, middle) in [
        (View::Top, DVec3::new(100.0, 0.0, 0.0)),
        (View::ThreeQuarter, DVec3::new(0.0, 100.0, 0.0)),
        (View::Front, DVec3::new(100.0, 200.0, 0.5)),
    ] {
        let underneath = [the_edge_at(&plate, middle)];
        let Some(bare) = seen_from(&plate, view, &[], false) else {
            return;
        };
        let lit = seen_from(&plate, view, &underneath, true).expect("a GPU is there");

        assert_eq!(lit.taken.hidden, [underneath[0].name.clone()], "{view:?}");
        let changed = lit.changed_since(&bare).len();
        assert_eq!(changed, 0, "{view:?}: the edge at {middle} shows through");
    }
}

#[test]
fn an_edge_half_hidden_is_lit_where_it_shows() {
    let part = boxes(&[
        ([0.0, 0.0], [100.0, 10.0], 50.0),
        ([-5.0, -5.0], [0.0, 10.0], 80.0),
        ([-2.0, -0.2], [50.0, -0.1], 70.0),
    ]);
    let edge = [the_edge_at(&part, DVec3::new(50.0, 0.0, 50.0))];
    let Some(bare) = seen_from(&part, View::Front, &[], false) else {
        return;
    };
    let lit = seen_from(&part, View::Front, &edge, true).expect("a GPU is there");

    assert_eq!(lit.taken.written, [edge[0].name.clone()]);
    let changed = lit.changed_since(&bare);
    let shining = |places: [f64; 4]| {
        let along = places.map(|x| lit.place(&part, DVec3::new(x, 0.0, 50.0)));
        let is_lit = |at: &&Pos2| changed.iter().any(|found| found.distance(**at) <= 2.0);
        along.iter().filter(is_lit).count()
    };
    assert_eq!(shining([60.0, 70.0, 85.0, 95.0]), 4, "it is lit in sight");
    assert_eq!(shining([5.0, 15.0, 30.0, 44.0]), 0, "it is lit behind");
}

#[test]
fn the_sketch_given_is_drawn_over_the_matter() {
    let mut commands = vec![
        ("start_sketch", json!({"plane": "xy"})),
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": {"x": 0, "y": 0}, "opposite": {"x": 40, "y": 30}}),
        ),
        (
            "draw_line",
            json!({"sketch": 1, "from": {"x": 10, "y": 10}, "to": {"x": 30, "y": 20}}),
        ),
    ];
    let flat = made_by(&commands);
    commands.push((
        "extrude",
        json!({"sketch": 1, "distance": 20, "mode": "add"}),
    ));
    let raised = made_by(&commands);
    let looked = |part: &PartDocument, sketch: Option<usize>, sketches: Vec<usize>| {
        let asked = Asked {
            part,
            views: vec![View::Top],
            names: Vec::new(),
            sketch,
            sketches,
            lit: false,
        };
        taken(&asked).map(|mut images| images.remove(0))
    };

    for (part, given, others) in [(&raised, Some(0), vec![]), (&flat, None, vec![0])] {
        let Some(without) = looked(part, None, Vec::new()) else {
            return;
        };
        let with = looked(part, given, others).expect("a GPU is there");
        let line = with.place(part, DVec3::new(20.0, 15.0, 0.0));
        let changed = with.changed_since(&without);
        assert!(
            changed.iter().any(|at| at.distance(line) <= 2.0),
            "the line across the sketch is not drawn, given as {given:?}"
        );
    }
}
