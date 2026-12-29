//! What sketch · settling/nearest.rs is held to.
//!
//! Closes #455.
//! - a trait alone given a new length keeps the end nearest the origin —
//!   `a_trait_alone_keeps_the_end_nearest_the_origin`
//! - a distance typed between two free points keeps the one nearest the origin
//!   — `a_distance_between_two_free_points_keeps_the_one_nearest_the_origin`
//! - four traits made square, only their width typed, keep the side nearest
//!   the origin and their height when the width changes —
//!   `a_square_of_four_traits_keeps_its_near_side_and_its_height`
//! - two points as near the origin as each other: the one drawn first stays —
//!   `of_two_points_as_near_the_origin_the_one_drawn_first_stays`
//!
//! The review of the first version found three ways it went wrong, held here:
//! a point held on the trait slid along it, where #446 keeps its place —
//! `a_point_held_on_the_trait_keeps_its_place_along_it`; a distance between
//! two shapes stretched the near one —
//! `a_distance_between_two_shapes_carries_the_far_one_and_leaves_the_near_one`;
//! and an arc hanging off the far end swelled rather than going with it —
//! `an_arc_hanging_off_the_far_end_goes_with_it`.
//!
//! #530 found a side already typed stretched with the one beside it, and
//! brought back by moving a corner nobody typed —
//! `a_side_already_typed_is_not_stretched_by_the_side_typed_beside_it`. Its
//! criteria are held in `crates/part/tests/a_corner_held_on_an_axis_stays_on_it.rs`.
//!
//! #1434 found a distance from a point to a trait with no far point to put
//! where the value says, and so refused beside an arc held tangent —
//! `a_distance_from_a_point_to_a_trait_lands_beside_an_arc_held_tangent`. What
//! such a value moved before, and must go on moving, is held by
//! `a_distance_to_a_trait_keeps_whichever_of_the_two_is_nearest`,
//! `a_distance_to_a_trait_moves_whichever_of_the_two_is_free`,
//! `a_point_stays_on_its_side_of_the_trait_its_distance_is_typed_to`,
//! `a_point_on_the_trait_is_given_a_distance_to_it` and
//! `a_point_held_on_one_trait_slides_along_it_to_its_distance_from_another`.
//! The review of its first cure found a trait hung on what stays swung by one
//! end, and so by which way it was drawn —
//! `a_trait_hung_on_what_stays_is_not_swung_by_one_end`,
//! `a_distance_to_a_trait_lands_the_same_whichever_way_the_trait_is_drawn` —
//! and a trait with one end fixed keeps it —
//! `a_distance_to_a_trait_with_one_end_fixed_leaves_that_end`. The second found
//! the near side sent off where a step between the two is typed —
//! `a_width_to_the_near_side_moves_the_far_one_past_a_step_already_typed`.
//! Its criteria are held in
//! `crates/part/tests/the_width_of_a_slot_set_from_a_point_to_a_trait_is_changed.rs`.

use glam::DVec2;

use crate::constraints::{Constraint, DimensionTarget, SketchAxis};
use crate::laid_from::LaidFrom;
use crate::plane::WorkPlane;
use crate::sketch::{Element, LengthOutcome, PointId, SegmentId, Sketch};

const SCALE: f64 = 1.0;

/// A micrometre: the solver stops at a thousandth of a percent of the
/// drawing's size, far inside that.
const SETTLED: f64 = 1e-3;

fn type_value(sketch: &mut Sketch, target: DimensionTarget, value: f64) {
    sketch.set_dimension(target, value, false);
    assert_eq!(
        sketch.land_value(target, SCALE),
        LengthOutcome::Exact,
        "the value was to land",
    );
}

fn assert_at(sketch: &Sketch, point: PointId, expected: DVec2, what: &str) {
    let at = sketch.point(point);
    assert!(
        at.distance(expected) < SETTLED,
        "{what} was to be at {expected}, it is at {at}",
    );
}

