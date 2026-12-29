//! What the folds look up rather than scan for (#1335): the triangles whose box
//! meets one, the one across a side, and the sides of a triangle that lie on no
//! segment of the outline, each held against the scan of every triangle or
//! segment it stands for. The folds act on the first they are given, so the
//! order counts as much as the triangles.

use std::collections::BTreeSet;

use glam::{DVec2, DVec3};

use super::super::nearby::{Bounds, Nearby};
use super::super::sides::Sides;
use super::super::{At, Drawn};
use crate::brep::surface::{Plane, Surface};
use crate::brep::tessellation::outline::Outline;
use crate::brep::tessellation::sampling::Samples;
use crate::brep::tessellation::tests::fixtures;
use crate::brep::topology::{Body, FaceId};
use crate::soundness::Random;

/// A box on whole numbers, so that some only touch.
fn random_box(random: &mut Random) -> Bounds {
    let mut corner = |below: usize| DVec3::from_array([(); 3].map(|()| random.below(below) as f64));
    let low = corner(20);
    [low, low + corner(5)]
}

fn random_box_or_none(random: &mut Random) -> Option<Bounds> {
    (!random.chance(0.1)).then(|| random_box(random))
}

fn boxes_scanned(drawings: &[Vec<Option<Bounds>>], [low, high]: Bounds) -> Vec<At> {
    let mut found = Vec::new();
    for (drawing, boxes) in drawings.iter().enumerate() {
        for (triangle, bounds) in boxes.iter().enumerate() {
            let Some([from, to]) = *bounds else {
                continue;
            };
            if (0..3).all(|axis| low[axis] <= to[axis] && from[axis] <= high[axis]) {
                found.push((drawing, triangle));
            }
        }
    }
    found
}

#[test]
fn the_triangles_near_one_are_those_a_scan_of_every_box_finds_in_its_order_whatever_was_moved() {
    let mut random = Random::seeded(1335);
    let mut drawings: Vec<Vec<Option<Bounds>>> = [70, 0, 1, 130]
        .map(|count| {
            (0..count)
                .map(|_| random_box_or_none(&mut random))
                .collect()
        })
        .to_vec();
    let mut nearby = Nearby::of(drawings.clone().into_iter());
    let mut most = 0;
    for moved in 0..200 {
        for _ in 0..20 {
            let asked = random_box(&mut random);
            let expected = boxes_scanned(&drawings, asked);
            most = most.max(expected.len());
            assert_eq!(
                nearby.near(asked),
                expected,
                "near {asked:?}, {moved} triangles moved",
            );
        }
        let drawing = [0, 2, 3][random.below(3)];
        let triangle = random.below(drawings[drawing].len());
        let to = random_box_or_none(&mut random);
        drawings[drawing][triangle] = to;
        nearby.moved((drawing, triangle), to);
    }
    assert!(most > 5, "no box asked for has more than {most} near it");
}

/// Eight corners, the first two of them on one sample, as at a seam.
const SAMPLES: [usize; 8] = [4, 4, 0, 1, 2, 3, 5, 6];

fn three_corners(random: &mut Random, among: usize) -> [usize; 3] {
    let first = random.below(among);
    let second = (first + 1 + random.below(among - 1)) % among;
    loop {
        let third = random.below(among);
        if third != first && third != second {
            return [first, second, third];
        }
    }
}

/// The first triangle but for `triangle` with both ends of `side` for corners,
/// each corner read by `read`.
fn beyond_scanned(
    triangles: &[[usize; 3]],
    triangle: usize,
    side: [usize; 2],
    read: impl Fn(usize) -> usize,
) -> Option<usize> {
    (0..triangles.len()).find(|&each| {
        let corners = triangles[each].map(&read);
        each != triangle && side.iter().all(|&end| corners.contains(&read(end)))
    })
}

