//! A circle touching a trait at the trait's end meets it at that end, and
//! every area it closes is kept.
//!
//! Closes #1075.
//! - A circle touching a trait at the trait's end meets it at that end, and
//!   every area it closes is kept: a rectangle's side from the corner a circle
//!   passes through, leaning out of the circle, square to it, or leaning in so
//!   little that any sliver between them is narrower than one place, leaves
//!   the rectangle less the lens, the lens and the disc less the lens —
//!   `a_side_touching_a_circle_at_its_end_keeps_the_three_areas_whatever_its_lean`;
//!   and so does the side split by a point a little below the corner, whether
//!   that point stands within one place of the circle —
//!   `a_side_split_within_one_place_of_the_circle_it_touches_at_its_end_keeps_the_three_areas`
//!   — or clear of it —
//!   `a_side_split_clear_of_the_circle_it_touches_at_its_end_keeps_the_three_areas`
//! - Seed 30002653 of #501's campaign, mode `shares` 0,80,0, holds — no test:
//!   not in this file; `what_random_sketches_found.rs` holds its five gestures

use cao_sketch::{Sketch, WorkPlane};
use glam::DVec2;

/// A rectangle from (0, 90) to (75, 270) whose top left corner stands `lean`
/// further left, and a circle of radius 170 passing through that corner,
/// level with it: the left side leans into the circle from the corner, out
/// of it when `lean` is negative. When `split`, a point is dropped on that
/// side so far below the corner, cutting the side in two there.
fn a_rectangle_and_a_circle_through_its_corner(lean: f64, split: Option<f64>) -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let top_left = DVec2::new(-lean, 270.0);
    let bottom_left = DVec2::new(0.0, 90.0);
    let mut corners = vec![
        bottom_left,
        DVec2::new(75.0, 90.0),
        DVec2::new(75.0, 270.0),
        top_left,
    ];
    if let Some(below) = split {
        corners.push(top_left.lerp(bottom_left, below / 180.0));
    }
    let corners: Vec<_> = corners.into_iter().map(|at| sketch.add_point(at)).collect();
    for side in 0..corners.len() {
        sketch.add_segment(corners[side], corners[(side + 1) % corners.len()]);
    }
    let centre = sketch.add_point(DVec2::new(170.0 - lean, 270.0));
    sketch.add_circle(centre, 170.0);
    sketch
}

/// What is wrong with the areas of the drawing, if anything: there should be
/// the rectangle less the lens, the lens and the disc less the lens, each
/// holding its own place.
fn three_areas_missed(lean: f64, split: Option<f64>) -> Option<String> {
    let places = [
        ("the rectangle less the lens", DVec2::new(10.0, 100.0)),
        ("the lens", DVec2::new(60.0, 250.0)),
        ("the disc less the lens", DVec2::new(250.0, 270.0)),
    ];
    let regions = a_rectangle_and_a_circle_through_its_corner(lean, split).regions();
    let found: Vec<f64> = regions.iter().map(|region| region.area()).collect();
    let holding: Vec<Vec<usize>> = places
        .iter()
        .map(|(_, at)| {
            (0..regions.len())
                .filter(|index| regions[*index].contains(*at))
                .collect()
        })
        .collect();
    let mut seen: Vec<usize> = holding.iter().flatten().copied().collect();
    seen.sort();
    seen.dedup();
    let kept = regions.len() == 3 && holding.iter().all(|held| held.len() == 1) && seen.len() == 3;
    (!kept).then(|| {
        let held: Vec<String> = places
            .iter()
            .zip(&holding)
            .map(|((name, _), held)| format!("{name} in {held:?}"))
            .collect();
        format!(
            "leaning {lean:e}, split {split:?} below the corner: {} areas {found:?}, {}",
            regions.len(),
            held.join(", ")
        )
    })
}

fn all_kept(cases: &[(f64, Option<f64>)]) {
    let missed: Vec<String> = cases
        .iter()
        .filter_map(|(lean, split)| three_areas_missed(*lean, *split))
        .collect();
    assert!(
        missed.is_empty(),
        "the rectangle less the lens, the lens and the disc less the lens, each in an area of \
         its own:\n{}",
        missed.join("\n")
    );
}

#[test]
fn a_side_touching_a_circle_at_its_end_keeps_the_three_areas_whatever_its_lean() {
    let leans = [
        -1e-3,
        -1e-5,
        -1e-7,
        0.0,
        1e-8,
        3e-8,
        1e-7,
        1e-6,
        6.663236632675762e-6,
        2.9e-5,
        1e-4,
        1e-3,
        3e-3,
        1e-2,
    ];
    all_kept(&leans.map(|lean| (lean, None)));
}

#[test]
fn a_side_split_within_one_place_of_the_circle_it_touches_at_its_end_keeps_the_three_areas() {
    let at_three_hundredths =
        [-1e-3, -1e-5, -1e-7, 0.0, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3].map(|lean| (lean, Some(0.03)));
    let at_five_hundredths = [1e-5, 1e-4, 1e-3].map(|lean| (lean, Some(0.05)));
    all_kept(&[at_three_hundredths.as_slice(), &at_five_hundredths].concat());
}

#[test]
fn a_side_split_clear_of_the_circle_it_touches_at_its_end_keeps_the_three_areas() {
    all_kept(&[
        (-1e-3, Some(0.1)),
        (0.0, Some(1.0)),
        (1e-3, Some(0.1)),
        (3e-3, Some(1.0)),
        (3e-3, Some(0.1)),
        (1e-2, Some(10.0)),
        (1e-2, Some(1.0)),
        (1e-2, Some(0.3)),
        (1e-2, Some(0.1)),
    ]);
}
