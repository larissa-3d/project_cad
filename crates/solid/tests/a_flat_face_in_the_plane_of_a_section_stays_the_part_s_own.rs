//! A part with a free-form face cut along the plane of one of its flat faces,
//! with matter beyond it elsewhere: the face stays the part's own, and only the
//! rest of the cut is filled.
//!
//! Closes #1469 — the whole transcription is in
//! `crates/solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`;
//! this is a plane lying in a flat face.
//! - found in review: a flat face in the cutting plane keeps its number and its
//!   plane, and is measured, as on the same part with no free form; the face
//!   that fills the cut covers what is left of it, beside it, on both sides of
//!   it, next to a hole and round it —
//!   `a_flat_face_in_the_plane_keeps_its_number_and_the_rest_of_the_cut_is_filled`;
//!   the other way of keeping, that face is not there and the cut alone is
//!   filled — `beyond_a_flat_face_in_the_plane_the_cut_alone_is_filled`; and
//!   on a part already cut —
//!   `a_flat_face_in_the_plane_of_a_second_cut_keeps_its_number`

mod patches;
mod sectioned;

use std::f64::consts::PI;

use glam::DVec3;
use larissa_solid::Body;
use patches::{Midway, flat_midway};
use sectioned::{SUMMED, area, drawn_volume, drawn_within, left_behind, on_the_plane, opened};

const PLANE: (DVec3, f64) = (DVec3::X, 15.0);
const BEYOND: (DVec3, f64) = (DVec3::NEG_X, -15.0);

/// A solid with a flat face midway, that face's area and perimeter, how much of
/// the plane is cut beside it, and what is enclosed before the plane and beyond.
struct Case {
    midway: Midway,
    face: (f64, f64),
    cut: f64,
    volumes: [f64; 2],
    /// How long the round outlines on the plane are.
    round: f64,
    on_the_face: DVec3,
    on_the_cut: DVec3,
}

fn cases() -> [Case; 4] {
    let bore = 9.0 * PI;
    let at = |y: f64| DVec3::new(15.0, y, 5.0);
    [
        Case {
            midway: Midway::Step,
            face: (100.0, 40.0),
            cut: 100.0,
            volumes: [3000.0, 1500.0],
            round: 0.0,
            on_the_face: at(15.0),
            on_the_cut: at(5.0),
        },
        Case {
            midway: Midway::Notch,
            face: (80.0, 36.0),
            cut: 120.0,
            volumes: [3000.0, 1800.0],
            round: 0.0,
            on_the_face: at(10.0),
            on_the_cut: at(17.0),
        },
        Case {
            midway: Midway::StepBesideABore,
            face: (100.0, 40.0),
            cut: 100.0 - bore,
            volumes: [3000.0 - 15.0 * bore, 1500.0 - 15.0 * bore],
            round: 6.0 * PI,
            on_the_face: at(10.5),
            on_the_cut: at(9.0),
        },
        Case {
            midway: Midway::BoreFloor,
            face: (bore, 6.0 * PI),
            cut: 200.0 - bore,
            volumes: [3000.0, 3000.0 - 15.0 * bore],
            round: 6.0 * PI,
            on_the_face: at(10.0),
            on_the_cut: at(3.0),
        },
    ]
}

fn drawn(body: &Body, face: usize) -> f64 {
    area(&body.triangles_of(face).collect::<Vec<_>>())
}

/// What a ray running back along `normal` meets at `point`.
#[track_caller]
fn met(body: &Body, point: DVec3, normal: DVec3, what: &str) -> usize {
    let hit = (body.ray_hit(point + normal * 40.0, -normal))
        .unwrap_or_else(|| panic!("{what}: nothing is met at {point}"));
    assert!(
        (hit.distance - 40.0).abs() <= 1e-6 && hit.normal.distance(normal) <= 1e-9,
        "{what}: {hit:?} is not on the plane, facing {normal}"
    );
    hit.face
}

/// The flat face of `part` at `on_the_face` as `left` shows it: its own number,
/// its plane, every triangle of it.
#[track_caller]
fn keeps_its_face(left: &Body, part: &Body, on_the_face: DVec3, what: &str) -> usize {
    let own = met(part, on_the_face, DVec3::X, what);
    assert_eq!(
        met(left, on_the_face, DVec3::X, what),
        own,
        "{what}: the face in the plane is met under another number"
    );
    assert!(left.has_face(own) && left.is_flat(own), "{what}");
    assert_eq!(left.plane_of(own), part.plane_of(own), "{what}");
    own
}

