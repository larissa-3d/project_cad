//! A part with free-form faces cut by a plane is closed there by a face laid on
//! the triangles it is drawn with, whichever side is kept.
//!
//! Closes #1469.
//! - The bulging box cut at mid-depth is closed, its cut has an area of 350 and
//!   half its volume is kept, within the drawing's tolerance —
//!   `the_bulging_box_cut_at_mid_depth_is_closed_on_its_cut_and_keeps_half_its_volume`;
//!   so is a face with weights —
//!   `a_rounded_box_and_a_domed_cube_are_filled_as_the_bulging_one_is`
//! - Cut twice, by a plane that misses, by one through a corner, by one lying in
//!   a flat face and kept from either side: closed each time, with nothing
//!   doubled — `cut_twice_each_cut_is_filled_and_faces_its_own_way`,
//!   `a_plane_that_misses_leaves_the_whole_body_or_nothing_of_it`,
//!   `a_plane_through_a_corner_is_filled_on_both_sides`,
//!   `a_plane_through_a_corner_that_takes_nothing_leaves_the_whole_body_or_nothing`,
//!   `a_plane_lying_in_an_end_leaves_the_whole_body_or_nothing_of_it`,
//!   `a_plane_lying_in_a_flat_face_with_matter_on_both_sides_covers_it_once` and
//!   `a_plane_through_the_rim_of_a_bulge_parts_the_bulge_from_the_box`; at any
//!   slant, both ways of keeping make up the body —
//!   `whatever_the_plane_the_two_sides_are_closed_and_make_up_the_body`
//! - In the application the section view of the box is filled, and does not
//!   change from frame to frame — no test: here; held in
//!   `crates/app/tests/measuring_and_sectioning_an_imported_part.rs` by
//!   `the_section_view_of_an_imported_bulging_box_is_filled_and_stays_as_it_is`
//! - The bulging box, the domed cube and the rounded box are written, read and
//!   written again: the same bodies, checked by a reader of STEP that is not the
//!   kernel's — no test: here; held in
//!   `crates/solid/tests/a_b_spline_face_written_to_step.rs` by
//!   `each_solid_with_a_free_form_face_is_written_read_and_written_again_the_same`
//! - the outline of a cut may be curved, in several pieces, or hold a hole —
//!   `a_cut_across_the_bulge_is_filled_within_its_curved_outline`,
//!   `a_cut_along_a_bore_is_filled_in_two_pieces` and
//!   `a_cut_across_a_bore_or_a_void_is_filled_round_the_hole`
//! - nothing can be drawn on, nor named from, the face that fills a cut —
//!   `the_face_that_fills_a_cut_is_met_but_no_face_of_the_body`; it is lit
//!   flat, whatever face it meets —
//!   `the_face_that_fills_a_cut_is_lit_as_one_flat_face`
//! - sections of parts without a free-form face are the same, to the bit —
//!   no test: here; held in
//!   `crates/solid/tests/a_part_of_analytic_faces_is_cut_and_written_as_it_was.rs`
//!   by `every_section_of_a_part_without_a_free_form_is_as_it_was`
//! - a cut that cannot be filled is left open — no test: here; no file opens as
//!   a body whose drawing has a hole, and one is made by hand in
//!   `crates/solid/src/body/tests/section.rs`, by
//!   `a_cut_of_a_free_form_that_no_face_can_fill_is_left_open`

mod patches;

use std::f64::consts::PI;

use glam::DVec3;
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::{Body, step};
use patches::draft::Unit;
use patches::{
    BULGING_BOX_VOLUME, DOMED_CUBE_VOLUME, ROUNDED_BOX_VOLUME, bored_bulging_box, box_with_a_top,
    bulging_box, domed_cube, rounded_box, stepped_block, the_bulge, the_round,
};

type Triangle = [DVec3; 3];

/// A plane, `normal · p = offset`.
type Plane = (DVec3, f64);

