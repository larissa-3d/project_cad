//! What stands behind matter is hidden however thin the matter, and what
//! borders a face that is seen is not (#1368, after its review):
//! `larissa_app::picture::labels::place`.
//!
//! A place is seen when nothing of the part is met between the eye and it but
//! the faces the thing borders; half a millimetre of plate hides as well as a
//! block does.
//!
//! - a plate from the top and from the corner, a wall from its side, and a
//!   block, whose edges and corners seen are those of the faces turned to the
//!   eye, and no other —
//!   `the_edges_and_corners_of_a_box_are_seen_with_its_faces`
//! - the round of an edge — `a_fillet_shows_its_edges_from_its_own_side`
//! - the rims of a hole and of a pocket —
//!   `the_far_rim_of_a_hole_is_seen_only_where_one_looks_through`,
//!   `a_pocket_underneath_is_not_seen_through_the_plate`
//! - an edge hidden by a fin a tenth of a millimetre thick, and one hidden over
//!   half of its length —
//!   `an_edge_behind_a_fin_is_hidden_and_one_half_behind_is_named`
//!
//! The far rim of a hole looked at straight along its axis — no test: it shows
//! on the pixels of the near one, and either answer does.

use std::collections::BTreeSet;

use egui::vec2;
use glam::DVec3;
use larissa_app::picture::labels::{Eye, Placed, place};
use larissa_mcp::{Command, Named, Session, Thing, View};
use larissa_part::{InMemoryFiles, PartDocument};
use serde_json::{Value, json};

const HAIR: f64 = 1e-6;

struct Made {
    session: Session<InMemoryFiles>,
    sketches: u32,
}

impl Made {
    fn new() -> Self {
        let files = InMemoryFiles::default();
        let session = Session::new(files, chrono::Utc::now, Some("/parts".into()));
        let mut made = Self {
            session,
            sketches: 0,
        };
        made.done("create_part", json!({"name": "Plate"}));
        made
    }

    fn done(&mut self, name: &str, arguments: Value) {
        Command::read(name, arguments)
            .and_then(|command| self.session.carry_out(command))
            .unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
    }

    /// Matter standing on the ground from one corner to the other.
    fn raise(mut self, (x, y): (f64, f64), (to_x, to_y): (f64, f64), height: f64) -> Self {
        let corners = json!({"corner": {"x": x, "y": y}, "opposite": {"x": to_x, "y": to_y}});
        self.sketched("draw_rectangle", corners, height, "add");
        self
    }

    /// A round hole up from the ground.
    fn cut(mut self, (x, y): (f64, f64), radius: f64, height: f64) -> Self {
        let round = json!({"center": {"x": x, "y": y}, "radius": radius});
        self.sketched("draw_circle", round, height, "cut");
        self
    }

    fn sketched(&mut self, tool: &str, mut shape: Value, height: f64, mode: &str) {
        self.done("start_sketch", json!({"plane": "xy"}));
        self.sketches += 1;
        shape["sketch"] = json!(self.sketches);
        self.done(tool, shape);
        self.done(
            "extrude",
            json!({"sketch": self.sketches, "distance": height, "mode": mode}),
        );
    }

    fn rounded(mut self, middle: DVec3, radius: f64) -> Self {
        let name = the_edge_at(&self.part(), middle);
        self.done(
            "blend_edges",
            json!({"edges": [name], "shape": "fillet", "size": radius}),
        );
        self
    }

    fn part(&self) -> PartDocument {
        self.session.document().expect("a part is open").clone()
    }
}

fn edges_of(part: &PartDocument) -> Vec<(Named, Vec<DVec3>)> {
    let edges = part.body().edge_names().into_iter().enumerate();
    let drawn = part.body().drawn_edges();
    let named = edges.map(|(rank, edge)| {
        let points = drawn.iter().find(|drawn| drawn.name == edge);
        let points = points.expect("the edge is drawn").points.clone();
        let points = points.iter().map(|at| *at * part.scale()).collect();
        let name = format!("edge {}", rank + 1);
        let thing = Thing::Edge { body: 0, edge };
        (Named { name, thing }, points)
    });
    named.collect()
}

