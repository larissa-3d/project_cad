//! What sketch · solver/hold_solver.rs is held to.
//!
//! Closes #479.
//! - a free point laid at the middle of a free trait comes to it, and the
//!   trait stays where it is — `a_point_laid_at_the_middle_comes_to_the_trait`
//! - a point already at the middle stays there when the trait's length is
//!   retyped — `a_point_at_the_middle_stays_there_when_the_length_changes`
//!
//! Closes #1159.
//! - Also, from the review: a point held on a circle and on a fixed trait
//!   through its centre, laid on the centre, comes out to the rim along the
//!   trait whatever way the trait runs —
//!   `a_point_held_on_a_circle_and_a_trait_through_its_centre_laid_at_the_centre_comes_out_along_the_trait`
//! - Also, from the review: a point held on a circle and laid on its centre is
//!   solved back to the rim, whatever else holds it — the fixed origin a
//!   circle runs through, its centre then laid on V —
//!   `a_circle_through_the_origin_whose_centre_is_laid_on_v_comes_off_the_origin`;
//!   a trait typed 6 long from the origin —
//!   `a_point_held_on_a_circle_at_a_typed_length_from_the_origin_laid_at_the_centre_comes_out_to_the_rim`;
//!   or nothing at all —
//!   `a_free_point_held_on_a_circle_laid_at_its_centre_comes_out_to_the_rim`

use glam::DVec2;

use crate::LengthOutcome;
use crate::constraints::{Constraint, DimensionTarget, SketchAxis};
use crate::holding::Support;
use crate::plane::WorkPlane;
use crate::precision::{SOLVED, drawing_size};
use crate::sketch::{CircleId, Element, PointId, Sketch};
use crate::solver::SolveOutcome;

const SCALE: f64 = 1.0;

/// A micrometre: the solver stops at a thousandth of a percent of the
/// drawing's size, far inside that.
const SETTLED: f64 = 1e-3;

#[test]
fn a_point_laid_at_the_middle_comes_to_the_trait() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let start = sketch.add_point(DVec2::new(100.0, 100.0));
    let end = sketch.add_point(DVec2::new(200.0, 100.0));
    let segment = sketch.add_segment(start, end);
    let point = sketch.add_point(DVec2::new(150.0, 150.0));

    let outcome = sketch.lay_rule(Constraint::Midpoint { point, segment }, SCALE);

    assert_eq!(outcome, LengthOutcome::Exact);
    for (at, expected, what) in [
        (start, DVec2::new(100.0, 100.0), "the trait's start"),
        (end, DVec2::new(200.0, 100.0), "the trait's end"),
        (point, DVec2::new(150.0, 100.0), "the point"),
    ] {
        assert!(
            sketch.point(at).distance(expected) < SETTLED,
            "{what} was to be at {expected}, it is at {}",
            sketch.point(at),
        );
    }
}

#[test]
fn a_point_at_the_middle_stays_there_when_the_length_changes() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let start = sketch.add_point(DVec2::new(100.0, 100.0));
    let end = sketch.add_point(DVec2::new(200.0, 100.0));
    let segment = sketch.add_segment(start, end);
    let point = sketch.add_point(DVec2::new(150.0, 100.0));
    sketch.add_constraint(Constraint::Midpoint { point, segment });
    sketch.set_dimension(DimensionTarget::Length(segment), 100.0, false);

    sketch.set_dimension(DimensionTarget::Length(segment), 160.0, false);
    assert_eq!(
        sketch.land_value(DimensionTarget::Length(segment), SCALE),
        LengthOutcome::Exact,
    );

    let middle = (sketch.point(start) + sketch.point(end)) / 2.0;
    assert!(
        sketch.point(point).distance(middle) < SETTLED,
        "the point was to stay at the middle {middle}, it is at {}",
        sketch.point(point),
    );
    assert!((sketch.segment_length(segment) - 160.0).abs() < SETTLED);
}

