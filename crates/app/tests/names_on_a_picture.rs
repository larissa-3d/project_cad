//! Where the names go on a picture of the part, worked out with no GPU:
//! `larissa_app::picture::labels`.
//!
//! ```text
//! /// Whence a picture is taken, and how big it is in pixels.
//! pub struct Eye { pub camera: OrbitCamera, pub width: u32, pub height: u32 }
//! /// It frames the part, and the dimensions among `names`.
//! impl Eye { pub fn of(part: &PartDocument, names: &[Named], view: View,
//!                      width: u32, height: u32) -> Self }
//!
//! /// `measured` is the room a name takes, in pixels, its margins included.
//! pub fn place(part: &PartDocument, eye: &Eye, names: &[Named],
//!              measured: &dyn Fn(&str) -> egui::Vec2) -> Placed
//! pub struct Placed { pub labels: Vec<Label>, pub hidden: Vec<String>,
//!                     pub left_off: Vec<String>, pub not_drawn: Vec<String> }
//! /// `rect` is where the name is written, `tip` the pixel its line goes to.
//! pub struct Label { pub name: String, pub rect: egui::Rect, pub tip: egui::Pos2 }
//! ```
//!
//! `View`, `Named` and `Thing` are `larissa_mcp`'s; pixels run from the top
//! left. The front is the front of the orientation cube, seen from -y; the side
//! is its right, seen from +x; the three quarter is the corner a part opens on.
//!
//! - each view looks from where it says, the whole part inside it —
//!   `each_view_shows_the_faces_that_look_its_way`,
//!   `the_whole_part_is_inside_every_view`
//! - a name is written only of what is seen: a face or an edge behind the
//!   matter, or seen end on, is hidden, and the inside of a hole shows only
//!   where one looks into it — `only_the_edges_round_the_front_are_named_in_front`,
//!   `the_inside_of_a_hole_is_named_only_where_one_looks_into_it`
//! - the line goes to a point really on the thing —
//!   `each_line_goes_to_a_point_of_the_thing_it_names`
//! - names cover neither each other nor the border, and every name asked is
//!   written, hidden or left off, once —
//!   `names_do_not_cover_each_other_and_stay_inside`
//! - what is left off for want of room is said, and nothing that is seen is
//!   called hidden — `what_has_no_room_is_left_off_and_said`
//! - some 300 faces are placed in bounded time —
//!   `three_hundred_faces_are_placed_in_bounded_time`
//! - a dimension is named where its sketch faces the eye, and hidden where the
//!   sketch is seen edge on — `a_dimension_is_named_where_its_sketch_is_seen`
//! - a dimension asked for is part of what is framed, however far from the part
//!   it is written; one that is still off the picture is not said to want room
//!   — `a_dimension_written_far_from_the_part_is_in_the_picture`,
//!   `a_dimension_off_the_picture_is_not_said_to_want_room`
//! - hidden is behind the matter or end on, and what the part has nothing to
//!   draw for is told apart — `what_could_not_be_drawn_is_not_said_to_be_hidden`
//!
//! What thin matter hides is in `what_thin_matter_hides.rs`.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use glam::{DVec2, DVec3, Vec2 as Flat};
use larissa_app::picture::labels::{Eye, Label, Placed, place};
use larissa_mcp::{Command, Named, Session, Thing, View};
use larissa_part::{Files, InMemoryFiles, PartDocument};
use larissa_solid::profile::{Contour, Frame, Loop, Profile};
use larissa_solid::{Body, FaceKind};
use serde_json::{Value, json};

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 750;
const VIEWS: [View; 4] = [View::Front, View::Top, View::Side, View::ThreeQuarter];