fn corners_of(part: &PartDocument) -> Vec<(Named, Vec<DVec3>)> {
    let corners = part.body().drawn_vertices().into_iter().enumerate();
    let named = corners.map(|(rank, corner)| {
        let name = format!("corner {}", rank + 1);
        let at = corner.point * part.scale();
        let thing = Thing::Corner {
            body: 0,
            corner: corner.name,
        };
        (Named { name, thing }, vec![at])
    });
    named.collect()
}

fn the_edge_at(part: &PartDocument, middle: DVec3) -> String {
    let edges = edges_of(part);
    let found = edges.iter().find(|(_, points)| {
        let ends = points[0].midpoint(points[points.len() - 1]);
        ends.distance(middle) < HAIR
    });
    let found = found.unwrap_or_else(|| panic!("no edge has its middle at {middle}: {edges:?}"));
    found.0.name.clone()
}

/// The names of the edges that lie whole where `lies` says.
fn edges_where(part: &PartDocument, lies: impl Fn(DVec3) -> bool) -> Vec<String> {
    let edges = edges_of(part).into_iter();
    let those = edges.filter(|(_, points)| points.iter().all(|at| lies(*at)));
    let names: Vec<String> = those.map(|(named, _)| named.name).collect();
    assert!(!names.is_empty(), "no edge lies there");
    names
}

fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() < HAIR
}

/// Names small enough for all of them to have room.
fn looked_at(part: &PartDocument, view: View) -> Placed {
    let things = [edges_of(part), corners_of(part)].concat();
    let names: Vec<Named> = things.into_iter().map(|(named, _)| named).collect();
    let eye = Eye::of(part, &[], view, 1000, 750);
    place(part, &eye, &names, &|_| vec2(12.0, 8.0))
}

fn is_hidden(part: &PartDocument, view: View, names: &[String], what: &str) {
    let placed = looked_at(part, view);
    for name in names {
        assert!(
            placed.hidden.contains(name),
            "{view:?}: {what}, {name}, is behind the matter, and not said to be hidden"
        );
    }
}

fn is_seen(part: &PartDocument, view: View, names: &[String], what: &str) {
    let placed = looked_at(part, view);
    for name in names {
        assert!(
            !placed.hidden.contains(name),
            "{view:?}: {what}, {name}, is in sight, and said to be hidden"
        );
    }
}

#[test]
fn the_edges_and_corners_of_a_box_are_seen_with_its_faces() {
    for (called, size) in [
        ("a plate", DVec3::new(200.0, 200.0, 0.5)),
        ("a wall", DVec3::new(200.0, 0.5, 100.0)),
        ("a wall the other way", DVec3::new(0.5, 200.0, 100.0)),
        ("a block", DVec3::new(40.0, 30.0, 20.0)),
    ] {
        let part = Made::new()
            .raise((0.0, 0.0), (size.x, size.y), size.z)
            .part();
        let front = |at: &DVec3| is_near(at.y, 0.0);
        let top = |at: &DVec3| is_near(at.z, size.z);
        let right = |at: &DVec3| is_near(at.x, size.x);
        for (view, looks) in [
            (View::Front, [true, false, false]),
            (View::Top, [false, true, false]),
            (View::Side, [false, false, true]),
            (View::ThreeQuarter, [true, true, true]),
        ] {
            let borders_a_face_seen = |points: &[DVec3]| {
                looks[0] && points.iter().all(front)
                    || looks[1] && points.iter().all(top)
                    || looks[2] && points.iter().all(right)
            };
            let things = [edges_of(&part), corners_of(&part)].concat();
            let expected: BTreeSet<String> = things
                .into_iter()
                .filter(|(_, points)| !borders_a_face_seen(points))
                .map(|(named, _)| named.name)
                .collect();

            let hidden: BTreeSet<String> = looked_at(&part, view).hidden.into_iter().collect();

            let through: Vec<_> = expected.difference(&hidden).collect();
            assert!(
                through.is_empty(),
                "{called}, {view:?}: seen through the matter: {through:?}"
            );
            let lost: Vec<_> = hidden.difference(&expected).collect();
            assert!(
                lost.is_empty(),
                "{called}, {view:?}: they border a face that is seen, and are hidden: {lost:?}"
            );
        }
    }
}

