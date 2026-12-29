//! The geometry cache writes the part's body as JSON. A free-form surface or
//! curve is written there as the file it came from wrote it and nothing more,
//! comes back equal, and is refused where what is read breaks what the kernel
//! rests on; every other body is written as it always was.
//!
//! Closes #1406 — the first part of its third criterion, and its
//! compatibility; the rest is answered inside `larissa_solid`, in
//! `brep/surface/spline/tests/refused.rs`.
//! - A patch written to JSON comes back equal —
//!   `a_free_form_surface_or_curve_written_to_json_comes_back_equal` and, in a
//!   body, `a_body_holding_a_free_form_comes_back_from_json_and_still_declines_it`
//! - found in review: so does one whose weights are all tiny or huge, its
//!   weights as they were written —
//!   `weights_all_times_one_factor_come_back_from_json_as_they_were_written`
//! - The cached geometry of every other body reads as before —
//!   `a_body_without_a_free_form_is_written_to_the_byte_as_before_there_was_one`

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};
use serde_json::{Value, json};

/// A body of each kind of face and edge there was before the first free form,
/// one a line, as `every_kind` gives them, written at the commit before it.
const BEFORE: &str = include_str!("fixtures/bodies_written_before_the_first_free_form.jsonl");

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn profile(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    Body::default()
        .tool_raised(&profile(outline), frame, frame.u.cross(frame.v) * height)
        .expect("the kernel raises it")
}