fn part_of(commands: &[(&str, Value)]) -> PartDocument {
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

fn a_rectangle() -> Vec<(&'static str, Value)> {
    vec![
        ("start_sketch", json!({"plane": "xy"})),
        (
            "draw_rectangle",
            json!({"sketch": 1, "corner": {"x": 0, "y": 0}, "opposite": {"x": 40, "y": 30}}),
        ),
    ]
}

/// 40 along x, 30 along y, 20 up.
fn a_box() -> PartDocument {
    let mut commands = a_rectangle();
    commands.push((
        "extrude",
        json!({"sketch": 1, "distance": 20, "mode": "add"}),
    ));
    part_of(&commands)
}

/// The box, a hole of radius 8 in its top and through it.
fn a_box_with_a_hole() -> PartDocument {
    let mut commands = a_rectangle();
    commands.push((
        "draw_circle",
        json!({"sketch": 1, "center": {"x": 20, "y": 15}, "radius": 8}),
    ));
    commands.push((
        "extrude",
        json!({"sketch": 1, "areas": [{"x": 2, "y": 2}], "distance": 20, "mode": "add"}),
    ));
    part_of(&commands)
}

/// An upright prism of that many sides, 100 across and 30 high.
fn a_prism(sides: usize) -> PartDocument {
    let corners: Vec<DVec2> = (0..sides)
        .map(|side| {
            let round = side as f64 / sides as f64 * std::f64::consts::TAU;
            DVec2::from_angle(round) * 50.0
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
    let files = InMemoryFiles::default();
    let path = std::path::Path::new("/imports/prism.step");
    files.write(path, written.as_bytes()).expect("it is laid");
    PartDocument::imported(&files, path, chrono::Utc::now()).expect("the prism opens")
}

fn faces_of(part: &PartDocument) -> Vec<Named> {
    let faces = part.body().faces();
    let named = faces.into_iter().enumerate().map(|(rank, face)| Named {
        name: format!("face {}", rank + 1),
        thing: Thing::Face { body: 0, face },
    });
    named.collect()
}

fn edges_of(part: &PartDocument) -> Vec<Named> {
    let edges = part.body().edge_names();
    let named = edges.into_iter().enumerate().map(|(rank, edge)| Named {
        name: format!("edge {}", rank + 1),
        thing: Thing::Edge { body: 0, edge },
    });
    named.collect()
}

fn corners_of(part: &PartDocument) -> Vec<Named> {
    let corners = part.body().drawn_vertices();
    let named = corners.into_iter().enumerate().map(|(rank, corner)| Named {
        name: format!("corner {}", rank + 1),
        thing: Thing::Corner {
            body: 0,
            corner: corner.name,
        },
    });
    named.collect()
}

fn everything(part: &PartDocument) -> Vec<Named> {
    [faces_of(part), edges_of(part), corners_of(part)].concat()
}

/// A plain font: every letter as wide as the next.
fn room_of(name: &str) -> Vec2 {
    vec2(name.len() as f32 * 8.0 + 6.0, 18.0)
}

fn placed(part: &PartDocument, view: View, names: &[Named]) -> (Eye, Placed) {
    let eye = Eye::of(part, names, view, WIDTH, HEIGHT);
    let placed = place(part, &eye, names, &room_of);
    (eye, placed)
}

fn written(placed: &Placed) -> BTreeSet<String> {
    placed
        .labels
        .iter()
        .map(|label| label.name.clone())
        .collect()
}

/// The names of those that answer to `is`.
fn called<'a>(
    names: &'a [Named],
    is: impl Fn(&Thing) -> bool + 'a,
) -> impl Iterator<Item = String> + 'a {
    let those = names.iter().filter(move |named| is(&named.thing));
    those.map(|named| named.name.clone())
}

fn faces_looking(part: &PartDocument, names: &[Named], ways: &[DVec3]) -> BTreeSet<String> {
    called(names, |thing| {
        let Thing::Face { face, .. } = thing else {
            return false;
        };
        let normal = part.body().point_on(*face).expect("a face").normal;
        ways.iter().any(|way| way.distance(normal) < 1e-6)
    })
    .collect()
}

fn aspect() -> f32 {
    WIDTH as f32 / HEIGHT as f32
}

fn on_the_picture(eye: &Eye, place: DVec3) -> Pos2 {
    let ndc = eye
        .camera
        .view_projection(aspect())
        .project_point3(place.as_vec3());
    pos2(
        (ndc.x + 1.0) * 0.5 * WIDTH as f32,
        (1.0 - ndc.y) * 0.5 * HEIGHT as f32,
    )
}

/// The face the part shows at a pixel, and where.
fn seen_at(part: &PartDocument, eye: &Eye, at: Pos2) -> Option<(usize, DVec3)> {
    let ndc = Flat::new(
        at.x / WIDTH as f32 * 2.0 - 1.0,
        1.0 - at.y / HEIGHT as f32 * 2.0,
    );
    let (origin, way) = eye.camera.ray(ndc, aspect());
    let (origin, way) = (origin.as_dvec3(), way.as_dvec3().normalize());
    let hit = part.body().ray_hit(origin, way)?;
    Some((hit.face, origin + way * hit.distance))
}

/// How far a line's tip may fall from an edge or a corner, in pixels.
const BESIDE: f32 = 2.0;

/// What is seen within a hair of a pixel stands where that place does: no
/// matter is in front of it.
fn is_in_sight(part: &PartDocument, eye: &Eye, place: DVec3) -> bool {
    let at = on_the_picture(eye, place);
    let around = [(0.0, 0.0), (2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)];
    around.into_iter().any(|(x, y)| {
        seen_at(part, eye, at + vec2(x, y)).is_some_and(|(_, found)| found.distance(place) < 1.0)
    })
}

fn is_on(part: &PartDocument, eye: &Eye, thing: &Thing, tip: Pos2) -> bool {
    match thing {
        Thing::Face { face, .. } => seen_at(part, eye, tip).is_some_and(|(seen, _)| seen == *face),
        Thing::Edge { edge, .. } => {
            let edges = part.body().drawn_edges();
            let drawn = edges.iter().find(|drawn| drawn.name == *edge);
            let points = &drawn.expect("the edge is drawn").points;
            let along = points.windows(2).flat_map(|pair| {
                let (from, to) = (pair[0], pair[1]);
                (0..=400).map(move |step| from.lerp(to, f64::from(step) / 400.0))
            });
            let mut near =
                along.filter(|place| on_the_picture(eye, *place).distance(tip) <= BESIDE);
            near.any(|place| is_in_sight(part, eye, place))
        }
        Thing::Corner { corner, .. } => {
            let corners = part.body().drawn_vertices();
            let drawn = corners.iter().find(|drawn| drawn.name == *corner);
            let place = drawn.expect("the corner is drawn").point;
            on_the_picture(eye, place).distance(tip) <= BESIDE && is_in_sight(part, eye, place)
        }
        Thing::Dimension { .. } => panic!("no dimension was asked"),
    }
}

#[test]
fn each_view_shows_the_faces_that_look_its_way() {
    let part = a_box();
    let faces = faces_of(&part);
    let corner = [DVec3::NEG_Y, DVec3::Z, DVec3::X];

    for (view, ways) in [
        (View::Front, &[DVec3::NEG_Y][..]),
        (View::Top, &[DVec3::Z][..]),
        (View::Side, &[DVec3::X][..]),
        (View::ThreeQuarter, &corner[..]),
    ] {
        let (_, placed) = placed(&part, view, &faces);
        assert_eq!(
            written(&placed),
            faces_looking(&part, &faces, ways),
            "{view:?}, hidden {:?}, left off {:?}",
            placed.hidden,
            placed.left_off
        );
    }

    let upright = Eye::of(&part, &[], View::Front, WIDTH, HEIGHT);
    let [low, high, right] =
        [DVec3::ZERO, DVec3::Z * 20.0, DVec3::X * 40.0].map(|at| on_the_picture(&upright, at));
    assert!(high.y < low.y && right.x > low.x, "{low} {high} {right}");
}

#[test]
fn the_whole_part_is_inside_every_view() {
    let part = a_box_with_a_hole();
    let whole = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));

    for view in VIEWS {
        let eye = Eye::of(&part, &[], view, WIDTH, HEIGHT);
        let mut round = Rect::NOTHING;
        for corner in part.body().triangles().into_iter().flatten() {
            round.extend_with(on_the_picture(&eye, corner));
        }
        assert!(whole.contains_rect(round), "{view:?}: {round}");
        assert!(
            round.width() > whole.width() / 3.0 || round.height() > whole.height() / 3.0,
            "{view:?}: the part is a speck, {round}"
        );
    }
}