#[test]
fn the_triangle_across_a_side_is_the_one_a_scan_finds_by_corners_though_two_stand_on_one_sample() {
    let mut random = Random::seeded(1335);
    let mut outline = Outline::default();
    outline.samples = SAMPLES.to_vec();
    outline.points = vec![DVec2::ZERO; SAMPLES.len()];
    let mut drawn = Drawn {
        face: FaceId(0),
        outline,
        triangles: (0..12)
            .map(|_| three_corners(&mut random, SAMPLES.len()))
            .collect(),
        surface: Surface::Plane(Plane::through(DVec3::ZERO, DVec3::Z).0),
    };
    let mut sides = Sides::of(&drawn);
    let (mut none, mut told_apart) = (0, 0);
    for cut_again in 0..100 {
        for triangle in 0..drawn.triangles.len() {
            let [a, b, c] = drawn.triangles[triangle];
            for [one, other] in [[a, b], [b, c], [c, a]] {
                let side = [one.min(other), one.max(other)];
                let scanned = beyond_scanned(&drawn.triangles, triangle, side, |corner| corner);
                assert_eq!(
                    sides.beyond(triangle, side),
                    scanned,
                    "beyond {side:?} of {triangle}, {cut_again} cut the other way: {:?}",
                    drawn.triangles,
                );
                none += usize::from(scanned.is_none());
                let by_samples =
                    beyond_scanned(&drawn.triangles, triangle, side, |corner| SAMPLES[corner]);
                told_apart += usize::from(by_samples != scanned);
            }
        }
        let triangle = random.below(drawn.triangles.len());
        let now = three_corners(&mut random, SAMPLES.len());
        let was = std::mem::replace(&mut drawn.triangles[triangle], now);
        sides.replace(triangle, was, now);
    }
    assert!(none > 0, "every side has a triangle beyond it");
    assert!(
        told_apart > 0,
        "no side is told apart from another on the same samples",
    );
}

/// Every face of `body` cut as the drawing cuts it at `tolerance`.
fn cut_faces(body: &Body, tolerance: f64) -> Vec<Drawn> {
    let mut samples = Samples::of(body, tolerance);
    body.face_ids()
        .map(|face| {
            let (outline, triangles) = Outline::cut_of(body, &mut samples, face, tolerance)
                .expect("a face of the stock is cut");
            Drawn {
                face,
                outline,
                triangles,
                surface: body.surface(body.face(face).surface).clone(),
            }
        })
        .collect()
}

/// The sides of `triangle`, by their two corners, that no segment of `outline`
/// runs between, either way, in the order of the triangle.
fn inner_scanned(outline: &Outline, triangle: [usize; 3]) -> Vec<[usize; 2]> {
    let lower_first = |[one, other]: [usize; 2]| [one.min(other), one.max(other)];
    let [a, b, c] = triangle;
    [[a, b], [b, c], [c, a]]
        .map(lower_first)
        .into_iter()
        .filter(|side| !(outline.segments.iter()).any(|segment| lower_first(*segment) == *side))
        .collect()
}

#[test]
fn the_inner_sides_of_a_triangle_of_a_cut_face_are_those_a_scan_of_its_outline_leaves_in_the_triangle_s_order_whatever_was_replaced()
 {
    let body = fixtures::stock_with_a_hole_at(DVec3::new(5.0, 3.0, 0.0));
    let mut random = Random::seeded(1335);
    let (mut on_the_outline, mut inside, mut on_a_seam) = (0, 0, 0);
    for mut drawn in cut_faces(&body, 0.1) {
        let cut = drawn.triangles.clone();
        let corners = drawn.outline.samples.len();
        let mut sides = Sides::of(&drawn);
        for replaced in 0..=cut.len() {
            for triangle in &drawn.triangles {
                let scanned = inner_scanned(&drawn.outline, *triangle);
                assert_eq!(
                    sides.inner(*triangle),
                    scanned,
                    "the inner sides of {triangle:?}, {replaced} triangles replaced",
                );
                on_the_outline += 3 - scanned.len();
                inside += scanned.len();
            }
            let triangle = random.below(cut.len());
            let [a, b, c] = cut[random.below(cut.len())];
            let now = if random.chance(0.5) {
                [b, c, a]
            } else {
                three_corners(&mut random, corners)
            };
            let was = std::mem::replace(&mut drawn.triangles[triangle], now);
            sides.replace(triangle, was, now);
        }
        let mut seen = BTreeSet::new();
        on_a_seam += drawn
            .outline
            .samples
            .iter()
            .filter(|sample| !seen.insert(**sample))
            .count();
    }
    assert!(on_the_outline > 0, "no triangle has a side on the outline");
    assert!(inside > 0, "no triangle has a side inside the face");
    assert!(on_a_seam > 0, "no sample of an outline is two corners");
}