/// How far the drawn triangles may stand from the true surfaces, as a share of
/// the reach.
const DRAWN: f64 = 2e-4;

/// How far apart two sums over one set of triangles may stand, relative to
/// their size.
const SUMMED: f64 = 1e-9;

fn opened(text: &str) -> Body {
    let mut bodies =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("it does not open: {unread:?}"));
    assert_eq!(bodies.len(), 1, "it is read as several solids");
    bodies.remove(0)
}

fn reach(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    low.abs().max(high.abs()).max_element()
}

fn drawn_within(body: &Body) -> f64 {
    DRAWN * reach(body)
}

fn area(triangles: &[Triangle]) -> f64 {
    let doubled = |[a, b, c]: &Triangle| (*b - *a).cross(*c - *a).length();
    triangles.iter().map(doubled).sum::<f64>() / 2.0
}

/// The triangles of `body` lying on the plane, those facing along its normal
/// and those facing back.
fn on_the_plane(body: &Body, (normal, offset): Plane) -> [Vec<Triangle>; 2] {
    let near = 1e-9 * reach(body);
    (body.triangles().into_iter())
        .filter(|corners| {
            (corners.iter()).all(|corner| (corner.dot(normal) - offset).abs() <= near)
        })
        .partition::<Vec<_>, _>(|[a, b, c]| (*b - *a).cross(*c - *a).dot(normal) > 0.0)
        .into()
}