#[test]
fn only_the_edges_round_the_front_are_named_in_front() {
    let part = a_box();
    let edges = edges_of(&part);
    let laid = part.body().edges();
    let round_the_front: BTreeSet<String> = called(&edges, |thing| {
        let Thing::Edge { edge, .. } = thing else {
            return false;
        };
        let laid = laid.iter().find(|laid| laid.name == *edge);
        laid.expect("an edge")
            .ends
            .iter()
            .all(|end| end.y.abs() < 1e-9)
    })
    .collect();
    assert_eq!(round_the_front.len(), 4);

    let (_, placed) = placed(&part, View::Front, &edges);

    assert_eq!(written(&placed), round_the_front);
    assert_eq!(placed.hidden.len(), 8, "{:?}", placed.hidden);
    assert!(placed.left_off.is_empty(), "{:?}", placed.left_off);
}

#[test]
fn the_inside_of_a_hole_is_named_only_where_one_looks_into_it() {
    let part = a_box_with_a_hole();
    let faces = faces_of(&part);
    let inside: Vec<String> = called(&faces, |thing| {
        let Thing::Face { face, .. } = thing else {
            return false;
        };
        part.body().kind_of(*face) == Some(FaceKind::Cylinder)
    })
    .collect();
    assert!(!inside.is_empty(), "the hole has a wall");

    for view in [View::Front, View::Side] {
        let (_, placed) = placed(&part, view, &faces);
        for wall in &inside {
            assert!(placed.hidden.contains(wall), "{view:?} shows {wall}");
        }
    }
    let (_, placed) = placed(&part, View::ThreeQuarter, &faces);
    assert!(
        inside.iter().any(|wall| written(&placed).contains(wall)),
        "one looks into the hole, and no wall of it is named: {:?}",
        written(&placed)
    );
}