fn a_rectangle(sketch: &mut Sketch, corner: DVec2) -> ([PointId; 4], Vec<SegmentId>) {
    let corners = [
        corner,
        corner + DVec2::new(100.0, 0.0),
        corner + DVec2::new(100.0, 50.0),
        corner + DVec2::new(0.0, 50.0),
    ]
    .map(|corner| sketch.add_point(corner));
    let sides: Vec<SegmentId> = (0..4)
        .map(|index| sketch.add_segment(corners[index], corners[(index + 1) % 4]))
        .collect();
    for pair in 0..4 {
        sketch.add_constraint(Constraint::Perpendicular {
            first: sides[pair],
            second: sides[(pair + 1) % 4],
        });
    }
    (corners, sides)
}

fn a_trait(sketch: &mut Sketch, from: DVec2, to: DVec2) -> (PointId, PointId, SegmentId) {
    let start = sketch.add_point(from);
    let end = sketch.add_point(to);
    (start, end, sketch.add_segment(start, end))
}

#[test]
fn a_trait_alone_keeps_the_end_nearest_the_origin() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (far, near, segment) = a_trait(
        &mut sketch,
        DVec2::new(150.0, 100.0),
        DVec2::new(100.0, 100.0),
    );
    sketch.set_dimension(DimensionTarget::Length(segment), 50.0, false);

    type_value(&mut sketch, DimensionTarget::Length(segment), 80.0);

    assert_at(&sketch, near, DVec2::new(100.0, 100.0), "the near end");
    assert_at(&sketch, far, DVec2::new(180.0, 100.0), "the far end");
}

#[test]
fn a_distance_between_two_free_points_keeps_the_one_nearest_the_origin() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let far = sketch.add_point(DVec2::new(100.0, 40.0));
    let near = sketch.add_point(DVec2::new(30.0, 40.0));
    let target = DimensionTarget::Distance {
        from: far,
        to: near,
    };
    sketch.set_dimension(target, 70.0, false);

    type_value(&mut sketch, target, 100.0);

    assert_at(&sketch, near, DVec2::new(30.0, 40.0), "the near point");
    assert_at(&sketch, far, DVec2::new(130.0, 40.0), "the far point");
}

#[test]
fn a_square_of_four_traits_keeps_its_near_side_and_its_height() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (corners, sides) = a_rectangle(&mut sketch, DVec2::new(100.0, 100.0));
    sketch.set_dimension(DimensionTarget::Length(sides[0]), 100.0, false);
    assert_eq!(sketch.resolve(SCALE), LengthOutcome::Exact);

    type_value(&mut sketch, DimensionTarget::Length(sides[0]), 150.0);

    assert_at(
        &sketch,
        corners[0],
        DVec2::new(100.0, 100.0),
        "the bottom left corner",
    );
    assert_at(
        &sketch,
        corners[3],
        DVec2::new(100.0, 150.0),
        "the top left corner",
    );
    assert_at(
        &sketch,
        corners[1],
        DVec2::new(250.0, 100.0),
        "the bottom right corner",
    );
    assert_at(
        &sketch,
        corners[2],
        DVec2::new(250.0, 150.0),
        "the top right corner",
    );
}

#[test]
fn of_two_points_as_near_the_origin_the_one_drawn_first_stays() {
    for (first, second) in [
        (DVec2::new(-50.0, 100.0), DVec2::new(50.0, 100.0)),
        (DVec2::new(50.0, 100.0), DVec2::new(-50.0, 100.0)),
    ] {
        let mut sketch = Sketch::new(WorkPlane::XY);
        let (drawn_first, drawn_second, segment) = a_trait(&mut sketch, first, second);
        sketch.set_dimension(DimensionTarget::Length(segment), 100.0, false);

        type_value(&mut sketch, DimensionTarget::Length(segment), 200.0);

        assert_at(&sketch, drawn_first, first, "the point drawn first");
        assert_at(
            &sketch,
            drawn_second,
            first + (second - first) * 2.0,
            "the point drawn second",
        );
    }
}