#[test]
fn a_flat_face_in_the_plane_keeps_its_number_and_the_rest_of_the_cut_is_filled() {
    for case in cases() {
        let what = format!("{:?}", case.midway);
        let part = opened(&flat_midway(case.midway, true));
        let analytic = opened(&flat_midway(case.midway, false));

        let left = left_behind(&part, PLANE, &what);

        let own = keeps_its_face(&left, &part, case.on_the_face, &what);
        let (shown, whole) = (drawn(&left, own), drawn(&part, own));
        assert!(
            (shown - whole).abs() <= SUMMED * whole,
            "{what}: {shown} mm² of the face are shown, of {whole}"
        );
        let measured = part.area_of(own).zip(part.perimeter_of(own));
        assert!(
            measured.is_some_and(|(area, perimeter)| {
                (area - case.face.0).abs() <= 1e-9 && (perimeter - case.face.1).abs() <= 1e-9
            }),
            "{what}: the face under that number measures {measured:?}, not {:?}",
            case.face
        );

        let cap = met(&left, case.on_the_cut, DVec3::X, &what);
        assert!(
            cap >= part.faces_end() && !left.has_face(cap) && !left.is_flat(cap),
            "{what}: the cut is met as the part's face {cap}"
        );
        let on_the_plane = area(&on_the_plane(&left, PLANE)[0]);
        let within = drawn_within(&part) * case.round + 1e-9;
        assert!(
            (on_the_plane - shown - case.cut).abs() <= within,
            "{what}: beside the face, {} mm² are filled, not {}",
            on_the_plane - shown,
            case.cut
        );
        let kept = drawn_volume(&left);
        assert!(
            (kept - case.volumes[0]).abs() <= drawn_within(&part) * 15.0 * case.round + 1e-6,
            "{what}: {kept} mm³ are kept, not {}",
            case.volumes[0]
        );

        let as_exact = analytic.behind(PLANE.0, PLANE.1);
        assert!(as_exact.is_exact(), "{what}: with no free form, it is cut");
        let as_met = met(&as_exact, case.on_the_face, DVec3::X, &what);
        assert!(
            as_met == own && as_exact.has_face(own) && as_exact.is_flat(own),
            "{what}: with no free form, the face is met as {as_met}, not {own}"
        );
    }
}

#[test]
fn beyond_a_flat_face_in_the_plane_the_cut_alone_is_filled() {
    for case in cases() {
        let what = format!("beyond {:?}", case.midway);
        let part = opened(&flat_midway(case.midway, true));
        let own = met(&part, case.on_the_face, DVec3::X, &what);

        let left = left_behind(&part, BEYOND, &what);

        assert!(!left.has_face(own), "{what}: the face is behind");
        let through = left.ray_hit(case.on_the_face + DVec3::NEG_X * 40.0, DVec3::X);
        assert!(
            through.is_none_or(|hit| hit.distance > 40.0 + 1e-6),
            "{what}: where the face was, {through:?} is met on the plane"
        );
        let cap = met(&left, case.on_the_cut, DVec3::NEG_X, &what);
        assert!(cap >= part.faces_end() && !left.has_face(cap), "{what}");
        let filled = area(&on_the_plane(&left, BEYOND)[0]);
        assert!(
            (filled - case.cut).abs() <= drawn_within(&part) * case.round + 1e-9,
            "{what}: {filled} mm² are filled, not {}",
            case.cut
        );
        let kept = drawn_volume(&left);
        assert!(
            (kept - case.volumes[1]).abs() <= drawn_within(&part) * 15.0 * case.round + 1e-6,
            "{what}: {kept} mm³ are kept, not {}",
            case.volumes[1]
        );
    }
}

#[test]
fn a_flat_face_in_the_plane_of_a_second_cut_keeps_its_number() {
    for case in cases() {
        let what = format!("{:?} cut twice", case.midway);
        let part = opened(&flat_midway(case.midway, true));
        let lower = left_behind(&part, (DVec3::Z, 6.0), &what);

        let left = left_behind(&lower, PLANE, &what);

        let own = keeps_its_face(&left, &part, case.on_the_face, &what);
        let (shown, was) = (drawn(&left, own), drawn(&lower, own));
        assert!(
            (shown - was).abs() <= SUMMED * was,
            "{what}: {shown} mm² of the face are shown, of {was}"
        );
        let caps = [
            met(&left, case.on_the_cut, DVec3::X, &what),
            met(&left, DVec3::new(6.0, 1.0, 6.0), DVec3::Z, &what),
        ];
        assert!(
            caps[0] != caps[1] && caps.iter().all(|&cap| cap >= part.faces_end()),
            "{what}: the two cuts are met as {caps:?}"
        );
    }
}
