//! A circle touching a trait at the trait's end meets it at that end, and
//! every area it closes is kept.
//!
//! Closes #1075.
//! - A circle touching a trait at the trait's end meets it at that end, and
//!   every area it closes is kept: a rectangle's side leaning into a circle
//!   from the corner the circle passes through, so little that it comes out
//!   again within one place of that corner, leaves the rectangle less the
//!   lens, the lens and the disc less the lens —
//!   `a_side_leaning_into_a_circle_from_the_corner_it_passes_through_keeps_the_three_areas`
//! - Seed 30002653 of #501's campaign, mode `shares` 0,80,0, holds — no test:
//!   not in this file; `what_random_sketches_found.rs` holds its five gestures

use cao_sketch::{Sketch, WorkPlane};
use glam::DVec2;

/// A rectangle from (0, 90) to (75, 270) whose top left corner stands `lean`
/// further left, and a circle of radius 170 passing through that corner,
/// level with it: the left side leans into the circle from the corner.
fn a_rectangle_and_a_circle_through_its_corner(lean: f64) -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let corners = [
        DVec2::new(0.0, 90.0),
        DVec2::new(75.0, 90.0),
        DVec2::new(75.0, 270.0),
        DVec2::new(-lean, 270.0),
    ]
    .map(|at| sketch.add_point(at));
    for side in 0..4 {
        sketch.add_segment(corners[side], corners[(side + 1) % 4]);
    }
    let centre = sketch.add_point(DVec2::new(170.0 - lean, 270.0));
    sketch.add_circle(centre, 170.0);
    sketch
}

#[test]
fn a_side_leaning_into_a_circle_from_the_corner_it_passes_through_keeps_the_three_areas() {
    let places = [
        ("the rectangle less the lens", DVec2::new(10.0, 100.0)),
        ("the lens", DVec2::new(60.0, 250.0)),
        ("the disc less the lens", DVec2::new(250.0, 270.0)),
    ];
    for lean in [1e-8, 3e-8, 1e-7, 1e-6, 6.663236632675762e-6] {
        let regions = a_rectangle_and_a_circle_through_its_corner(lean).regions();
        let found: Vec<f64> = regions.iter().map(|region| region.area()).collect();
        assert_eq!(
            regions.len(),
            3,
            "leaning {lean:e}, the rectangle less the lens, the lens and the disc less the lens, \
             got {found:?}",
        );
        let mut seen = Vec::new();
        for (name, at) in places {
            let holding: Vec<usize> = (0..regions.len())
                .filter(|index| regions[*index].contains(at))
                .collect();
            assert_eq!(
                holding.len(),
                1,
                "leaning {lean:e}, {name} at {at} lies in one area, got {holding:?} of {found:?}",
            );
            seen.push(holding[0]);
        }
        seen.sort();
        seen.dedup();
        assert_eq!(
            seen.len(),
            3,
            "leaning {lean:e}, each of the three lies in an area of its own, got {seen:?}",
        );
    }
}