#[test]
fn a_point_held_on_the_trait_keeps_its_place_along_it() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (_, _, segment) = a_trait(
        &mut sketch,
        DVec2::new(100.0, 100.0),
        DVec2::new(200.0, 100.0),
    );
    let held = sketch.add_point(DVec2::new(150.0, 100.0));
    sketch.add_constraint(Constraint::OnSegment {
        point: held,
        segment,
        from: LaidFrom::Nowhere,
    });
    sketch.set_dimension(DimensionTarget::Length(segment), 100.0, false);

    type_value(&mut sketch, DimensionTarget::Length(segment), 200.0);

    assert_at(
        &sketch,
        held,
        DVec2::new(200.0, 100.0),
        "the point held halfway",
    );
}

#[test]
fn a_distance_between_two_shapes_carries_the_far_one_and_leaves_the_near_one() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (near, _) = a_rectangle(&mut sketch, DVec2::new(100.0, 100.0));
    let (far, _) = a_rectangle(&mut sketch, DVec2::new(300.0, 100.0));
    let target = DimensionTarget::Distance {
        from: near[0],
        to: far[0],
    };
    sketch.set_dimension(target, 200.0, false);
    assert_eq!(sketch.resolve(SCALE), LengthOutcome::Exact);

    type_value(&mut sketch, target, 250.0);

    for (index, corner) in near.into_iter().enumerate() {
        let drawn = DVec2::new(100.0, 100.0)
            + [
                DVec2::ZERO,
                DVec2::new(100.0, 0.0),
                DVec2::new(100.0, 50.0),
                DVec2::new(0.0, 50.0),
            ][index];
        assert_at(&sketch, corner, drawn, "a corner of the near shape");
        assert_at(
            &sketch,
            far[index],
            drawn + DVec2::new(250.0, 0.0),
            "a corner of the far shape",
        );
    }
}

#[test]
fn an_arc_hanging_off_the_far_end_goes_with_it() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (_, end, segment) = a_trait(
        &mut sketch,
        DVec2::new(100.0, 100.0),
        DVec2::new(200.0, 100.0),
    );
    let centre = sketch.add_point(DVec2::new(200.0, 150.0));
    let other = sketch.add_point(DVec2::new(250.0, 150.0));
    let arc = sketch.add_arc(centre, end, other);
    sketch.set_dimension(DimensionTarget::Length(segment), 100.0, false);

    type_value(&mut sketch, DimensionTarget::Length(segment), 150.0);

    assert_at(&sketch, end, DVec2::new(250.0, 100.0), "the far end");
    assert_at(
        &sketch,
        centre,
        DVec2::new(250.0, 150.0),
        "the arc's centre",
    );
    assert!(
        (sketch.arc_radius(arc) - 50.0).abs() < SETTLED,
        "the arc was to keep its radius of 50, it is {}",
        sketch.arc_radius(arc),
    );
}

/// Four free traits through `corners`, nothing square: the corners as drawn,
/// and the sides from the first corner to the second onwards.
fn four_free_traits(sketch: &mut Sketch, corners: [DVec2; 4]) -> ([PointId; 4], Vec<SegmentId>) {
    let corners = corners.map(|corner| sketch.add_point(corner));
    let sides = (0..4)
        .map(|index| sketch.add_segment(corners[index], corners[(index + 1) % 4]))
        .collect();
    (corners, sides)
}

