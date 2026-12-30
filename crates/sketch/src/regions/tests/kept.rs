//! The areas and the crossings of a drawing, walked once and kept until it
//! changes.
//!
//! Closes #1458.
//! - ten readings of an unchanged drawing cause one walk —
//!   `ten_readings_of_one_drawing_walk_its_areas_once`,
//!   `ten_readings_of_one_drawing_walk_its_crossings_once`; ten frames of the
//!   application, in `crates/app/tests/a_sketch_at_rest_is_not_walked_again.rs`
//! - each change that alters the areas or the crossings causes one, and what is
//!   read afterwards is what a fresh walk gives —
//!   `each_change_walks_the_drawing_once_more`,
//!   `what_is_read_after_each_change_is_what_a_fresh_walk_gives`,
//!   `a_drawing_and_the_same_one_changed_read_in_turn_are_told_apart`,
//!   `a_copy_and_the_drawing_it_was_taken_from_are_told_apart`; through the
//!   operations of a part, in
//!   `crates/part/tests/what_is_read_of_a_sketch_is_never_stale.rs`
//!
//! Each change below is of one field the walk reads. The print the settled
//! points are kept against, `print_of_what_is_read`, leaves out these, which it
//! has no use for: whether a trait, a circle, an arc or an ellipse is
//! construction, the stretch left of an ellipse, and all of a corner cut — its
//! corner, its sides, its shape, its construction, its being erased.
//!
//! The fresh walk is that of the same drawing made and changed on a thread of
//! its own, read there for the first time: nothing kept by a sketch or by the
//! thread reaches it. And each change is checked to alter what is read, which a
//! walk kept too long would not show.

use super::*;
use crate::arc::ArcId;
use crate::chamfer::Chamfer;
use crate::circle::CircleId;
use crate::corner_cut::{CornerCutId, CutShape};
use crate::element::Element;
use crate::ellipse::EllipseId;
use crate::sketch::SegmentId;
use crate::walks::{self, Walks};

const TEN: usize = 10;

fn points(sketch: &mut Sketch, places: &[[f64; 2]]) -> Vec<PointId> {
    (places.iter())
        .map(|place| sketch.add_point(DVec2::from(*place)))
        .collect()
}

/// A rectangle, `Segment` 0 to 3, a disc half out of its right side, half a
/// disc closed by a trait of its own, `Segment` 4, an ellipse over the top side
/// and a trait of its own across it all, `Segment` 7, with a point standing
/// where that trait crosses the left side.
fn drawing() -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    rectangle(&mut sketch, DVec2::new(10.0, 10.0), DVec2::new(50.0, 40.0));
    let middle = sketch.add_point(DVec2::new(50.0, 25.0));
    sketch.add_circle(middle, 6.0);
    let half = points(&mut sketch, &[[80.0, 20.0], [90.0, 20.0], [70.0, 20.0]]);
    sketch.add_arc(half[0], half[1], half[2]);
    sketch.add_segment(half[2], half[1]);
    let oval = points(
        &mut sketch,
        &[
            [30.0, 40.0],
            [22.0, 40.0],
            [38.0, 40.0],
            [30.0, 35.0],
            [30.0, 45.0],
        ],
    );
    sketch.add_ellipse(oval[0], [oval[1], oval[2]], [oval[3], oval[4]]);
    let across = points(&mut sketch, &[[0.0, 18.0], [60.0, 18.0], [10.0, 18.0]]);
    sketch.add_segment(across[0], across[1]);
    sketch
}

/// The same, the first corner of the rectangle cut by a chamfer of two lengths.
fn cut_drawing() -> Sketch {
    let mut sketch = drawing();
    let shape = CutShape::Chamfer(Chamfer::Sided {
        first: 3.0,
        second: 6.0,
    });
    sketch
        .cut_corner(SegmentId(0), SegmentId(1), shape, false, 0)
        .expect("the corner is there");
    sketch
}

struct Change {
    what: &'static str,
    from: fn() -> Sketch,
    make: fn(&mut Sketch),
}

