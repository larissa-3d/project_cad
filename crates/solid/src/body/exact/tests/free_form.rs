//! A body one face or one edge of which is a free form, asked for every
//! operation that changes a body. No file nor step makes one yet: the kernel's
//! own box is given one by hand, its corners and the names of its edges left as
//! they were, so that every operation finds the edge it is asked for.
//!
//! Closes #1406 — the first half of its fourth criterion only; the relation
//! of a free form with each other kind of surface is answered in
//! `brep/relation/tests/free_form.rs`.
//! - On a box with bulging top and bottom, a union, a difference either way, a
//!   chamfer and a fillet of one edge or several each answer `FreeForm` —
//!   `a_box_with_bulging_top_and_bottom_is_joined_and_cut_neither_way` and
//!   `no_edge_of_a_box_with_bulging_top_and_bottom_is_chamfered_or_rounded`
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is what no file makes.
//! - It is exported to STEP: a free-form face is, a free-form edge is still
//!   refused by its name —
//!   `a_free_form_face_is_written_to_step_and_a_free_form_edge_is_not`

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::box_from;
use crate::body::Body;
use crate::body::exact::Exact;
use crate::brep::{
    self, Curve, Declined, EdgeName, SplineCurve, SplineSurface, Surface, WrittenCurve,
    WrittenSurface,
};
use crate::profile::{Contour, Frame, Run};
use crate::step::{self, Unwritten};

const SIZE: DVec3 = DVec3::new(30.0, 20.0, 10.0);

/// The faces of a box raised from the ground, by their numbers.
const FLOOR: u32 = 0;
const TOP: u32 = 1;

fn plain() -> Body {
    Body::of_exact(box_from(DVec3::ZERO, SIZE))
}

/// The box once `change` is made to its matter, its edges named again.
fn changed(change: impl FnOnce(&mut brep::Body)) -> Body {
    let exact = box_from(DVec3::ZERO, SIZE);
    let mut brep = exact.brep.clone();
    change(&mut brep);
    Body::of_exact(Exact::of(brep, exact.next, 0, BTreeMap::new()))
}

/// A patch over the whole box at `height`, its four sides straight there and
/// its middle a quarter of `rise` higher.
fn bulge(height: f64, rise: f64) -> Surface {
    let poles = (0..9).map(|rank| {
        let raised = if rank == 4 { rise } else { 0.0 };
        DVec3::new(
            SIZE.x / 2.0 * f64::from(rank / 3),
            SIZE.y / 2.0 * f64::from(rank % 3),
            height + raised,
        )
    });
    let written = WrittenSurface {
        degrees: [2, 2],
        counts: [3, 3],
        poles: poles.collect(),
        weights: None,
        knots: [vec![(0.0, 3), (1.0, 3)], vec![(0.0, 3), (1.0, 3)]],
    };
    Surface::Spline(SplineSurface::try_from(written).expect("the bulge is held"))
}

/// Lays the face numbered `number` on `surface`.
fn laid(brep: &mut brep::Body, number: u32, surface: Surface) {
    let face = (brep.face_ids())
        .find(|&face| brep.numbers(face).contains(&number))
        .expect("the box has the face");
    let rank = brep.face(face).surface.0 as usize;
    brep.surfaces[rank] = surface;
}

fn bulging() -> Body {
    changed(|brep| {
        laid(brep, TOP, bulge(SIZE.z, 5.0));
        laid(brep, FLOOR, bulge(0.0, -5.0));
    })
}

/// The box, one face of it a free form and every other flat.
fn bulging_on_top() -> Body {
    changed(|brep| laid(brep, TOP, bulge(SIZE.z, 5.0)))
}

/// The box, every face flat, one of its edges written as a free-form curve.
fn with_a_free_form_edge() -> Body {
    changed(|brep| {
        let edge = brep.edge_ids().next().expect("the box has edges");
        let written = brep.edge(edge).clone();
        let curve = brep.curve(written.curve);
        let straight = WrittenCurve {
            degree: 1,
            poles: vec![curve.point(written.from), curve.point(written.to)],
            weights: None,
            knots: vec![(written.from, 2), (written.to, 2)],
        };
        let free = SplineCurve::try_from(straight).expect("the edge is held");
        brep.curves[written.curve.0 as usize] = Curve::Spline(free);
    })
}