/// What is left of `body` behind the plane, held to a surface with no hole that
/// passes through itself nowhere, none of it in front, and covering the plane
/// once if at all, facing out.
#[track_caller]
fn left_behind(body: &Body, plane: Plane, what: &str) -> Body {
    let (normal, offset) = plane;
    let left = body.behind(normal, offset);
    let triangles = left.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: a hole is left");
    assert!(left.is_closed(), "{what}: it says it is open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    let near = 1e-9 * reach(body);
    let in_front = (triangles.iter().flatten()).find(|at| at.dot(normal) - offset > near);
    assert_eq!(in_front, None, "{what}: this stands in front of the plane");
    if !left.is_empty() {
        // Three points in a line, as rounded, may turn either way.
        let back = area(&on_the_plane(&left, plane)[1]);
        assert!(
            back <= SUMMED * area(&triangles),
            "{what}: {back} mm² on the plane face into the matter"
        );
    }
    left
}

/// Both sides of a plane no face of `body` lies in: each closed, filled over
/// one area, and making up together what the whole is drawn with.
#[track_caller]
fn parted(body: &Body, (normal, offset): Plane, what: &str) -> [Body; 2] {
    let sides = [(normal, offset), (-normal, -offset)];
    let [behind, beyond] = sides.map(|side| left_behind(body, side, what));
    let filled = [(&behind, sides[0]), (&beyond, sides[1])].map(|(side, plane)| {
        if side.is_empty() {
            return 0.0;
        }
        area(&on_the_plane(side, plane)[0])
    });
    let whole = body.triangles();
    let (surface, drawn) = (area(&whole), drawn_volume(body));
    assert!(
        (filled[0] - filled[1]).abs() <= SUMMED * surface,
        "{what}: one side is filled over {} mm², the other over {}",
        filled[0],
        filled[1]
    );
    let both = drawn_volume(&behind) + drawn_volume(&beyond);
    assert!(
        (both - drawn).abs() <= SUMMED * drawn,
        "{what}: the two sides enclose {both} mm³, the whole is drawn round {drawn}"
    );
    let skin = area(&behind.triangles()) + area(&beyond.triangles()) - filled[0] - filled[1];
    assert!(
        (skin - surface).abs() <= SUMMED * surface,
        "{what}: the two sides keep {skin} mm² of the {surface} drawn"
    );
    [behind, beyond]
}

/// What the triangles of a body enclose, its volume being its true one.
fn drawn_volume(body: &Body) -> f64 {
    (body.triangles().iter())
        .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
        .sum()
}

/// How much is filled on the plane and enclosed behind it, against `cut` and
/// `volume`, each within what the drawing's tolerance takes off an outline
/// `round` long and off a surface of `skin`.
#[track_caller]
fn measures(left: &Body, plane: Plane, (cut, round): (f64, f64), (volume, skin): (f64, f64)) {
    let within = drawn_within(left);
    let [filled, _] = on_the_plane(left, plane);
    let filled = area(&filled);
    assert!(
        (filled - cut).abs() <= within * round + SUMMED * cut,
        "the cut is filled over {filled} mm², not {cut}"
    );
    assert!(
        (left.volume() - volume).abs() <= within * skin,
        "{} mm³ are kept, not {volume}",
        left.volume()
    );
}

#[test]
fn the_bulging_box_cut_at_mid_depth_is_closed_on_its_cut_and_keeps_half_its_volume() {
    let body = opened(&bulging_box());
    // Halfway across, each bulge stands 5·u(1 - u) over its rim.
    let plane = (DVec3::Y, 10.0);

    let halves = parted(&body, plane, "the box at mid-depth");

    for (half, side) in halves.iter().zip([plane, (-plane.0, -plane.1)]) {
        measures(
            half,
            side,
            (350.0, 80.0),
            (BULGING_BOX_VOLUME / 2.0, 1800.0),
        );
    }
    let again = body.behind(plane.0, plane.1);
    assert_eq!(again, halves[0], "the same cut twice is drawn otherwise");
}

#[test]
fn a_rounded_box_and_a_domed_cube_are_filled_as_the_bulging_one_is() {
    let rounded = opened(&rounded_box(Unit::Millimetres, &the_round()));
    let half = (DVec3::X, 15.0);
    let [left, _] = parted(&rounded, half, "the rounded box");
    let across = ROUNDED_BOX_VOLUME / 30.0;
    measures(
        &left,
        half,
        (across, 60.0),
        (ROUNDED_BOX_VOLUME / 2.0, 1400.0),
    );

    let domed = opened(&domed_cube());
    let half = (DVec3::X, 8.0);
    let [left, _] = parted(&domed, half, "the domed cube beside its void");
    assert!(left.volume() > 0.0 && left.volume() < DOMED_CUBE_VOLUME / 4.0);
}

#[test]
fn a_cut_across_the_bulge_is_filled_within_its_curved_outline() {
    let body = opened(&bulging_box());
    let plane = (DVec3::Z, 10.5);

    let [_, cap] = parted(&body, plane, "the box through its bulge");

    // The bulge stands 20·u(1 - u)·v(1 - v) over the rim: the area where that
    // passes a half, and the matter there, by Gauss's rule. A plane 0.006 up or
    // down moves the area by 2.81.
    let (cut, moved) = (311.160_561_074_7, 2.81);
    let filled = area(&on_the_plane(&cap, (-plane.0, -plane.1))[0]);
    assert!(
        (filled - cut).abs() <= moved,
        "the cut is filled over {filled} mm², not {cut}"
    );
    let over = 112.556_105_667_2;
    assert!(
        (cap.volume() - over).abs() <= drawn_within(&body) * 320.0,
        "{} mm³ stand over the plane, not {over}",
        cap.volume()
    );
}

#[test]
fn a_cut_along_a_bore_is_filled_in_two_pieces() {
    let body = opened(&bored_bulging_box());
    let plane = (DVec3::Z, 5.0);
    let volume = (BULGING_BOX_VOLUME - 270.0 * PI) / 2.0;

    for (half, side) in
        (parted(&body, plane, "along the bore").iter()).zip([plane, (-plane.0, -plane.1)])
    {
        measures(half, side, (2.0 * 30.0 * 7.0, 148.0), (volume, 2200.0));
        let [filled, _] = on_the_plane(half, side);
        assert!(
            (filled.iter()).all(|corners| {
                let middle = corners.iter().sum::<DVec3>() / 3.0;
                (middle.y - 10.0).abs() > 3.0 - drawn_within(&body)
            }),
            "the bore is filled over"
        );
    }
}

#[test]
fn a_cut_across_a_bore_or_a_void_is_filled_round_the_hole() {
    let bored = opened(&bored_bulging_box());
    let plane = (DVec3::X, 15.0);
    let [left, _] = parted(&bored, plane, "across the bore");
    let across = 20.0 * 10.0 + 2.0 * 20.0 * 5.0 / 6.0 - 9.0 * PI;
    let volume = (BULGING_BOX_VOLUME - 270.0 * PI) / 2.0;
    measures(&left, plane, (across, 80.0), (volume, 2200.0));

    // The void stands from 14 to 24, 10 by 10.
    let hollow = opened(&domed_cube());
    let plane = (DVec3::Z, 20.0);
    let [under, _] = parted(&hollow, plane, "across the void");
    measures(
        &under,
        plane,
        (1600.0 - 100.0, 200.0),
        (1600.0 * 20.0 - 600.0, 8000.0),
    );
}

#[test]
fn cut_twice_each_cut_is_filled_and_faces_its_own_way() {
    let body = opened(&bulging_box());
    let (first, second) = ((DVec3::Z, 5.0), (DVec3::X, 15.0));
    let half = left_behind(&body, first, "the first cut");

    let [quarter, _] = parted(&half, second, "the second cut");

    let across = 20.0 * 5.0 + 20.0 * 5.0 / 6.0;
    measures(
        &quarter,
        second,
        (across, 50.0),
        (BULGING_BOX_VOLUME / 4.0, 1200.0),
    );
    measures(
        &quarter,
        first,
        (15.0 * 20.0, 70.0),
        (BULGING_BOX_VOLUME / 4.0, 1200.0),
    );
    let met = [
        (DVec3::new(7.0, 9.0, 60.0), first.0),
        (DVec3::new(60.0, 9.0, 2.0), second.0),
    ]
    .map(|(from, normal)| {
        let hit = quarter.ray_hit(from, -normal).expect("the cut is met");
        assert!(
            hit.normal.distance(normal) <= 1e-9,
            "the cut across {normal} faces {}",
            hit.normal
        );
        hit.face
    });
    assert_ne!(met[0], met[1], "the two cuts are met as one face");

    assert_eq!(
        area(&left_behind(&half, first, "cut again where it was").triangles()),
        area(&half.triangles()),
        "a cut made again where it was adds to it"
    );
    let nothing = left_behind(&half, (-first.0, -first.1), "what it was cut from");
    assert!(nothing.is_empty(), "a sheet is left of the cut");
}

#[test]
fn a_plane_that_misses_leaves_the_whole_body_or_nothing_of_it() {
    let body = opened(&bulging_box());
    let half = left_behind(&body, (DVec3::Y, 10.0), "the first cut");
    for (what, part) in [("the box", &body), ("its half", &half)] {
        for (normal, offset) in [(DVec3::Z, 50.0), (DVec3::new(0.6, 0.0, 0.8), 60.0)] {
            let whole = left_behind(part, (normal, offset), what);
            assert_eq!(whole.triangles(), part.triangles(), "{what}, kept whole");
            let nothing = left_behind(part, (-normal, -offset), what);
            assert!(nothing.is_empty(), "{what}: something is beyond {normal}");
        }
    }
}

#[test]
fn a_plane_through_a_corner_is_filled_on_both_sides() {
    let body = opened(&bulging_box());

    // Through two upright edges, which halves the box.
    let normal = DVec3::new(20.0, 30.0, 0.0).normalize();
    let plane = (normal, normal.x * 30.0);
    let [half, _] = parted(&body, plane, "corner to corner");
    let long = 1300.0_f64.sqrt();
    // Along that diagonal the bulge stands 20·u²(1 - u)² high.
    let across = long * (10.0 + 2.0 * 20.0 / 30.0);
    measures(
        &half,
        plane,
        (across, 100.0),
        (BULGING_BOX_VOLUME / 2.0, 2000.0),
    );

    // Through one corner and the middle of the box, which halves it too.
    let normal = DVec3::ONE.normalize();
    let plane = (normal, normal.x * 30.0);
    let [half, _] = parted(&body, plane, "through a corner at a slant");
    let kept = half.volume();
    assert!(
        (kept - BULGING_BOX_VOLUME / 2.0).abs() <= drawn_within(&body) * 2000.0,
        "{kept} mm³ are kept, not half the box"
    );
}

#[test]
fn a_plane_through_a_corner_that_takes_nothing_leaves_the_whole_body_or_nothing() {
    let body = opened(&bulging_box());
    let normal = DVec3::ONE.normalize();

    let whole = left_behind(&body, (-normal, 0.0), "all beyond the corner");
    let nothing = left_behind(&body, (normal, 0.0), "the corner alone");

    let (kept, all) = (area(&whole.triangles()), area(&body.triangles()));
    assert!((kept - all).abs() <= SUMMED * all, "{kept} mm² of {all}");
    assert_eq!(area(&nothing.triangles()), 0.0);
}

#[test]
fn a_plane_lying_in_an_end_leaves_the_whole_body_or_nothing_of_it() {
    let bulging = opened(&bulging_box());
    let flat_below = opened(&box_with_a_top(&the_bulge((30.0, 20.0).into(), 10.0, 5.0)));
    let half = left_behind(&bulging, (DVec3::Z, 5.0), "the first cut");
    for (what, part, normal, offset) in [
        ("the far end", &bulging, DVec3::X, 30.0),
        ("the near end", &bulging, DVec3::NEG_X, 0.0),
        ("the flat floor", &flat_below, DVec3::NEG_Z, 0.0),
        ("the end of a half", &half, DVec3::X, 30.0),
    ] {
        let whole = left_behind(part, (normal, offset), what);
        let (kept, all) = (area(&whole.triangles()), area(&part.triangles()));
        assert!(
            (kept - all).abs() <= SUMMED * all,
            "{what}: {kept} mm² are left of {all}"
        );
        let nothing = left_behind(part, (-normal, -offset), what);
        assert!(nothing.is_empty(), "{what}: the face is left, a sheet");
    }
}

#[test]
fn a_plane_lying_in_a_flat_face_with_matter_on_both_sides_covers_it_once() {
    let body = opened(&stepped_block());
    let plane = (DVec3::X, 15.0);
    let beyond = (DVec3::NEG_X, -15.0);

    let kept = left_behind(&body, plane, "the step's side");
    measures(&kept, plane, (200.0, 0.0), (3000.0, 0.1));
    let other = left_behind(&body, beyond, "the step's far side");
    measures(&other, beyond, (100.0, 0.0), (1500.0, 0.1));
}

#[test]
fn a_plane_through_the_rim_of_a_bulge_parts_the_bulge_from_the_box() {
    let body = opened(&box_with_a_top(&the_bulge((30.0, 20.0).into(), 10.0, 5.0)));
    let plane = (DVec3::Z, 10.0);

    // At its corners the bulge leaves its rim so slowly that it is drawn there
    // by triangles lying in the plane, which are no more than its tolerance off.
    let under = left_behind(&body, plane, "under the bulge's rim");
    measures(&under, plane, (600.0, 0.0), (6000.0, 0.1));
    let beyond = (-plane.0, -plane.1);
    let over = left_behind(&body, beyond, "over the bulge's rim");
    measures(&over, beyond, (600.0, 100.0), (1000.0 / 3.0, 620.0));
}

/// Forty planes at a slant through each solid, some through a corner of it.
#[test]
fn whatever_the_plane_the_two_sides_are_closed_and_make_up_the_body() {
    let mut random = Random::seeded(1469);
    for (what, text) in [
        ("the bulging box", bulging_box()),
        ("the bored box", bored_bulging_box()),
        ("the domed cube", domed_cube()),
        (
            "the rounded box",
            rounded_box(Unit::Millimetres, &the_round()),
        ),
        ("the stepped block", stepped_block()),
    ] {
        let body = opened(&text);
        let (low, high) = body.bounds().expect("it holds matter");
        let corners: Vec<DVec3> = (body.drawn_vertices().iter())
            .map(|each| each.point)
            .collect();
        for nth in 0..40 {
            let mut each = || random.between(-1.0, 1.0);
            let normal = DVec3::new(each(), each(), each()).normalize();
            let through = if nth % 4 == 0 {
                corners[nth % corners.len()]
            } else {
                (low + high) / 2.0 + (high - low) * DVec3::new(each(), each(), each()) * 0.4
            };
            let plane = (normal, through.dot(normal));
            parted(&body, plane, &format!("{what}, plane {nth}, {plane:?}"));
        }
    }
}

/// The face that fills the cut is met by a ray, so that nothing behind it is,
/// and answers to a number past the body's own: no drawing can be laid on it,
/// and nothing of it is measured.
#[test]
fn the_face_that_fills_a_cut_is_met_but_no_face_of_the_body() {
    let body = opened(&bulging_box());
    let half = left_behind(&body, (DVec3::Z, 5.0), "the cut");

    let hit = (half.ray_hit(DVec3::new(14.0, 9.0, 60.0), DVec3::NEG_Z)).expect("the cut is met");

    assert!(
        (hit.distance - 55.0).abs() <= 1e-9 && hit.normal.distance(DVec3::Z) <= 1e-9,
        "{hit:?}"
    );
    assert!(hit.face >= body.faces_end(), "{hit:?} is a face of the box");
    assert_eq!(half.faces_end(), body.faces_end());
    for face in body.faces_end()..=hit.face + 8 {
        assert!(
            !half.has_face(face) && !half.is_flat(face) && half.plane_of(face).is_none(),
            "{face} can be drawn on"
        );
        assert!(
            half.area_of(face).is_none()
                && half.perimeter_of(face).is_none()
                && half.parted_from(face).is_none(),
            "{face} is measured or named"
        );
    }
    assert!(half.pieces().is_empty());

    let top = (body.ray_hit(DVec3::new(14.0, 9.0, 60.0), DVec3::NEG_Z)).expect("the top is met");
    for face in (0..body.faces_end()).filter(|&face| body.has_face(face)) {
        let (shown, flat) = (face != top.face, body.is_flat(face));
        assert_eq!(half.has_face(face), shown, "face {face}");
        assert_eq!(half.is_flat(face), shown && flat, "face {face}");
        let on_the_cut = (half.triangles_of(face))
            .filter(|corners| corners.iter().all(|corner| (corner.z - 5.0).abs() <= 1e-9))
            .count();
        assert_eq!(on_the_cut, 0, "the cut is shown as face {face}");
    }
}

#[test]
fn the_face_that_fills_a_cut_is_lit_as_one_flat_face() {
    let body = opened(&bulging_box());
    let plane = (DVec3::new(1.0, 0.4, 0.3).normalize(), 17.0);
    let half = left_behind(&body, plane, "the cut");

    let lit: Vec<[DVec3; 3]> = (half.triangles_with_normals().into_iter())
        .filter(|(corners, _)| {
            (corners.iter()).all(|corner| (corner.dot(plane.0) - plane.1).abs() <= 1e-9)
        })
        .map(|(_, normals)| normals)
        .collect();

    assert!(!lit.is_empty(), "nothing is drawn on the cut");
    let turned = (lit.iter().flatten()).find(|normal| normal.distance(plane.0) > 1e-9);
    assert_eq!(turned, None, "the cut facing {} is lit otherwise", plane.0);
}
