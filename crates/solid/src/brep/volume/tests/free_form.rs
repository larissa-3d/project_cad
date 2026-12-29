//! What a body with a free-form face weighs, and the area of that face,
//! against closed forms and, where there is none, against an integral over the
//! face worked out here from the formula its patch was written from.
//!
//! Closes #1415 — its second criterion only; the others are answered in
//! `brep/domain/tests/free_form.rs`, `brep/topology/tests/free_form.rs` and
//! `brep/assembly/tests/free_form.rs`.
//! - Volume and area agree with closed forms to 1e-12 on a box with two
//!   bulging faces, a box with a rational dome and a box with one long edge
//!   rounded by a rational quarter cylinder; the same with a knot inserted —
//!   `a_box_bulging_domed_or_rounded_weighs_its_closed_form_however_its_patch_is_written`
//! - to 1e-9 a metre from the origin —
//!   `a_metre_from_the_origin_they_weigh_the_same`
//! - and with a quadrature written in the test on a box cut by a slanted line —
//!   `a_slab_cut_at_a_slant_weighs_what_is_left_of_it`
//! - a quadrature is cut at the knots of the surface and of its edges —
//!   `a_wall_and_its_edges_that_jump_in_pace_at_a_knot_weigh_what_they_bound`
//! - an edge written as a free form weighs the same on a wall or a cone as the
//!   circle it is — `an_arc_written_as_a_free_form_weighs_what_its_circle_does`
//!   and `a_cone_whose_rim_is_written_as_free_forms_keeps_its_tip`
//! - what is not weighed is no number: a face whose edges leave its patch —
//!   `a_face_whose_edges_are_off_its_patch_weighs_no_number`

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use glam::{DVec2, DVec3};

use super::assert_relative;
use crate::brep::curve::Curve;
use crate::brep::listing::{ListedEdge, ListedFace, Listing};
use crate::brep::surface::{Cone, Plane, Surface};
use crate::brep::topology::Body;
use crate::brep::topology::tests::free_form::bodies::{
    CUT, Chart, Cover, FLOOR, Part, TOP, WAVE, Weighted, covering, domed, face_of, integral, laid,
    parted_on_top, roof, rounded, slab, wavy,
};

/// A solid's listing, its patches written so, about an origin.
type Listed = Box<dyn Fn(&Chart, DVec3) -> Listing>;

/// A solid, and what it measures.
struct Known {
    what: &'static str,
    listed: Listed,
    volume: f64,
    areas: Vec<(usize, f64)>,
}

/// The integral over the bulge of `f`, given its slopes, between two lengths
/// that depend on how far across it is.
fn over_the_bulge(from: impl Fn(f64) -> f64, to: impl Fn(f64) -> f64, area: bool) -> f64 {
    integral(0.0, 1.0, |v| {
        integral(from(v), to(v), |u| {
            let rise = 20.0 * u * (1.0 - u) * v * (1.0 - v);
            let along = 20.0 * (1.0 - 2.0 * u) * v * (1.0 - v) / 30.0;
            let across = 20.0 * u * (1.0 - u) * (1.0 - 2.0 * v) / 20.0;
            600.0
                * if area {
                    (1.0 + along * along + across * across).sqrt()
                } else {
                    rise
                }
        })
    })
}

/// The matter under the rational dome over its square, and the dome's area:
/// `w = 1 + b`, `(x, y, z − 40) = (40u + 20b, 40v + 20b, 20b) / w`, where
/// `b = 4 u (1 − u) v (1 − v)`.
fn under_the_dome() -> [f64; 2] {
    let read = |u: f64, v: f64| {
        let b = 4.0 * u * (1.0 - u) * v * (1.0 - v);
        let slopes = [
            4.0 * (1.0 - 2.0 * u) * v * (1.0 - v),
            4.0 * u * (1.0 - u) * (1.0 - 2.0 * v),
        ];
        let w = 1.0 + b;
        let place = DVec3::new(40.0 * u + 20.0 * b, 40.0 * v + 20.0 * b, 20.0 * b) / w;
        let runs = [
            (DVec3::splat(20.0 * slopes[0]) + DVec3::X * 40.0 - place * slopes[0]) / w,
            (DVec3::splat(20.0 * slopes[1]) + DVec3::Y * 40.0 - place * slopes[1]) / w,
        ];
        (place.z, runs[0].cross(runs[1]))
    };
    let over = |f: &dyn Fn(f64, DVec3) -> f64| {
        integral(0.0, 1.0, |u| {
            integral(0.0, 1.0, |v| {
                let (high, normal) = read(u, v);
                f(high, normal)
            })
        })
    };
    [
        over(&|high, normal| high * normal.z),
        over(&|_, normal| normal.length()),
    ]
}