#[test]
fn two_traits_laid_on_one_line_ask_that_each_end_of_the_second_stands_on_the_first() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let start = sketch.add_point(DVec2::new(10.0, 10.0));
    let end = sketch.add_point(DVec2::new(50.0, 10.0));
    let first = sketch.add_segment(start, end);
    let near = sketch.add_point(DVec2::new(20.0, 13.0));
    let far = sketch.add_point(DVec2::new(60.0, 15.0));
    let second = sketch.add_segment(near, far);
    assert!(sketch.equations(SCALE).is_empty());

    sketch.add_constraint(Constraint::Collinear { first, second });

    let rows = sketch.equations(SCALE);
    let expected = [
        (
            3.0,
            [
                (start, DVec2::new(0.0, -0.75)),
                (end, DVec2::new(0.0, -0.25)),
                (near, DVec2::new(0.0, 1.0)),
            ],
        ),
        (
            5.0,
            [
                (start, DVec2::new(0.0, 0.25)),
                (end, DVec2::new(0.0, -1.25)),
                (far, DVec2::new(0.0, 1.0)),
            ],
        ),
    ];
    assert_eq!(rows.len(), expected.len(), "one row per end of the second");
    for (rank, (row, (error, leans))) in rows.iter().zip(expected).enumerate() {
        let mut wanted = vec![0.0; row.gradient.len()];
        for (point, slope) in leans {
            wanted[point.0 * 2] = slope.x;
            wanted[point.0 * 2 + 1] = slope.y;
        }
        assert!(!row.angular, "row {rank} is a length");
        assert!(
            (row.error - error).abs() < 1e-12,
            "row {rank} is {} off, not {error}",
            row.error,
        );
        for (variable, (is, was)) in row.gradient.iter().zip(&wanted).enumerate() {
            assert!(
                (is - was).abs() < 1e-12,
                "row {rank}, variable {variable}: {is}, not {was}",
            );
        }
    }
}

#[test]
fn a_line_of_no_length_tangent_to_a_fillet_asks_nothing() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let corner = sketch.add_point(DVec2::new(10.0, 10.0));
    let right = sketch.add_point(DVec2::new(110.0, 10.0));
    let up = sketch.add_point(DVec2::new(10.0, 110.0));
    let sides = [
        sketch.add_segment(corner, right),
        sketch.add_segment(corner, up),
    ];
    let cut = sketch
        .cut_corner(
            sides[0],
            sides[1],
            crate::CutShape::Fillet { radius: 10.0 },
            false,
            0,
        )
        .expect("the two traits meet");
    let here = DVec2::new(5.0, 5.0);
    let start = sketch.add_point(here);
    let end = sketch.add_point(here);
    let segment = sketch.add_segment(start, end);
    sketch.add_constraint(Constraint::CutTangent {
        cut,
        segment,
        from: crate::LaidFrom::Nowhere,
    });

    assert!(
        sketch.equations(SCALE).is_empty(),
        "a line of no length has no direction to be tangent along"
    );
    sketch.resolve(SCALE);
    assert!(
        sketch.points().iter().all(|place| place.is_finite()),
        "a point of the drawing turned to nothing: {:?}",
        sketch.points(),
    );
}

#[test]
fn a_point_held_on_a_circle_and_a_trait_through_its_centre_laid_at_the_centre_comes_out_along_the_trait()
 {
    let mut astray = Vec::new();
    for direction in [
        DVec2::Y,
        DVec2::X,
        DVec2::new(1.0, 1.0),
        DVec2::new(1.0, -2.0),
        DVec2::new(1.0, -1.0),
    ] {
        let along = direction.normalize();
        let middle = DVec2::new(0.0, 6.0);
        let mut sketch = Sketch::new(WorkPlane::XY);
        let centre = sketch.add_point(middle);
        let circle = sketch.add_circle(centre, 3.0);
        let start = sketch.add_point(middle - 5.0 * along);
        let end = sketch.add_point(middle + 5.0 * along);
        let segment = sketch.add_segment(start, end);
        for element in [Element::Point(centre), Element::Segment(segment)] {
            sketch.add_constraint(Constraint::Fixed { element });
        }
        let point = sketch.add_point(middle);
        sketch.hold(point, Support::Circle(circle));
        sketch.hold(point, Support::Segment(segment));

        let outcome = sketch.solve(SCALE);

        let at = sketch.point(point);
        let radius = sketch.circle(circle).radius;
        let off_the_rim = (at.distance(sketch.point(centre)) - radius).abs();
        let off_the_trait = (at - middle).perp_dot(along).abs();
        let tolerance = drawing_size(&sketch) * SOLVED;
        if outcome != SolveOutcome::Solved || off_the_rim > tolerance || off_the_trait > tolerance {
            astray.push(format!(
                "along {direction}: {outcome:?}, the point at {at}, {off_the_rim} off the rim \
                 of radius {radius} and {off_the_trait} off the trait, where {} or {} hold both",
                middle + radius * along,
                middle - radius * along,
            ));
        }
    }
    assert!(astray.is_empty(), "{}", astray.join("\n"));
}