/// Every box holding a free form, by what it is called.
fn free_forms() -> [(&'static str, Body); 3] {
    [
        ("bulging top and bottom", bulging()),
        ("bulging on top", bulging_on_top()),
        ("one free-form edge", with_a_free_form_edge()),
    ]
}

/// A round post through the middle of the box, a block over a corner of it,
/// one within it and one far from it: every way a tool stands to a part.
fn tools() -> [(&'static str, Body); 4] {
    let frame = Frame {
        origin: DVec3::Z * -5.0,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let center = DVec2::new(15.0, 10.0);
    let disc = Contour {
        corners: vec![center + DVec2::X * 4.0],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    let post = Exact::raised(&disc, &[], frame, DVec3::Z * 20.0).expect("the post raises");
    let block = |low: [f64; 3], high: [f64; 3]| box_from(DVec3::from(low), DVec3::from(high));
    [
        ("a post through it", post),
        (
            "a block over its corner",
            block([25.0, 15.0, 5.0], [40.0, 30.0, 15.0]),
        ),
        ("a block within it", block([5.0, 5.0, 3.0], [9.0, 9.0, 6.0])),
        (
            "a block far from it",
            block([80.0, 0.0, 0.0], [90.0, 10.0, 10.0]),
        ),
    ]
    .map(|(what, tool)| (what, Body::of_exact(tool)))
}

/// The upright edges, each between two flat sides.
fn uprights(body: &Body) -> Vec<EdgeName> {
    named(body, |number| number > TOP)
}

/// The edges both of whose faces answer to a number `wanted` takes.
fn named(body: &Body, wanted: impl Fn(u32) -> bool) -> Vec<EdgeName> {
    (body.edge_names().into_iter())
        .filter(|name| name.between.iter().flatten().all(|&number| wanted(number)))
        .collect()
}

#[test]
fn a_box_with_bulging_top_and_bottom_is_joined_and_cut_neither_way() {
    for (what, tool) in tools() {
        for made in [
            plain().union(&tool),
            tool.union(&plain()),
            plain().difference(&tool),
            tool.difference(&plain()),
        ] {
            assert!(made.is_ok(), "the plain box and {what}: {made:?}");
        }
        for (which, part) in free_forms() {
            for (how, made) in [
                ("joined to", part.union(&tool)),
                ("joined, second, to", tool.union(&part)),
                ("cut by", part.difference(&tool)),
                ("taken out of", tool.difference(&part)),
            ] {
                assert_eq!(
                    made,
                    Err(Declined::FreeForm),
                    "the box of {which}, {how} {what}"
                );
            }
        }
    }
    let (one, other) = (bulging(), bulging_on_top());
    for made in [one.union(&other), one.difference(&other), one.union(&one)] {
        assert_eq!(made, Err(Declined::FreeForm), "two boxes of free forms");
    }
}

#[test]
fn no_edge_of_a_box_with_bulging_top_and_bottom_is_chamfered_or_rounded() {
    let standing = uprights(&plain());
    assert_eq!(standing.len(), 4, "{standing:?}");
    let over_the_top: Vec<EdgeName> = (plain().edge_names().into_iter())
        .filter(|name| name.between.iter().any(|side| side[..] == [TOP]))
        .collect();
    assert_eq!(over_the_top.len(), 4, "{over_the_top:?}");

    let apart = [standing[0].clone(), standing[1].clone()];
    for (edges, names) in [
        ("two uprights", &apart[..]),
        ("every upright", &standing[..]),
        ("one edge of the top", &over_the_top[..1]),
        ("the four edges of the top", &over_the_top[..]),
    ] {
        let part = plain();
        assert!(
            part.chamfer_edges(names, 1.0).is_ok(),
            "the plain box's {edges}"
        );
        assert!(
            part.fillet_edges(names, 1.0).is_ok(),
            "the plain box's {edges}"
        );
        for (which, part) in free_forms() {
            assert!(
                names.iter().all(|name| part.lost(name).is_none()),
                "{edges}"
            );
            let chamfered = part.chamfer_edges(names, 1.0).map(|made| made.body);
            assert_eq!(chamfered, Err(Declined::FreeForm), "{edges} of {which}");
            let rounded = part.fillet_edges(names, 1.0).map(|made| made.body);
            assert_eq!(rounded, Err(Declined::FreeForm), "{edges} of {which}");
        }
    }
    for name in &standing {
        for (which, part) in free_forms() {
            let chamfered = part.chamfer(name, 1.0).map(|made| made.body);
            assert_eq!(chamfered, Err(Declined::FreeForm), "{name:?} of {which}");
            let rounded = part.fillet(name, 1.0).map(|made| made.body);
            assert_eq!(rounded, Err(Declined::FreeForm), "{name:?} of {which}");
        }
    }
}

/// Looking behind a plane cuts the body by a slab, where it can: a drawing is
/// all that may come of a free form, never a solid the kernel vouches for.
#[test]
fn what_stands_behind_a_plane_through_a_free_form_is_no_exact_solid() {
    let through = |body: &Body| body.behind(DVec3::X, 12.0);
    assert!(through(&plain()).is_exact(), "the plain box is cut");
    for (which, part) in free_forms() {
        assert!(!through(&part).is_exact(), "the box of {which}");
    }
}

#[test]
fn a_box_every_face_and_edge_of_which_is_flat_and_straight_is_no_free_form() {
    let same = changed(|_| {});
    assert_eq!(same, plain());
    for (which, part) in free_forms() {
        assert_ne!(part, plain(), "the box of {which}");
        assert_eq!(part.edge_names(), plain().edge_names(), "{which}");
        assert_eq!(part.clone(), part, "{which}");
    }
}

#[test]
fn a_free_form_face_is_written_to_step_and_a_free_form_edge_is_not() {
    for (which, part) in [("top and bottom", bulging()), ("on top", bulging_on_top())] {
        let written = step::of(&part, 1.0);
        let text = written.unwrap_or_else(|refused| panic!("bulging {which}: {refused:?}"));
        let read = step::read(&text, 1.0).expect("the file is read again");
        assert_eq!(read.len(), 1, "bulging {which}");
        let (was, is) = (part.volume(), read[0].volume());
        assert!(
            (was - is).abs() <= 1e-9 * was,
            "bulging {which}: {was} mm³ written as {is}"
        );
    }
    assert_eq!(
        step::of(&with_a_free_form_edge(), 1.0),
        Err(Unwritten::FreeForm)
    );
}