const fn change(what: &'static str, from: fn() -> Sketch, make: fn(&mut Sketch)) -> Change {
    Change { what, from, make }
}

const CUT: CornerCutId = CornerCutId(0);

/// One change for each field the walk reads.
const CHANGES: &[Change] = &[
    change("a point moved", drawing, |it| {
        it.move_point(PointId(3), DVec2::new(55.0, 42.0));
    }),
    change("a point erased where two traits cross", drawing, |it| {
        it.erase(Element::Point(PointId(16)));
    }),
    change("a trait added", drawing, |it| {
        it.add_segment(PointId(1), PointId(3));
    }),
    change("a trait erased", drawing, |it| {
        it.erase(Element::Segment(SegmentId(7)));
    }),
    change("a trait made construction", drawing, |it| {
        it.segments[7].construction = true;
    }),
    change("a trait ending at another point", drawing, |it| {
        it.segments[7].end = PointId(3);
    }),
    change("a circle added", drawing, |it| {
        it.add_circle(PointId(1), 4.0);
    }),
    change("a circle erased", drawing, |it| {
        it.erase(Element::Circle(CircleId(0)));
    }),
    change("a circle made construction", drawing, |it| {
        it.circles[0].construction = true;
    }),
    change("a radius", drawing, |it| {
        it.circles[0].radius = 7.0;
    }),
    change("a circle about another point", drawing, |it| {
        it.circles[0].center = PointId(2);
    }),
    change("an arc added", drawing, |it| {
        it.add_arc(PointId(6), PointId(8), PointId(7));
    }),
    change("an arc erased", drawing, |it| {
        it.erase(Element::Arc(ArcId(0)));
    }),
    change("an arc made construction", drawing, |it| {
        it.arcs[0].construction = true;
    }),
    change("an arc run the other way", drawing, |it| {
        let arc = &mut it.arcs[0];
        (arc.start, arc.end) = (arc.end, arc.start);
    }),
    change("an ellipse added", drawing, |it| {
        let ends = points(
            it,
            &[[84.0, 20.0], [76.0, 20.0], [80.0, 18.0], [80.0, 22.0]],
        );
        it.add_ellipse(PointId(6), [ends[0], ends[1]], [ends[2], ends[3]]);
    }),
    change("an ellipse erased", drawing, |it| {
        it.erase(Element::Ellipse(EllipseId(0)));
    }),
    change("an ellipse made construction", drawing, |it| {
        it.ellipses[0].construction = true;
    }),
    change("an axis of an ellipse", drawing, |it| {
        it.move_point(PointId(12), DVec2::new(30.0, 33.0));
        it.move_point(PointId(13), DVec2::new(30.0, 47.0));
    }),
    change("a stretch of an ellipse", drawing, |it| {
        it.draw_the_stretch(EllipseId(0), PointId(10), PointId(11));
    }),
    change("a corner cut", drawing, |it| {
        it.cut_corner(
            SegmentId(1),
            SegmentId(2),
            CutShape::Fillet { radius: 4.0 },
            false,
            0,
        )
        .expect("the corner is there");
    }),
    change("a cut taken off", cut_drawing, |it| {
        it.take_cut_off(CUT);
    }),
    change("a cut of another size", cut_drawing, |it| {
        let shape = CutShape::Chamfer(Chamfer::Sided {
            first: 3.0,
            second: 7.0,
        });
        it.reshape_cuts(CUT, shape);
    }),
    change("a cut of another shape", cut_drawing, |it| {
        it.reshape_cuts(CUT, CutShape::Fillet { radius: 3.0 });
    }),
    change("a cut measured from its other side", cut_drawing, |it| {
        it.swap_cut_sides(CUT);
    }),
    change("a cut made construction", cut_drawing, |it| {
        it.set_cut_construction(CUT, true);
    }),
    change("a cut at another corner", cut_drawing, |it| {
        it.corner_cuts[0].corner = PointId(3);
        it.corner_cuts[0].sides = [SegmentId(1).into(), SegmentId(2).into()];
    }),
];

