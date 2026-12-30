//! A STEP solid with a face on a B-spline surface the kernel does not hold is
//! declined by its face, for what is wrong with it, within a bounded time.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! bullets on what is declined.
//! - Closed, creased, folded, pointed: each on a solid nothing else is wrong
//!   with, by the number of its face, its name, and which of the four —
//!   `a_closed_creased_folded_or_pointed_patch_is_declined_by_its_face_and_its_flaw`;
//!   a side a tenth of a millionth of a millimetre long, or a slit as wide, is
//!   nothing on a part of metres, whose tolerance is some thirty times that —
//!   `on_a_part_of_metres_a_side_or_a_slit_under_its_tolerance_is_a_point_or_none`
//! - no area: a patch whose poles are one point, or stand on one line, is still
//!   declined as a surface not held, by its keyword —
//!   `a_patch_of_no_area_is_declined_as_a_surface_not_held`
//! - too much work: a patch of 25 by 25 degrees over 40 by 40 poles, sound and
//!   under its edges, is declined by its face and for its cost, soon —
//!   `a_patch_asking_for_too_much_work_is_declined_by_its_name_and_soon`
//! - a weight of nought, a wrong count, and that no broken file panics — no
//!   test: here; held in
//!   `crates/solid/tests/a_b_spline_surface_written_badly_in_a_step_file_is_malformed_and_never_panics.rs`

mod patches;

use std::sync::mpsc;
use std::time::Duration;

use glam::{DVec2, DVec3};
use larissa_solid::step::{self, PatchFlaw, Unread};

use patches::draft::Unit;
use patches::{Patch, box_with_a_top, face_named, prism, shaft_walled_by, the_bulge, the_ring};

/// The box's top, its inner poles moved: along the rim it is the flat top.
fn a_top_over(columns: usize, moved: impl Fn(usize, usize) -> DVec3) -> Patch {
    let row = |i: usize| {
        (0..3)
            .map(|j| {
                let across = DVec2::new(
                    30.0 * i as f64 / (columns - 1) as f64,
                    20.0 * j as f64 / 2.0,
                );
                across.extend(10.0) + moved(i, j)
            })
            .collect()
    };
    Patch::bezier((0..columns).map(row).collect())
}

/// Two pieces meeting at a ridge halfway along the box, which dies out on its
/// front and back.
fn creased() -> Patch {
    let ridge = |i: usize, j: usize| {
        let rise = [0.0, 2.0, 4.0, 2.0, 0.0][i];
        DVec3::Z * if j == 1 { rise } else { 0.0 }
    };
    Patch {
        degrees: [2, 2],
        knots: [vec![(0.0, 3), (0.5, 2), (1.0, 3)], vec![(0.0, 3), (1.0, 3)]],
        ..a_top_over(5, ridge)
    }
}

/// A cubic whose middle runs forth, back and forth again.
fn folded() -> Patch {
    a_top_over(4, |i, j| {
        DVec3::X
            * if j == 1 {
                [0.0, 90.0, -90.0, 0.0][i]
            } else {
                0.0
            }
    })
}

/// A prism on a triangle, `scale` times ten long, its top on a flat patch one
/// side of which is `tip` long, astride the corner at the origin.
fn pointed(scale: f64, tip: f64) -> String {
    let base = [
        DVec2::ZERO,
        DVec2::new(10.0, -5.0) * scale,
        DVec2::new(10.0, 5.0) * scale,
    ];
    let height = 10.0 * scale;
    let half = DVec2::Y * tip / 2.0;
    let row = |low: DVec2, high: DVec2| vec![low.extend(height), high.extend(height)];
    let top = Patch::bezier(vec![row(-half, half), row(base[1], base[2])]);
    prism(Unit::Millimetres, &base, height, [None, Some(&top)])
}

#[track_caller]
fn is_declined_for(text: &str, name: &str, why: PatchFlaw, what: &str) {
    assert_eq!(
        step::read(text, 1.0).err(),
        Some(Unread::UnheldPatch {
            face: face_named(text, name),
            name: name.to_owned(),
            why,
        }),
        "{what}"
    );
}