fn block(low: [f64; 2], high: [f64; 2], height: f64) -> Body {
    raised(
        Contour::rectangle(DVec2::from(low), DVec2::from(high)),
        GROUND,
        height,
    )
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// A box notched at a corner: planes and lines, every number of it exact on any
/// machine.
fn notched() -> Body {
    block([0.0, 0.0], [30.0, 20.0], 10.0)
        .difference(&block([20.0, 10.0], [40.0, 30.0], 5.0))
        .expect("the kernel notches it")
}

/// A box a post was bored through, cut off at a slant with its bore.
fn cut_at_a_slant() -> Body {
    let bored = block([0.0, 0.0], [30.0, 20.0], 10.0)
        .difference(&raised(disc(DVec2::new(15.0, 10.0), 4.0), GROUND, 10.0))
        .expect("the kernel bores it");
    let leaning = Frame {
        origin: DVec3::Z * 5.0,
        u: DVec3::new(0.96, 0.0, 0.28),
        v: DVec3::Y,
    };
    let above = raised(
        Contour::rectangle(DVec2::splat(-60.0), DVec2::splat(60.0)),
        leaning,
        60.0,
    );
    bored.difference(&above).expect("the kernel cuts it")
}

/// A round bar crossed by a thinner one.
fn crossed() -> Body {
    let along = Frame {
        origin: DVec3::new(-20.0, 0.0, 15.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    raised(disc(DVec2::ZERO, 8.0), GROUND, 30.0)
        .difference(&raised(disc(DVec2::ZERO, 3.0), along, 40.0))
        .expect("the kernel bores it across")
}

/// A knob turned about its axis: a wall, a cone, a piece of ring and a cap.
fn turned() -> Body {
    let quarter = |x: f64, y: f64| Run::Round {
        center: DVec2::new(x, y),
        turn: FRAC_PI_2,
    };
    let knob = Contour {
        corners: [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 5.0],
            [8.0, 8.0],
            [5.0, 11.0],
            [4.0, 11.0],
            [0.0, 15.0],
        ]
        .map(DVec2::from)
        .to_vec(),
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Straight,
            quarter(5.0, 8.0),
            Run::Straight,
            quarter(0.0, 11.0),
            Run::Straight,
        ],
    };
    let upright = Frame {
        v: DVec3::Z,
        ..GROUND
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let profile = profile(knob);
    let turn = Turn::of(axis, TAU, 0.0, &profile);
    Body::default()
        .tool_turned(&profile, upright, &turn)
        .expect("the kernel turns it")
}

/// An elliptic post.
fn oval() -> Body {
    let center = DVec2::new(3.0, -2.0);
    let first = DVec2::new(6.0, 0.0);
    raised(
        Contour {
            corners: vec![center + first],
            runs: vec![Run::Oval {
                center,
                first,
                second: 4.0,
                turn: TAU,
            }],
        },
        GROUND,
        12.0,
    )
}

fn every_kind() -> [(&'static str, Body); 5] {
    [
        ("a box notched at a corner", notched()),
        ("a bored box cut at a slant", cut_at_a_slant()),
        ("a bar bored across", crossed()),
        ("a turned knob", turned()),
        ("an elliptic post", oval()),
    ]
}

#[test]
fn a_body_without_a_free_form_is_written_to_the_byte_as_before_there_was_one() {
    let before: Vec<&str> = BEFORE.lines().collect();
    let bodies = every_kind();
    assert_eq!(before.len(), bodies.len());
    for kind in [
        "Plane", "Cylinder", "Cone", "Elliptic", "Sphere", "Torus", "Line", "Circle", "Meet",
        "Conic",
    ] {
        let written = format!("{{\"{kind}\":");
        assert!(BEFORE.contains(&written), "no body holds a {kind}");
    }

    for ((what, body), before) in bodies.iter().zip(&before) {
        let read: Body = serde_json::from_str(before).expect("a body written before reads");
        let again = serde_json::to_string(&read).expect("a body writes");
        assert_eq!(again, *before, "{what}, read and written again");
        assert_eq!(read.edge_names(), body.edge_names(), "{what}");
        assert!(
            (read.volume() - body.volume()).abs() < 1e-9 * body.volume(),
            "{what} encloses {}, read {}",
            body.volume(),
            read.volume()
        );
    }
    let notched = serde_json::to_string(&notched()).expect("a body writes");
    assert_eq!(notched, before[0], "the notched box, made today");
}

/// A dome over `[0, 30] x [0, 20]` at the height 10, its middle pole at 15 and
/// `heavy` times as heavy as the others, written as the cache writes it.
fn dome(heavy: f64) -> Value {
    let poles: Vec<[f64; 3]> = (0..9)
        .map(|rank| {
            [
                15.0 * f64::from(rank / 3),
                10.0 * f64::from(rank % 3),
                if rank == 4 { 15.0 } else { 10.0 },
            ]
        })
        .collect();
    let mut weights = [1.0; 9];
    weights[4] = heavy;
    json!({ "Spline": {
        "degrees": [2, 2],
        "counts": [3, 3],
        "poles": poles,
        "weights": weights,
        "knots": [[[0.0, 3], [1.0, 3]], [[0.0, 3], [1.0, 3]]],
    }})
}

/// A quadratic run in two spans, no number of it one a short decimal writes
/// exactly.
fn bend() -> Value {
    json!({ "Spline": {
        "degree": 2,
        "poles": [[0.1, 0.2, 0.3], [1.0 / 3.0, 7.1, 0.3], [3000.7, 2.0 / 7.0, 1e-9], [9.1, 9.2, 9.3]],
        "weights": null,
        "knots": [[0.0, 3], [1.0 / 7.0, 1], [1.0, 3]],
    }})
}

/// The box under the dome as the cache writes it, its top laid on `top` and one
/// of its edges run along `edge` where they are given.
fn boxed(top: Option<Value>, edge: Option<Value>) -> Value {
    let plain = block([0.0, 0.0], [30.0, 20.0], 10.0);
    let mut written = serde_json::to_value(&plain).expect("a body writes");
    let matter = &mut written["matter"]["Exact"]["brep"];
    if let Some(top) = top {
        *top_of(matter) = top;
    }
    if let Some(edge) = edge {
        matter["curves"][0] = edge;
    }
    written
}

/// The surface the box's top lies on.
fn top_of(matter: &mut Value) -> &mut Value {
    (matter["surfaces"].as_array_mut())
        .expect("the body writes its surfaces")
        .iter_mut()
        .find(|surface| surface["Plane"]["origin"] == json!([0.0, 0.0, 10.0]))
        .expect("the box's top lies on a plane at 10")
}

fn read(written: Value) -> serde_json::Result<Body> {
    serde_json::from_value(written)
}

fn text(body: &Body) -> String {
    serde_json::to_string(body).expect("a body writes")
}

/// Every free form the body is written with, as the names of what each holds.
fn free_forms(body: &Body) -> Vec<Vec<String>> {
    let written = serde_json::to_value(body).expect("a body writes");
    let matter = &written["matter"]["Exact"]["brep"];
    ["surfaces", "curves"]
        .into_iter()
        .flat_map(|kept| matter[kept].as_array().expect("a list"))
        .filter_map(|held| held["Spline"].as_object())
        .map(|held| {
            let mut names: Vec<String> = held.keys().cloned().collect();
            names.sort();
            names
        })
        .collect()
}

const PATCH: [&str; 5] = ["counts", "degrees", "knots", "poles", "weights"];
const PATH: [&str; 4] = ["degree", "knots", "poles", "weights"];

#[test]
fn a_free_form_surface_or_curve_written_to_json_comes_back_equal() {
    let mut read_so_far: Vec<Body> = Vec::new();
    for (written, held) in [
        (boxed(Some(dome(1.0)), None), vec![PATCH.to_vec()]),
        (boxed(Some(dome(0.1 + 0.2)), None), vec![PATCH.to_vec()]),
        (boxed(None, Some(bend())), vec![PATH.to_vec()]),
        (
            boxed(Some(dome(2.0)), Some(bend())),
            vec![PATCH.to_vec(), PATH.to_vec()],
        ),
    ] {
        let body = read(written).expect("a free form reads");
        let back: Body = serde_json::from_str(&text(&body)).expect("and reads back");
        assert_eq!(back, body);
        assert_eq!(back.clone(), body);
        assert_eq!(text(&back), text(&body));
        assert_eq!(
            free_forms(&body),
            held,
            "what the file wrote, and nothing made from it"
        );
        assert!(
            !read_so_far.contains(&body),
            "two bodies of different free forms are one"
        );
        read_so_far.push(body);
    }
}

#[test]
fn weights_all_times_one_factor_come_back_from_json_as_they_were_written() {
    for factor in [1e-60, 1e-50, 1.0 / 3.0, 1e60] {
        let mut top = dome(2.0);
        for weight in top["Spline"]["weights"].as_array_mut().expect("a list") {
            *weight = json!(weight.as_f64().expect("a number") * factor);
        }
        let mut edge = bend();
        edge["Spline"]["weights"] = json!([factor, 2.0 * factor, factor, factor]);

        let body = read(boxed(Some(top.clone()), Some(edge.clone())))
            .unwrap_or_else(|refused| panic!("weights times {factor:e}: {refused}"));
        let mut written = serde_json::to_value(&body).expect("a body writes");
        let matter = &mut written["matter"]["Exact"]["brep"];
        assert_eq!(matter["curves"][0], edge, "weights times {factor:e}");
        let surfaces = matter["surfaces"].as_array().expect("a list");
        assert!(surfaces.contains(&top), "weights times {factor:e}");
        let back: Body = serde_json::from_str(&text(&body)).expect("and reads back");
        assert_eq!(back, body);
    }
}

#[test]
fn a_free_form_read_from_json_that_breaks_what_the_kernel_rests_on_is_refused() {
    let broken: [(&str, &str, Value); 5] = [
        ("a weight under nought", "/weights/4", json!(-1.0)),
        (
            "a degree the poles do not answer for",
            "/degrees/0",
            json!(3),
        ),
        ("a knot out of order", "/knots/0/1/0", json!(-1.0)),
        (
            "a knot counted past any count",
            "/knots/1/0/1",
            json!(u64::MAX),
        ),
        ("a row counted that is not there", "/counts/0", json!(4)),
    ];
    assert!(read(boxed(Some(dome(2.0)), Some(bend()))).is_ok());
    for (what, place, value) in broken {
        let mut top = dome(2.0);
        let found = top.pointer_mut(&format!("/Spline{place}"));
        *found.expect("the dome holds it") = value;
        assert!(read(boxed(Some(top), None)).is_err(), "{what}");
    }
    let mut edge = bend();
    edge["Spline"]["weights"] = json!([1.0, 1.0, 0.0, 1.0]);
    assert!(
        read(boxed(None, Some(edge))).is_err(),
        "a curve with a weight of nought"
    );
}

#[test]
fn a_body_holding_a_free_form_comes_back_from_json_and_still_declines_it() {
    let tool = block([20.0, 10.0], [40.0, 30.0], 5.0);
    let plain = read(boxed(None, None)).expect("the plain box reads");
    assert!(plain.union(&tool).is_ok() && tool.difference(&plain).is_ok());

    for written in [boxed(Some(dome(2.0)), None), boxed(None, Some(bend()))] {
        let body = read(written).expect("a free form reads");
        assert_ne!(body, plain);
        assert_eq!(body.union(&tool), Err(Declined::FreeForm));
        assert_eq!(tool.difference(&body), Err(Declined::FreeForm));
    }
}