/// All that is read of a drawing, to the last bit.
fn read(sketch: &Sketch) -> String {
    format!("{:?}\n{:?}", sketch.regions(), sketch.crossings())
}

/// What a drawing gives read for the first time, on a thread of its own.
fn fresh(make: impl FnOnce() -> Sketch + Send + 'static) -> String {
    std::thread::spawn(move || read(&make()))
        .join()
        .expect("the drawing is read")
}

fn walked(work: impl FnOnce()) -> Walks {
    let before = walks::so_far();
    work();
    let after = walks::so_far();
    Walks {
        curves_cut: after.curves_cut - before.curves_cut,
        areas_nested: after.areas_nested - before.areas_nested,
    }
}

#[test]
fn ten_readings_of_one_drawing_walk_its_areas_once() {
    let sketch = cut_drawing();
    let first = sketch.regions().len();
    assert!(first > 3, "{first} areas");
    let again = walked(|| {
        for _ in 1..TEN {
            assert_eq!(sketch.regions().len(), first);
        }
    });
    assert_eq!(again, Walks::default(), "nine readings more");
}

#[test]
fn ten_readings_of_one_drawing_walk_its_crossings_once() {
    let sketch = cut_drawing();
    let first = sketch.crossings();
    assert!(first.len() > 3, "{} crossings", first.len());
    let again = walked(|| {
        for _ in 1..TEN {
            assert_eq!(sketch.crossings(), first);
        }
    });
    assert_eq!(again, Walks::default(), "nine readings more");
}

/// Once more for the areas, and once at most for the crossings, which may be
/// had from the same cutting; the areas and the crossings read by turns.
#[test]
fn each_change_walks_the_drawing_once_more() {
    let mut complaints = Vec::new();
    for change in CHANGES {
        let mut sketch = (change.from)();
        read(&sketch);
        (change.make)(&mut sketch);
        let again = walked(|| {
            for _ in 0..TEN {
                read(&sketch);
            }
        });
        if again.areas_nested != 1 || !(1..=2).contains(&again.curves_cut) {
            complaints.push(format!("{}: {again:?}", change.what));
        }
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

#[test]
fn what_is_read_after_each_change_is_what_a_fresh_walk_gives() {
    for Change { what, from, make } in CHANGES {
        let mut sketch = from();
        let before = read(&sketch);
        make(&mut sketch);
        let after = read(&sketch);
        assert_ne!(after, before, "{what} alters what is read");
        let expected = fresh(move || {
            let mut sketch = from();
            make(&mut sketch);
            sketch
        });
        assert_eq!(after, expected, "{what}");
    }
}

#[test]
fn a_drawing_and_the_same_one_changed_read_in_turn_are_told_apart() {
    for Change { what, from, make } in CHANGES {
        let first = from();
        let mut second = from();
        make(&mut second);
        let expected = [fresh(from), {
            fresh(move || {
                let mut sketch = from();
                make(&mut sketch);
                sketch
            })
        }];
        for turn in 0..3 {
            assert_eq!(read(&first), expected[0], "{what}, turn {turn}");
            assert_eq!(read(&second), expected[1], "{what}, turn {turn}");
        }
    }
}

#[test]
fn a_copy_and_the_drawing_it_was_taken_from_are_told_apart() {
    for Change { what, from, make } in CHANGES {
        for the_copy_changes in [true, false] {
            let mut original = from();
            let before = read(&original);
            let mut copy = original.clone();
            assert_eq!(read(&copy), before, "{what}: a copy reads as its original");
            let (changed, left) = match the_copy_changes {
                true => (&mut copy, &original),
                false => (&mut original, &copy),
            };
            make(changed);
            let after = read(changed);
            assert_ne!(after, before, "{what}: the side changed");
            assert_eq!(read(left), before, "{what}: the side left alone");
            assert_eq!(read(changed), after, "{what}: the side changed, again");
        }
    }
}