#[test]
fn a_fillet_shows_its_edges_from_its_own_side() {
    let block = Made::new()
        .raise((0.0, 0.0), (40.0, 30.0), 20.0)
        .rounded(DVec3::new(20.0, 0.0, 20.0), 5.0)
        .part();
    let on_the_top = [the_edge_at(&block, DVec3::new(20.0, 5.0, 20.0))];
    let on_the_front = [the_edge_at(&block, DVec3::new(20.0, 0.0, 15.0))];
    for view in [View::Front, View::Top, View::ThreeQuarter] {
        is_seen(&block, view, &on_the_top, "where the round meets the top");
        is_seen(
            &block,
            view,
            &on_the_front,
            "where the round meets the front",
        );
    }

    let plate = Made::new()
        .raise((0.0, 0.0), (200.0, 200.0), 1.0)
        .rounded(DVec3::new(100.0, 200.0, 0.0), 0.3)
        .part();
    let underneath = [
        the_edge_at(&plate, DVec3::new(100.0, 199.7, 0.0)),
        the_edge_at(&plate, DVec3::new(100.0, 200.0, 0.3)),
    ];
    for view in [View::Front, View::Top, View::ThreeQuarter] {
        is_hidden(&plate, view, &underneath, "a round underneath, at the back");
    }
}

#[test]
fn the_far_rim_of_a_hole_is_seen_only_where_one_looks_through() {
    let block = Made::new()
        .raise((0.0, 0.0), (40.0, 30.0), 20.0)
        .cut((20.0, 15.0), 8.0, 20.0)
        .part();
    let plate = Made::new()
        .raise((0.0, 0.0), (200.0, 200.0), 0.5)
        .cut((100.0, 100.0), 40.0, 0.5)
        .part();
    let inside = |half: f64| {
        move |at: DVec3| at.x > 1.0 && at.x < half * 2.0 - 1.0 && at.y > 1.0 && is_near(at.z, 0.0)
    };
    let [deep, shallow] = [
        edges_where(&block, inside(20.0)),
        edges_where(&plate, inside(100.0)),
    ];

    for view in [View::Front, View::Side, View::ThreeQuarter] {
        is_hidden(&block, view, &deep, "the far rim of a deep hole");
    }
    for view in [View::Front, View::Side] {
        is_hidden(&plate, view, &shallow, "the far rim within a plate");
    }
    let placed = looked_at(&plate, View::ThreeQuarter);
    assert!(
        shallow.iter().any(|rim| !placed.hidden.contains(rim)),
        "one looks through the hole, and its far rim is said to be hidden"
    );
    let near = edges_where(&plate, |at| {
        at.x > 1.0 && at.x < 199.0 && at.y > 1.0 && at.y < 199.0 && is_near(at.z, 0.5)
    });
    for view in [View::Top, View::ThreeQuarter] {
        is_seen(&plate, view, &near, "the near rim");
    }
}

#[test]
fn a_pocket_underneath_is_not_seen_through_the_plate() {
    let part = Made::new()
        .raise((0.0, 0.0), (200.0, 200.0), 0.5)
        .cut((100.0, 100.0), 40.0, 0.2)
        .part();
    let rims = edges_where(&part, |at| {
        at.x > 1.0 && at.x < 199.0 && at.y > 1.0 && at.y < 199.0
    });

    for view in [View::Top, View::ThreeQuarter] {
        is_hidden(&part, view, &rims, "a rim of the pocket underneath");
    }
}

#[test]
fn an_edge_behind_a_fin_is_hidden_and_one_half_behind_is_named() {
    let touching = Made::new()
        .raise((0.0, 0.0), (100.0, 10.0), 50.0)
        .raise((0.0, -0.1), (50.0, 0.0), 80.0)
        .part();
    let behind = [the_edge_at(&touching, DVec3::new(25.0, 0.0, 50.0))];
    is_hidden(&touching, View::Front, &behind, "an edge behind the fin");
    let beside = [the_edge_at(&touching, DVec3::new(75.0, 0.0, 50.0))];
    is_seen(&touching, View::Front, &beside, "the edge beside the fin");

    let before = Made::new()
        .raise((0.0, 0.0), (100.0, 10.0), 50.0)
        .raise((-5.0, -5.0), (0.0, 10.0), 80.0)
        .raise((-2.0, -0.2), (50.0, -0.1), 70.0)
        .part();
    let half_behind = [the_edge_at(&before, DVec3::new(50.0, 0.0, 50.0))];
    is_seen(&before, View::Front, &half_behind, "an edge half behind");
}