#[test]
fn a_closed_creased_folded_or_pointed_patch_is_declined_by_its_face_and_its_flaw() {
    let ring = the_ring(10.0, 30.0, 0.0);
    for (what, text, name, why) in [
        (
            "a shaft's wall on one patch",
            shaft_walled_by(&ring, 10.0, 30.0),
            "Wall",
            PatchFlaw::Closed,
        ),
        (
            "the same, its patch closed the other way",
            shaft_walled_by(&ring.transposed(), 10.0, 30.0),
            "Wall",
            PatchFlaw::Closed,
        ),
        (
            "a top with a ridge",
            box_with_a_top(&creased()),
            "Top",
            PatchFlaw::Creased,
        ),
        (
            "a top folded on itself",
            box_with_a_top(&folded()),
            "Top",
            PatchFlaw::Folded,
        ),
        (
            "a triangle on a patch of a side of no length",
            pointed(1.0, 0.0),
            "Top",
            PatchFlaw::Pointed,
        ),
    ] {
        is_declined_for(&text, name, why, what);
    }
}

/// Each reaches three metres from the origin, where two places are one within
/// three millionths of a millimetre.
#[test]
fn on_a_part_of_metres_a_side_or_a_slit_under_its_tolerance_is_a_point_or_none() {
    is_declined_for(
        &pointed(300.0, 1e-7),
        "Top",
        PatchFlaw::Pointed,
        "a prism of three metres, a side of its top's patch 1e-7 mm long",
    );
    let ring = the_ring(3000.0, 1000.0, 1e-7);
    is_declined_for(
        &shaft_walled_by(&ring, 3000.0, 1000.0),
        "Wall",
        PatchFlaw::Closed,
        "a shaft of three metres, its wall's patch open by 1e-7 mm",
    );
}

#[test]
fn a_patch_of_no_area_is_declined_as_a_surface_not_held() {
    let flat = the_bulge(DVec2::new(30.0, 20.0), 10.0, 0.0);
    let line = |pole: DVec3| DVec3::new(pole.x, pole.x / 3.0, 10.0);
    let weights = vec![vec![1.0, 2.0, 1.0]; 3];
    let plain = "B_SPLINE_SURFACE_WITH_KNOTS";
    for (what, patch, keyword) in [
        (
            "one point",
            flat.clone().mapped(|_| DVec3::splat(3.0)),
            plain,
        ),
        ("one line", flat.clone().mapped(line), plain),
        (
            "one point, weighed",
            flat.mapped(|_| DVec3::splat(3.0)).weighing(weights),
            "B_SPLINE_SURFACE",
        ),
    ] {
        let text = box_with_a_top(&patch);
        assert_eq!(
            step::read(&text, 1.0).err(),
            Some(Unread::UnheldSurface {
                face: face_named(&text, "Top"),
                name: "Top".to_owned(),
                keyword: keyword.to_owned(),
            }),
            "a patch whose poles stand on {what}"
        );
    }
}

/// A top of `degree` each way over `count` poles each way, a pole standing at
/// the middle of the knots that weigh on it so that the patch runs evenly, and
/// one of them raised: nothing is wrong with it but what it costs.
fn a_costly_top(degree: usize, count: usize) -> Patch {
    let spans = count - degree;
    let mut knots = vec![(0.0, degree + 1)];
    knots.extend((1..spans).map(|knot| (knot as f64, 1)));
    knots.push((spans as f64, degree + 1));
    let each: Vec<f64> = (knots.iter())
        .flat_map(|&(knot, times)| vec![knot; times])
        .collect();
    let share =
        |at: usize| each[at + 1..=at + degree].iter().sum::<f64>() / (degree * spans) as f64;
    let row = |i: usize| {
        (0..count)
            .map(|j| {
                let raised = if (i, j) == (count / 2, count / 2) {
                    1.0
                } else {
                    0.0
                };
                DVec3::new(30.0 * share(i), 20.0 * share(j), 10.0 + raised)
            })
            .collect()
    };
    Patch {
        degrees: [degree; 2],
        poles: (0..count).map(row).collect(),
        weights: None,
        knots: [knots.clone(), knots],
    }
}

/// How long the patch may take, on a machine at work: read whole it takes some
/// twenty seconds before its edges are looked at, and its text a hundredth of
/// one.
const SOON: Duration = Duration::from_secs(4);

#[test]
fn a_patch_asking_for_too_much_work_is_declined_by_its_name_and_soon() {
    let text = box_with_a_top(&a_costly_top(25, 40));
    let (tell, told) = mpsc::channel();
    let read = text.clone();
    std::thread::spawn(move || tell.send(step::read(&read, 1.0).err()));

    let unread = told
        .recv_timeout(SOON)
        .unwrap_or_else(|_| panic!("the patch is still being read after {SOON:?}"));

    assert_eq!(
        unread,
        Some(Unread::UnheldPatch {
            face: face_named(&text, "Top"),
            name: "Top".to_owned(),
            why: PatchFlaw::Costly,
        }),
        "a patch of 25 by 25 degrees over 40 by 40 poles"
    );
}