#[test]
fn a_side_already_typed_is_not_stretched_by_the_side_typed_beside_it() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (corners, sides) = four_free_traits(
        &mut sketch,
        [
            DVec2::new(0.0, 30.0),
            DVec2::new(100.0, 30.0),
            DVec2::new(100.0, 80.0),
            DVec2::new(0.0, 80.0),
        ],
    );
    sketch.set_dimension(DimensionTarget::Length(sides[3]), 50.0, false);
    sketch.set_dimension(DimensionTarget::Length(sides[1]), 50.0, false);
    assert_eq!(sketch.resolve(SCALE), LengthOutcome::Exact);

    type_value(&mut sketch, DimensionTarget::Length(sides[1]), 80.0);

    assert_at(
        &sketch,
        corners[0],
        DVec2::new(0.0, 30.0),
        "the bottom left corner",
    );
    assert_at(
        &sketch,
        corners[3],
        DVec2::new(0.0, 80.0),
        "the top left corner",
    );
    assert_at(
        &sketch,
        corners[1],
        DVec2::new(100.0, 30.0),
        "the bottom right corner",
    );
    assert_at(
        &sketch,
        corners[2],
        DVec2::new(100.0, 110.0),
        "the top right corner",
    );
}

#[test]
fn a_distance_from_a_point_to_a_trait_lands_beside_an_arc_held_tangent() {
    let mut refused = Vec::new();
    for value in [8.1, 7.9, 7.0, 9.0, 5.0, 12.0] {
        for from_the_arc in [true, false] {
            let mut sketch = Sketch::new(WorkPlane::XY);
            let (_, joined, near) =
                a_trait(&mut sketch, DVec2::new(-6.0, -4.0), DVec2::new(6.0, -4.0));
            let (start, end, far) =
                a_trait(&mut sketch, DVec2::new(6.0, 4.0), DVec2::new(-6.0, 4.0));
            let centre = sketch.add_point(DVec2::new(6.0, 0.0));
            let arc = sketch.add_arc(centre, joined, start);
            sketch.add_constraint(Constraint::ArcTangent {
                arc,
                segment: far,
                at: None,
                from: LaidFrom::Nowhere,
            });
            sketch.set_dimension(DimensionTarget::Length(near), 12.0, false);
            let point = if from_the_arc { start } else { end };
            let target = DimensionTarget::PointToSegment {
                point,
                segment: near,
            };
            sketch.set_dimension(target, 8.0, false);
            assert_eq!(sketch.resolve(SCALE), LengthOutcome::Exact);

            sketch.set_dimension(target, value, false);
            let landed = sketch.land_value(target, SCALE);

            let width = sketch.point_to_segment(point, near).expect("a width");
            if landed != LengthOutcome::Exact || (width - value).abs() > SETTLED {
                refused.push(format!(
                    "{value} from the arc's end: {from_the_arc}, {landed:?} at {width}"
                ));
            }
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

/// A trait from (10, 10) to (50, 10) and a point `off` from its start, with
/// the distance between them as drawn: the ends, the trait, the point.
fn a_point_off_a_trait(
    sketch: &mut Sketch,
    corner: DVec2,
    off: DVec2,
) -> ([PointId; 2], SegmentId, PointId) {
    let (start, end, segment) = a_trait(sketch, corner, corner + DVec2::new(40.0, 0.0));
    let point = sketch.add_point(corner + off);
    let target = DimensionTarget::PointToSegment { point, segment };
    sketch.set_dimension(target, off.y.abs(), false);
    ([start, end], segment, point)
}

#[test]
fn a_distance_to_a_trait_keeps_whichever_of_the_two_is_nearest() {
    for value in [30.0, 10.0] {
        let corner = DVec2::new(10.0, 10.0);
        let mut sketch = Sketch::new(WorkPlane::XY);
        let ([start, end], segment, point) =
            a_point_off_a_trait(&mut sketch, corner, DVec2::new(20.0, 20.0));
        let target = DimensionTarget::PointToSegment { point, segment };
        type_value(&mut sketch, target, value);
        assert_at(&sketch, start, corner, "the near trait's start");
        assert_at(
            &sketch,
            end,
            corner + DVec2::new(40.0, 0.0),
            "the near trait's end",
        );

        let corner = DVec2::new(10.0, 40.0);
        let mut sketch = Sketch::new(WorkPlane::XY);
        let (_, segment, point) = a_point_off_a_trait(&mut sketch, corner, DVec2::new(10.0, -20.0));
        let target = DimensionTarget::PointToSegment { point, segment };
        type_value(&mut sketch, target, value);
        assert_at(&sketch, point, DVec2::new(20.0, 20.0), "the near point");
    }
}

#[test]
fn a_distance_to_a_trait_moves_whichever_of_the_two_is_free() {
    let corner = DVec2::new(10.0, 10.0);
    let off = DVec2::new(20.0, 20.0);
    for value in [30.0, 10.0] {
        let mut sketch = Sketch::new(WorkPlane::XY);
        let (_, segment, point) = a_point_off_a_trait(&mut sketch, corner, off);
        sketch.add_constraint(Constraint::Fixed {
            element: Element::Point(point),
        });
        let target = DimensionTarget::PointToSegment { point, segment };
        type_value(&mut sketch, target, value);
        assert_at(&sketch, point, corner + off, "the fixed point");

        // Out of the way of the origin, so that the trait is the far one.
        let corner = DVec2::new(10.0, 40.0);
        let mut sketch = Sketch::new(WorkPlane::XY);
        let ([start, end], segment, point) =
            a_point_off_a_trait(&mut sketch, corner, DVec2::new(10.0, -20.0));
        sketch.add_constraint(Constraint::Fixed {
            element: Element::Segment(segment),
        });
        let target = DimensionTarget::PointToSegment { point, segment };
        type_value(&mut sketch, target, value);
        assert_at(&sketch, start, corner, "the fixed trait's start");
        assert_at(
            &sketch,
            end,
            corner + DVec2::new(40.0, 0.0),
            "the fixed trait's end",
        );

        let mut sketch = Sketch::new(WorkPlane::XY);
        let (_, _, segment) = a_trait(&mut sketch, DVec2::new(-20.0, 20.0), DVec2::new(20.0, 20.0));
        let target = DimensionTarget::PointToSegment {
            point: Sketch::ORIGIN,
            segment,
        };
        sketch.set_dimension(target, 20.0, false);
        type_value(&mut sketch, target, value);
        assert_at(&sketch, Sketch::ORIGIN, DVec2::ZERO, "the origin");
    }
}

#[test]
fn a_point_stays_on_its_side_of_the_trait_its_distance_is_typed_to() {
    let ends = [DVec2::new(10.0, 40.0), DVec2::new(50.0, 40.0)];
    for [from, to] in [ends, [ends[1], ends[0]]] {
        for place in [DVec2::new(30.0, 60.0), DVec2::new(30.0, 20.0)] {
            for value in [30.0, 10.0, 0.5] {
                let mut sketch = Sketch::new(WorkPlane::XY);
                let (_, _, segment) = a_trait(&mut sketch, from, to);
                let point = sketch.add_point(place);
                let target = DimensionTarget::PointToSegment { point, segment };
                sketch.set_dimension(target, 20.0, false);

                type_value(&mut sketch, target, value);

                let (start, end) = sketch.endpoints(segment);
                let side = (end - start)
                    .normalize()
                    .perp_dot(sketch.point(point) - start);
                let drawn = (to - from).normalize().perp_dot(place - from).signum();
                assert!(
                    (side - drawn * value).abs() < SETTLED,
                    "{place} from {from} to {to}: at {side}, for {value} on the side of {drawn}",
                );
            }
        }
    }
}

#[test]
fn a_point_on_the_trait_is_given_a_distance_to_it() {
    for along in [20.0, 70.0] {
        let corner = DVec2::new(10.0, 10.0);
        let mut sketch = Sketch::new(WorkPlane::XY);
        let ([start, _], segment, point) =
            a_point_off_a_trait(&mut sketch, corner, DVec2::new(along, 0.0));
        let target = DimensionTarget::PointToSegment { point, segment };

        type_value(&mut sketch, target, 5.0);

        let read = sketch.point_to_segment(point, segment).expect("a distance");
        assert!((read - 5.0).abs() < SETTLED, "{along} along: at {read}");
        assert_at(&sketch, start, corner, "the trait's near end");
    }
}

#[test]
fn a_point_held_on_one_trait_slides_along_it_to_its_distance_from_another() {
    for value in [30.0, 10.0] {
        let mut sketch = Sketch::new(WorkPlane::XY);
        let corner = DVec2::new(10.0, 10.0);
        let ([start, _], segment, point) =
            a_point_off_a_trait(&mut sketch, corner, DVec2::new(20.0, 20.0));
        let (_, _, slope) = a_trait(&mut sketch, corner, corner + DVec2::new(60.0, 60.0));
        for element in [Element::Segment(segment), Element::Segment(slope)] {
            sketch.add_constraint(Constraint::Fixed { element });
        }
        sketch.add_constraint(Constraint::OnSegment {
            point,
            segment: slope,
            from: LaidFrom::Nowhere,
        });
        let target = DimensionTarget::PointToSegment { point, segment };

        type_value(&mut sketch, target, value);

        assert_at(&sketch, start, corner, "the fixed trait's start");
        assert_at(
            &sketch,
            point,
            corner + DVec2::splat(value),
            "the point held on the slope",
        );
    }
}

/// A trait of 40 hung on the end of another of 30 that starts on the origin,
/// or on a point fixed at (3, 4), and a free point 20 off it: drawn from the
/// hung end, or towards it. The value typed, the hung end and the free one.
fn retyped_to_a_hung_trait(fixed: bool, reversed: bool, value: f64) -> [DVec2; 2] {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let (from, base) = match fixed {
        true => {
            let from = DVec2::new(3.0, 4.0);
            let point = sketch.add_point(from);
            sketch.add_constraint(Constraint::Fixed {
                element: Element::Point(point),
            });
            (from, point)
        }
        false => (DVec2::ZERO, Sketch::ORIGIN),
    };
    let hung = sketch.add_point(from + DVec2::new(0.0, 30.0));
    let free = sketch.add_point(from + DVec2::new(40.0, 30.0));
    sketch.add_segment(base, hung);
    let segment = match reversed {
        true => sketch.add_segment(free, hung),
        false => sketch.add_segment(hung, free),
    };
    let point = sketch.add_point(from + DVec2::new(10.0, 10.0));
    let target = DimensionTarget::PointToSegment { point, segment };
    sketch.set_dimension(target, 20.0, false);

    type_value(&mut sketch, target, value);

    assert_at(&sketch, base, from, "what the drawing hangs on");
    [hung, free].map(|end| sketch.point(end) - from)
}

#[test]
fn a_trait_hung_on_what_stays_is_not_swung_by_one_end() {
    let mut swung = Vec::new();
    for fixed in [false, true] {
        for reversed in [false, true] {
            for value in [5.0, 10.0, 12.0, 30.0] {
                let [hung, free] = retyped_to_a_hung_trait(fixed, reversed, value);
                // Before #1434 it leant by 17 degrees at most.
                let lean = (free - hung).to_angle().to_degrees();
                if lean.abs() > 20.0 {
                    swung.push(format!(
                        "fixed {fixed}, reversed {reversed}, {value}: leans by {lean:.1}, \
                         from {hung} to {free}"
                    ));
                }
            }
        }
    }
    assert!(swung.is_empty(), "{}", swung.join("\n"));
}

#[test]
fn a_distance_to_a_trait_lands_the_same_whichever_way_the_trait_is_drawn() {
    let mut apart = Vec::new();
    for value in [5.0, 10.0, 12.0, 30.0] {
        for fixed in [false, true] {
            let one = retyped_to_a_hung_trait(fixed, false, value);
            let other = retyped_to_a_hung_trait(fixed, true, value);
            if (0..2).any(|end| one[end].distance(other[end]) > SETTLED) {
                apart.push(format!("hung, fixed {fixed}, {value}: {one:?}, {other:?}"));
            }
        }
        for place in [DVec2::new(30.0, 60.0), DVec2::new(20.0, 20.0)] {
            let ends = [DVec2::new(10.0, 40.0), DVec2::new(50.0, 40.0)];
            let [one, other] = [false, true].map(|reversed| {
                let mut sketch = Sketch::new(WorkPlane::XY);
                let [left, right] = ends.map(|end| sketch.add_point(end));
                let segment = match reversed {
                    true => sketch.add_segment(right, left),
                    false => sketch.add_segment(left, right),
                };
                let point = sketch.add_point(place);
                let target = DimensionTarget::PointToSegment { point, segment };
                sketch.set_dimension(target, 20.0, false);
                type_value(&mut sketch, target, value);
                [left, right, point].map(|point| sketch.point(point))
            });
            if (0..3).any(|at| one[at].distance(other[at]) > SETTLED) {
                apart.push(format!("alone, from {place}, {value}: {one:?}, {other:?}"));
            }
        }
    }
    assert!(apart.is_empty(), "{}", apart.join("\n"));
}

#[test]
fn a_distance_to_a_trait_with_one_end_fixed_leaves_that_end() {
    let corner = DVec2::new(10.0, 40.0);
    for off in [DVec2::new(10.0, -20.0), DVec2::new(20.0, 20.0)] {
        for which in [0, 1] {
            for value in [30.0, 10.0] {
                let mut sketch = Sketch::new(WorkPlane::XY);
                let (ends, segment, point) = a_point_off_a_trait(&mut sketch, corner, off);
                sketch.add_constraint(Constraint::Fixed {
                    element: Element::Point(ends[which]),
                });
                let target = DimensionTarget::PointToSegment { point, segment };

                type_value(&mut sketch, target, value);

                let drawn = corner + DVec2::new(40.0 * which as f64, 0.0);
                assert_at(&sketch, ends[which], drawn, "the fixed end");
            }
        }
    }
}

#[test]
fn a_width_to_the_near_side_moves_the_far_one_past_a_step_already_typed() {
    let places = [
        (10.0, 55.0),
        (55.0, 55.0),
        (55.0, 42.0),
        (28.0, 42.0),
        (28.0, 24.0),
        (10.0, 24.0),
    ]
    .map(DVec2::from);
    for value in [40.0, 30.0, 25.0, 15.0, 60.0] {
        let mut sketch = Sketch::new(WorkPlane::XY);
        let corners = places.map(|place| sketch.add_point(place));
        let sides = [0, 1, 2, 3, 4, 5]
            .map(|side| sketch.add_segment(corners[side], corners[(side + 1) % 6]));
        for (side, segment) in sides.into_iter().enumerate() {
            let axis = [SketchAxis::U, SketchAxis::V][side % 2];
            sketch.add_constraint(Constraint::AxisParallel { segment, axis });
        }
        let step = DimensionTarget::Projected {
            from: Sketch::ORIGIN,
            to: corners[3],
            axis: SketchAxis::U,
        };
        sketch.set_dimension(step, 28.0, false);
        let width = DimensionTarget::PointToSegment {
            point: corners[1],
            segment: sides[5],
        };
        sketch.set_dimension(width, 45.0, false);

        type_value(&mut sketch, width, value);

        for (corner, mut place) in places.into_iter().enumerate() {
            if place.x == 55.0 {
                place.x = 10.0 + value;
            }
            let what = format!("corner {corner}, {value} wide,");
            assert_at(&sketch, corners[corner], place, &what);
        }
    }
}