fn known() -> Vec<Known> {
    let [under, dome] = under_the_dome();
    let bulge = over_the_bulge(|_| 0.0, |_| 1.0, true);
    let end = 200.0 - (16.0 - 4.0 * PI);
    vec![
        Known {
            what: "a box with two bulging faces",
            listed: Box::new(|chart, origin| slab(Cover::Bulging, Part::Whole, chart, origin)),
            volume: 6000.0 + 2.0 * 5.0 * 600.0 / 9.0,
            areas: vec![(TOP, bulge), (FLOOR, bulge), (2, 300.0), (3, 200.0)],
        },
        Known {
            what: "a box under a flat patch run over unevenly",
            listed: Box::new(|chart, origin| slab(Cover::Flat, Part::Whole, chart, origin)),
            volume: 6000.0,
            areas: vec![(TOP, 600.0), (FLOOR, 600.0)],
        },
        Known {
            what: "a cube under a rational dome",
            listed: Box::new(domed),
            volume: 64_000.0 + under,
            areas: vec![(0, dome), (1, 1600.0), (2, 1600.0)],
        },
        Known {
            what: "a box rounded by a rational patch",
            listed: Box::new(|chart, origin| rounded(Some(chart), false, origin)),
            volume: 30.0 * end,
            areas: vec![(0, 60.0 * PI), (1, end), (2, end)],
        },
        Known {
            what: "a box rounded by a rational patch, its arcs written",
            listed: Box::new(|chart, origin| rounded(Some(chart), true, origin)),
            volume: 30.0 * end,
            areas: vec![(0, 60.0 * PI), (1, end), (2, end)],
        },
    ]
}

/// The figures found by another program, in another language, for the same
/// solids: what is worked out here is not wrong by itself.
#[test]
fn what_is_worked_out_here_is_what_another_program_found() {
    let bulge = over_the_bulge(|_| 0.0, |_| 1.0, true);
    assert_relative(bulge, 604.785_279_921_817_7);
    assert_relative(over_the_bulge(|_| 0.0, |_| 1.0, false), 5.0 * 600.0 / 9.0);
    let [under, dome] = under_the_dome();
    assert!((under - 2_686.108_472_885).abs() < 1e-8, "{under}");
    assert_relative(dome, 1_640.520_470_744_669);
}

#[test]
fn a_box_bulging_domed_or_rounded_weighs_its_closed_form_however_its_patch_is_written() {
    for known in known() {
        for chart in Chart::every() {
            let what = format!("{}, {chart:?}", known.what);
            let body = laid(&what, &(known.listed)(&chart, DVec3::ZERO));
            println!("{what}");
            assert_relative(body.volume(), known.volume);
            for &(rank, area) in &known.areas {
                assert_relative(body.area(face_of(&body, rank)), area);
            }
        }
    }
}

#[test]
fn a_metre_from_the_origin_they_weigh_the_same() {
    let origin = DVec3::new(1000.0, -1000.0, 1000.0);
    for known in known() {
        for chart in [&Chart::plain(), &Chart::every()[2]] {
            let what = format!("{}, {chart:?}", known.what);
            let body = laid(&what, &(known.listed)(chart, origin));
            let near = |found: f64, expected: f64, of: &str| {
                assert!(
                    (found - expected).abs() <= 1e-9 * expected,
                    "{what}: {of} is {found}, not {expected}"
                );
            };
            near(body.volume(), known.volume, "its volume");
            for &(rank, area) in &known.areas {
                near(body.area(face_of(&body, rank)), area, "an area");
            }
        }
    }
}

