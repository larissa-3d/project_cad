//! A body cut wrong is cut again finer (#786), and what decides whether the
//! finer cut is drawn, held on cuts built by hand from a few boxes: a box is
//! closed and clear of itself, a box with a triangle missing is open, and two
//! boxes laid across each other are closed and cross; and a curved body whose
//! first cut is right is handed back as that cut, held on the stock and the
//! block bored through.

use glam::DVec3;

use super::super::{Cut, FINER, WEIGHED, closed};
use super::{DRAWN, fixtures};
use crate::brep::crossing::whole::first_crossing;
use crate::brep::topology::FaceId;
use crate::soundness::tests::{cube, unit_cube};

type Triangle = [DVec3; 3];

fn cut(triangles: Vec<Triangle>) -> Cut {
    Cut {
        faces: triangles.iter().map(|_| FaceId(0)).collect(),
        triangles,
        uncut: Vec::new(),
        capped: false,
        tolerance: 1e-3,
    }
}

fn clean() -> Cut {
    cut(unit_cube())
}

fn crossed() -> Vec<Triangle> {
    let mut triangles = unit_cube();
    triangles.extend(cube(DVec3::splat(0.5), DVec3::splat(1.5)));
    triangles
}

fn crossed_cut() -> Cut {
    cut(crossed())
}

#[test]
fn a_finer_cut_with_a_face_left_uncut_does_not_stand_in_for_the_first() {
    let finer = Cut {
        uncut: vec![FaceId(3)],
        ..clean()
    };
    assert!(!finer.stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_left_open_does_not_stand_in_for_the_first() {
    let mut triangles = unit_cube();
    triangles.pop();
    assert!(!cut(triangles).stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_whose_triangles_cross_does_not_stand_in_for_the_first() {
    assert!(!crossed_cut().stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_capped_where_the_first_was_not_does_not_stand_in_for_it() {
    let finer = Cut {
        capped: true,
        ..clean()
    };
    assert!(!finer.stands_in_for(&crossed_cut()));
}

#[test]
fn a_finer_cut_capped_as_the_first_was_stands_in_for_it() {
    let finer = Cut {
        capped: true,
        ..clean()
    };
    let first = Cut {
        capped: true,
        ..crossed_cut()
    };
    assert!(finer.stands_in_for(&first));
}

#[test]
fn a_finer_cut_not_capped_stands_in_for_a_first_that_was() {
    let first = Cut {
        capped: true,
        ..crossed_cut()
    };
    assert!(clean().stands_in_for(&first));
}

#[test]
fn a_whole_closed_clear_cut_stands_in_for_the_first() {
    assert!(clean().stands_in_for(&crossed_cut()));
}

#[test]
fn a_cut_of_boxes_laid_across_each_other_is_closed_and_cross() {
    let triangles = crossed();
    assert!(closed(&triangles));
    assert!(first_crossing(&triangles).is_some());
}

#[test]
fn a_cut_with_every_face_cut_and_no_triangle_crossing_is_right() {
    assert!(clean().is_right());
}

#[test]
fn a_cut_with_a_face_left_uncut_is_not_right_though_its_triangles_stand_clear() {
    let uncut = Cut {
        uncut: vec![FaceId(3)],
        ..clean()
    };
    assert!(!uncut.is_right());
}

#[test]
fn a_cut_whose_triangles_cross_is_not_right() {
    assert!(!crossed_cut().is_right());
}

/// The boxes laid across each other, and as many triangles standing far
/// apart from them and from each other as it takes to reach `count`.
fn crossing_in(count: usize) -> Cut {
    let mut triangles = crossed();
    let strays = count - triangles.len();
    triangles.extend((0..strays).map(|at| {
        let corner = DVec3::new(3.0 * (at % 150) as f64, 10.0 + 3.0 * (at / 150) as f64, 0.0);
        [corner, corner + DVec3::X, corner + DVec3::Y]
    }));
    cut(triangles)
}

#[test]
fn a_cut_whose_triangles_cross_is_not_right_at_the_most_triangles_that_are_weighed() {
    let cut = crossing_in(WEIGHED);
    assert_eq!(cut.triangles.len(), WEIGHED);
    assert!(!cut.is_right());
}

#[test]
fn a_cut_whose_triangles_cross_is_taken_as_right_past_the_most_triangles_that_are_weighed() {
    let cut = crossing_in(WEIGHED + 1);
    assert_eq!(cut.triangles.len(), WEIGHED + 1);
    assert!(cut.is_right());
}

#[test]
fn a_cut_past_the_most_triangles_that_are_weighed_with_a_face_left_uncut_is_not_right() {
    let uncut = Cut {
        uncut: vec![FaceId(3)],
        ..crossing_in(WEIGHED + 1)
    };
    assert!(!uncut.is_right());
}

#[test]
fn a_curved_body_cut_right_the_first_time_is_drawn_as_that_cut_at_the_tolerance_asked() {
    for body in [fixtures::stock(), fixtures::block_with_a_hole()] {
        for tolerance in [DRAWN, 0.5] {
            let first = body.cut_at(tolerance);
            assert!(
                first.is_right(),
                "the first cut at {tolerance} is not right"
            );
            assert!(
                FINER
                    .into_iter()
                    .any(|share| body.cut_at(share * tolerance).stands_in_for(&first)),
                "no finer cut stands in for the first at {tolerance}",
            );
            let drawn = body.triangles_by_face(tolerance);
            assert_eq!(drawn.tolerance, tolerance);
            assert!(
                drawn.triangles == first.triangles && drawn.faces == first.faces,
                "the triangles drawn at {tolerance} are not the first cut's",
            );
        }
    }
}