/// Whether the solve came out `Solved` with `point` on the rim of `circle`,
/// to the solver's own tolerance, and the circle not shrunk under half the
/// radius it was drawn with.
fn solved_onto_the_rim(
    sketch: &Sketch,
    outcome: SolveOutcome,
    point: PointId,
    circle: CircleId,
    drawn: f64,
) {
    let round = sketch.circle(circle);
    let reach = sketch.point(point).distance(sketch.point(round.center));
    let tolerance = drawing_size(sketch) * SOLVED;
    assert!(
        outcome == SolveOutcome::Solved && (reach - round.radius).abs() < tolerance,
        "the solve reports {outcome:?} with the point at {}, {reach} from the centre at {}, \
         on a circle of radius {}",
        sketch.point(point),
        sketch.point(round.center),
        round.radius,
    );
    assert!(
        round.radius > drawn / 2.0,
        "the circle drawn with a radius of {drawn} collapsed to {}",
        round.radius,
    );
}

#[test]
fn a_circle_through_the_origin_whose_centre_is_laid_on_v_comes_off_the_origin() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let origin = PointId(0);
    let centre = sketch.add_point(DVec2::new(3.0, 0.0));
    let circle = sketch.add_circle(centre, 3.0);
    sketch.hold(origin, Support::Circle(circle));

    sketch.lay_rule(
        Constraint::OnAxis {
            point: centre,
            axis: SketchAxis::V,
        },
        SCALE,
    );
    let outcome = sketch.solve(SCALE);

    solved_onto_the_rim(&sketch, outcome, origin, circle, 3.0);
    assert!(
        sketch.point(origin).length() < SOLVED && sketch.point(centre).x.abs() < SOLVED,
        "the origin stays put and the centre stands on V: the origin at {}, the centre at {}",
        sketch.point(origin),
        sketch.point(centre),
    );
}

#[test]
fn a_point_held_on_a_circle_at_a_typed_length_from_the_origin_laid_at_the_centre_comes_out_to_the_rim()
 {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let middle = DVec2::new(0.0, 6.0);
    let centre = sketch.add_point(middle);
    let circle = sketch.add_circle(centre, 3.0);
    sketch.add_constraint(Constraint::Fixed {
        element: Element::Point(centre),
    });
    let point = sketch.add_point(middle);
    sketch.hold(point, Support::Circle(circle));
    let segment = sketch.add_segment(PointId(0), point);
    sketch.set_dimension(DimensionTarget::Length(segment), 6.0, false);
    sketch.move_point(point, middle);

    let outcome = sketch.solve(SCALE);

    assert!(
        (sketch.segment_length(segment) - 6.0).abs() < drawing_size(&sketch) * SOLVED,
        "the solve reports {outcome:?} with the trait typed 6 long {} long, the point at {}",
        sketch.segment_length(segment),
        sketch.point(point),
    );
    solved_onto_the_rim(&sketch, outcome, point, circle, 3.0);
}

#[test]
fn a_free_point_held_on_a_circle_laid_at_its_centre_comes_out_to_the_rim() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::new(4.0, 2.0));
    let circle = sketch.add_circle(centre, 3.0);
    let point = sketch.add_point(DVec2::new(7.0, 2.0));
    sketch.hold(point, Support::Circle(circle));
    sketch.move_point(point, DVec2::new(4.0, 2.0));

    let outcome = sketch.solve(SCALE);

    solved_onto_the_rim(&sketch, outcome, point, circle, 3.0);
}