/// Where the cut crosses the bulge, `u = (6 + 10 v) / 30`. The bulge under it
/// has a closed form too, which holds the quadrature.
#[test]
fn a_slab_cut_at_a_slant_weighs_what_is_left_of_it() {
    let cut = |v: f64| (6.0 + 10.0 * v) / 30.0;
    let short = [false, true].map(|area| over_the_bulge(|_| 0.0, cut, area));
    let past = [false, true].map(|area| over_the_bulge(cut, |_| 1.0, area));
    assert_relative(short[0] + past[0], 5.0 * 600.0 / 9.0);
    let length = 500f64.sqrt();
    let under_the_cut = 20.0 * (0.16 / 2.0 + 0.04 / 3.0 - (14.0 / 45.0) / 4.0 + (1.0 / 9.0) / 5.0);
    let side = length * (10.0 + 2.0 * under_the_cut);

    for chart in Chart::every() {
        for (part, ground, [under, bulge]) in
            [(Part::Short, 220.0, short), (Part::Past, 380.0, past)]
        {
            for (cover, volume, top, side) in [
                (Cover::Flat, 10.0 * ground, ground, 10.0 * length),
                (Cover::Bulging, 10.0 * ground + 2.0 * under, bulge, side),
            ] {
                let what = format!("{cover:?}, {part:?}, {chart:?}");
                println!("{what}");
                let body = laid(&what, &slab(cover, part, &chart, DVec3::ZERO));
                assert_relative(body.volume(), volume);
                assert_relative(body.area(face_of(&body, TOP)), top);
                assert_relative(body.area(face_of(&body, FLOOR)), top);
                assert_relative(body.area(face_of(&body, CUT)), side);
            }
        }
        let body = laid("parted", &parted_on_top(&chart));
        println!("parted on top, {chart:?}");
        assert_relative(body.volume(), 6000.0 + 2.0 * 5.0 * 600.0 / 9.0);
        assert_relative(body.area(face_of(&body, 0)), short[1]);
        assert_relative(body.area(face_of(&body, 1)), past[1]);
    }
}

/// Along the wave, `∫ f(place, pace) dt` over each of its two parabolas in a
/// parameter of its own, which no knot cuts.
fn along_the_wave(f: impl Fn(DVec2, DVec2) -> f64) -> f64 {
    (WAVE.into_iter())
        .map(|piece| {
            let [start, middle, end] = piece.map(DVec2::from);
            integral(0.0, 1.0, |t| {
                let place = start * ((1.0 - t) * (1.0 - t))
                    + middle * (2.0 * t * (1.0 - t))
                    + end * (t * t);
                let pace = ((middle - start) * (1.0 - t) + (end - middle) * t) * 2.0;
                f(place, pace)
            })
        })
        .sum()
}

/// The pace of the wave jumps by half where its parabolas join, a place no
/// even panel ends at, and the roof cuts the wall across that line.
#[test]
fn a_wall_and_its_edges_that_jump_in_pace_at_a_knot_weigh_what_they_bound() {
    let ground = along_the_wave(|at, pace| at.x * pace.y);
    let volume =
        along_the_wave(|at, pace| (10.0 * at.x + 0.05 * at.x * at.x + 0.05 * at.x * at.y) * pace.y);
    let wall = along_the_wave(|at, pace| roof(at) * pace.length());
    for chart in Chart::every() {
        for (origin, close) in [
            (DVec3::ZERO, 1e-12),
            (DVec3::new(1000.0, -1000.0, 1000.0), 1e-9),
        ] {
            let what = format!("about {origin}, {chart:?}");
            let body = laid(&what, &wavy(&chart, origin));
            for (which, found, expected) in [
                ("the volume", body.volume(), volume),
                ("the wall", body.area(face_of(&body, 0)), wall),
                ("the ground", body.area(face_of(&body, 1)), ground),
                (
                    "the roof",
                    body.area(face_of(&body, 2)),
                    ground * 1.0125f64.sqrt(),
                ),
            ] {
                assert!(
                    (found - expected).abs() <= close * expected,
                    "{what}: {which} is {found}, not {expected}"
                );
            }
        }
    }
}