#[test]
fn each_line_goes_to_a_point_of_the_thing_it_names() {
    for part in [a_box(), a_box_with_a_hole()] {
        let names = everything(&part);
        for view in VIEWS {
            let (eye, placed) = placed(&part, view, &names);
            assert!(placed.labels.len() >= 9, "{view:?}: {:?}", written(&placed));
            for Label { name, tip, .. } in &placed.labels {
                let named = names.iter().find(|named| named.name == *name);
                let thing = &named.expect("a name that was asked").thing;
                assert!(
                    is_on(&part, &eye, thing, *tip),
                    "{view:?}: the line of {name} goes to {tip}, which is not on it: {:?} is there",
                    seen_at(&part, &eye, *tip)
                );
            }
        }
    }
}

fn is_laid_well(names: &[Named], placed: &Placed, view: View) {
    let whole = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
    for (rank, label) in placed.labels.iter().enumerate() {
        let Label { name, rect, tip } = label;
        assert!(whole.contains_rect(*rect), "{view:?}: {name} runs out");
        assert!(whole.contains(*tip), "{view:?}: {name} points outside");
        let room = room_of(name);
        assert!(
            rect.width() >= room.x - 0.01 && rect.height() >= room.y - 0.01,
            "{view:?}: {name} has {rect}, too small for it"
        );
        for other in &placed.labels[rank + 1..] {
            let shared = rect.intersect(other.rect);
            assert!(
                !shared.is_positive(),
                "{view:?}: {name} and {} cover each other",
                other.name
            );
        }
    }
    let labels = placed.labels.iter().map(|label| &label.name);
    let mut told: Vec<&String> = labels
        .chain(&placed.hidden)
        .chain(&placed.left_off)
        .chain(&placed.not_drawn)
        .collect();
    let mut asked: Vec<&String> = names.iter().map(|named| &named.name).collect();
    told.sort();
    asked.sort();
    assert_eq!(told, asked, "{view:?}: each name is told once");
}

#[test]
fn names_do_not_cover_each_other_and_stay_inside() {
    for part in [a_box(), a_box_with_a_hole(), a_prism(40)] {
        let names = everything(&part);
        for view in VIEWS {
            let (_, placed) = placed(&part, view, &names);
            is_laid_well(&names, &placed, view);
        }
    }
}

#[test]
fn what_has_no_room_is_left_off_and_said() {
    let part = a_prism(120);
    let faces = faces_of(&part);
    let eye = Eye::of(&part, &[], View::ThreeQuarter, WIDTH, HEIGHT);
    let wide = |_: &str| vec2(240.0, 80.0);

    let placed = place(&part, &eye, &faces, &wide);

    assert!(!placed.labels.is_empty(), "nothing is written at all");
    assert!(
        placed.left_off.len() > 10,
        "some sixty faces are seen and 39 names at most fit: {:?}",
        placed.left_off
    );
    let mut blocks = vec![0; part.body().faces_end()];
    for y in (5..HEIGHT - 5).step_by(5) {
        for x in (5..WIDTH - 5).step_by(5) {
            let around = [(0, 0), (4, 0), (0, 4), (4, 4), (2, 2)];
            let mut seen = around.map(|(right, down)| {
                let at = pos2((x + right) as f32, (y + down) as f32);
                seen_at(&part, &eye, at).map(|(face, _)| face)
            });
            seen.sort();
            if let (Some(face), true) = (seen[0], seen[0] == seen[4]) {
                blocks[face] += 1;
            }
        }
    }
    for Named { name, thing } in &faces {
        let Thing::Face { face, .. } = thing else {
            continue;
        };
        assert!(
            blocks[*face] < 5 || !placed.hidden.contains(name),
            "{name} is plainly seen, and said to be hidden"
        );
        let normal = part.body().point_on(*face).expect("a face").normal;
        let turned_away = normal.dot(eye.camera.forward().as_dvec3()) > 0.1;
        assert!(
            !turned_away || placed.hidden.contains(name),
            "{name} is at the back, and not said to be hidden"
        );
    }
}