#[test]
fn an_arc_written_as_a_free_form_weighs_what_its_circle_does() {
    let end = 200.0 - (16.0 - 4.0 * PI);
    let body = laid("a round wall", &rounded(None, true, DVec3::ZERO));
    assert_relative(body.volume(), 30.0 * end);
    assert_relative(body.area(face_of(&body, 0)), 60.0 * PI);
    assert_relative(body.area(face_of(&body, 1)), end);
}

/// Half the circle of radius 6 on the ground from `from` round, as two
/// quarters end to end.
fn half_a_rim(from: DVec2) -> Curve {
    let side = from.perp();
    let half = FRAC_1_SQRT_2;
    let poles = [
        (from, 1.0),
        (from + side, half),
        (side, 1.0),
        (side - from, half),
        (-from, 1.0),
    ]
    .map(|(at, w)| (at * (6.0 * w)).extend(0.0).extend(w))
    .to_vec();
    Weighted {
        degree: 2,
        poles,
        knots: vec![(0.0, 3), (0.4, 2), (1.0, 3)],
    }
    .curve(DVec3::ZERO)
}

/// The tip is held by the face alone: no corner stands there, and the rim says
/// so only by how far round the axis it goes. A rim that could not be read
/// would lose the tip, or weigh by a rule of another kind, without a word.
#[test]
fn a_cone_whose_rim_is_written_as_free_forms_keeps_its_tip() {
    let cone = Cone::through(
        DVec3::ZERO,
        DVec3::Z,
        [[0.0, 6.0], [8.0, 0.0]].map(DVec2::from),
    );
    let outward = cone.normal(0.0).dot(cone.radial(0.0)) > 0.0;
    let (ground, turned) = Plane::through(DVec3::ZERO, DVec3::NEG_Z);
    let face = |surface: Surface, outward: bool, lap: [(usize, bool); 2]| ListedFace {
        surface,
        outward,
        loops: vec![lap.to_vec()],
        poles: Vec::new(),
    };
    let edge = |curve: Curve, ends: [usize; 2]| ListedEdge {
        curve,
        from: 0.0,
        to: 1.0,
        ends: Some(ends),
        sides: vec![(0, true), (1, false)],
    };
    let listing = Listing {
        faces: vec![
            face(Surface::Cone(cone), outward, [(0, true), (1, true)]),
            face(Surface::Plane(ground), !turned, [(1, false), (0, false)]),
        ],
        edges: vec![
            edge(half_a_rim(DVec2::X), [0, 1]),
            edge(half_a_rim(DVec2::NEG_X), [1, 0]),
        ],
        vertices: vec![DVec3::X * 6.0, DVec3::X * -6.0],
    };
    let body = laid("a cone", &listing);
    let held: Vec<DVec3> = (body.face(face_of(&body, 0)).poles.iter())
        .map(|&pole| body.vertex(pole).point)
        .collect();
    assert_eq!(held.len(), 1, "the cone holds {held:?}");
    assert!(held[0].distance(DVec3::Z * 8.0) < 1e-12, "{held:?}");
    assert_relative(body.volume(), 96.0 * PI);
    assert_relative(body.area(face_of(&body, 0)), 60.0 * PI);
    assert_relative(body.area(face_of(&body, 1)), 36.0 * PI);
}

#[test]
fn a_face_whose_edges_are_off_its_patch_weighs_no_number() {
    let chart = Chart::plain();
    let sound = laid(
        "cut short",
        &slab(Cover::Bulging, Part::Short, &chart, DVec3::ZERO),
    );
    let top = sound.face(face_of(&sound, TOP)).surface.0 as usize;
    for (up, weighed) in [(0.0, true), (1.0, false)] {
        let mut body: Body = sound.clone();
        body.surfaces[top] = covering(Cover::Bulging, 10.0 + up, 1.0, &chart, DVec3::ZERO);
        let [volume, area] = [body.volume(), body.area(face_of(&body, TOP))];
        assert_eq!(
            [volume, area].map(|figure| !figure.is_nan()),
            [weighed; 2],
            "{up} off its edges, {volume} and {area}"
        );
    }
}

#[test]
fn the_rule_the_figures_here_are_worked_out_by_is_exact_on_a_polynomial() {
    let found = integral(0.0, 2.0, |x| x.powi(40));
    assert_relative(found, 2f64.powi(41) / 41.0);
}