#[test]
fn three_hundred_faces_are_placed_in_bounded_time() {
    const AT_MOST: Duration = Duration::from_secs(5);
    let part = a_prism(298);
    let names = [faces_of(&part), edges_of(&part)].concat();
    assert_eq!(names.len(), 300 + 3 * 298);

    let started = Instant::now();
    let (_, placed) = placed(&part, View::ThreeQuarter, &names);
    let took = started.elapsed();

    is_laid_well(&names, &placed, View::ThreeQuarter);
    assert!(took < AT_MOST, "placing the names took {took:?}");
}

#[test]
fn a_dimension_is_named_where_its_sketch_is_seen() {
    let mut commands = a_rectangle();
    commands.push((
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40}),
    ));
    let part = part_of(&commands);
    let names = [Named {
        name: "dimension 1".to_string(),
        thing: Thing::Dimension {
            sketch: 0,
            target: part.sketches()[0].dimensions()[0].target,
        },
    }];

    for view in [View::Top, View::ThreeQuarter] {
        let (_, placed) = placed(&part, view, &names);
        assert_eq!(written(&placed).len(), 1, "{view:?}");
        is_laid_well(&names, &placed, view);
    }
    for view in [View::Front, View::Side] {
        let (_, placed) = placed(&part, view, &names);
        assert_eq!(placed.hidden, ["dimension 1"], "{view:?} sees it edge on");
    }
}

/// The value of a side of 40, written 200 below it.
fn a_far_dimension() -> (PartDocument, [Named; 1]) {
    let mut commands = a_rectangle();
    commands.push((
        "set_dimension",
        json!({"sketch": 1, "of": ["line 1"], "value": 40, "at": {"x": 20, "y": -200}}),
    ));
    let part = part_of(&commands);
    let target = part.sketches()[0].dimensions()[0].target;
    let name = "dimension 1".to_string();
    let thing = Thing::Dimension { sketch: 0, target };
    (part, [Named { name, thing }])
}

#[test]
fn a_dimension_written_far_from_the_part_is_in_the_picture() {
    let (part, names) = a_far_dimension();

    for view in [View::Top, View::ThreeQuarter] {
        let (eye, placed) = placed(&part, view, &names);

        assert_eq!(
            written(&placed).len(),
            1,
            "{view:?}: it is not written, {placed:?}"
        );
        is_laid_well(&names, &placed, view);
        let plane = &part.sketches()[0].plane;
        let written_at = plane.to_world(DVec2::new(20.0, -200.0));
        let whole = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
        for place in [DVec3::ZERO, DVec3::new(40.0, 30.0, 0.0), written_at] {
            let at = on_the_picture(&eye, place);
            assert!(whole.contains(at), "{view:?}: {place} shows at {at}");
        }
    }
}

#[test]
fn a_dimension_off_the_picture_is_not_said_to_want_room() {
    let (part, names) = a_far_dimension();
    let mut close = Eye::of(&part, &[], View::Top, WIDTH, HEIGHT);
    close.camera.pan(Flat::new(0.0, -20_000.0), HEIGHT as f32);

    let placed = place(&part, &close, &names, &room_of);

    assert_eq!(placed.not_drawn, ["dimension 1"], "{placed:?}");
    assert!(placed.left_off.is_empty() && placed.hidden.is_empty());
}

#[test]
fn what_could_not_be_drawn_is_not_said_to_be_hidden() {
    let holed = a_box_with_a_hole();
    let part = a_box();
    let own: BTreeSet<String> = part
        .body()
        .edge_names()
        .iter()
        .map(|edge| format!("{edge:?}"))
        .collect();
    let elsewhere = holed.body().edge_names();
    let edge = elsewhere
        .into_iter()
        .find(|edge| !own.contains(&format!("{edge:?}")))
        .expect("the hole has an edge the box has not");
    let names = [
        Named {
            name: "edge 99".to_string(),
            thing: Thing::Edge { body: 0, edge },
        },
        Named {
            name: "face 99".to_string(),
            thing: Thing::Face { body: 0, face: 98 },
        },
    ];

    for view in VIEWS {
        let (_, placed) = placed(&part, view, &names);
        assert_eq!(placed.not_drawn, ["edge 99", "face 99"], "{view:?}");
        assert!(placed.hidden.is_empty(), "{view:?}: {:?}", placed.hidden);
    }
}
