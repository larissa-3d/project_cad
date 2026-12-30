//! What the pass that sets an outline square puts back, and what it leaves
//! where it stands. What it cures, through the operations of a part, is held in
//! `crates/part/tests/an_outline_held_tangent_is_raised_tangent.rs`.
//!
//! Each drawing is a line ending where an arc held tangent to it begins, that
//! end slid along the line off the foot of the arc's centre: what the stop line
//! leaves. "Where it stands" is to the last bit: nothing is computed again.

use glam::DVec2;

use super::*;
use crate::SketchAxis;
use crate::arc::ArcId;
use crate::circle::CircleId;
use crate::constraints::DimensionTarget;
use crate::element::Element;
use crate::laid_from::LaidFrom;
use crate::plane::WorkPlane;

/// A slide a drag leaves: a sine of 1e-5 on an arc of 10.
const SLID: f64 = 1e-4;

/// How far off its circle the arc's free end may be left by a solve, well
/// within the stop line: a pass that touches the arc closes it.
const LEFT: f64 = 1e-9;

struct Corner {
    /// The line's free end, the end it shares with the arc, the arc's centre
    /// and the arc's free end.
    points: [PointId; 4],
    line: SegmentId,
    arc: ArcId,
}

const START: usize = 0;
const SHARED: usize = 1;
const CENTRE: usize = 2;
const FREE: usize = 3;

fn blank() -> Sketch {
    Sketch::new(WorkPlane::XY)
}

/// A line 40 long and an arc of 10 above its end, about `at`.
fn corner(sketch: &mut Sketch, at: DVec2, slid: f64) -> Corner {
    corner_of(sketch, at, slid, [40.0, 10.0])
}

/// The same, its line `long` and its arc of `radius`.
fn corner_of(sketch: &mut Sketch, at: DVec2, slid: f64, [long, radius]: [f64; 2]) -> Corner {
    let places = [
        DVec2::new(-long, 0.0),
        DVec2::new(slid, 0.0),
        DVec2::new(0.0, radius),
        DVec2::new(radius.hypot(slid) + LEFT, radius),
    ];
    let points = places.map(|place| match (at + place).length() < 1e-12 {
        true => Sketch::ORIGIN,
        false => sketch.add_point(at + place),
    });
    let line = sketch.add_segment(points[START], points[SHARED]);
    let arc = sketch.add_arc(points[CENTRE], points[SHARED], points[FREE]);
    sketch.add_constraint(Constraint::ArcTangent {
        arc,
        segment: line,
        at: None,
        from: LaidFrom::Nowhere,
    });
    Corner { points, line, arc }
}

fn fix(sketch: &mut Sketch, element: Element) {
    sketch.add_constraint(Constraint::Fixed { element });
}

fn fix_points(sketch: &mut Sketch, corner: &Corner, which: &[usize]) {
    for which in which {
        fix(sketch, Element::Point(corner.points[*which]));
    }
}

fn level(sketch: &mut Sketch, corner: &Corner) {
    sketch.add_constraint(Constraint::AxisParallel {
        segment: corner.line,
        axis: SketchAxis::U,
    });
}

/// A corner whose line is held level and to the very length that keeps its end
/// off square: squaring it breaks one or the other, which both held.
fn torn_corner(sketch: &mut Sketch, at: DVec2) -> Corner {
    let torn = corner(sketch, at, SLID);
    fix_points(sketch, &torn, &[START, CENTRE]);
    level(sketch, &torn);
    let long = sketch.segment_length(torn.line);
    sketch.set_dimension(DimensionTarget::Length(torn.line), long, false);
    torn
}

/// The sine between the arc and its line where they meet, read off the places.
fn off(sketch: &Sketch, corner: &Corner) -> f64 {
    let [start, shared, centre, _] = corner.points.map(|point| sketch.point(point));
    let way = (shared - start).normalize();
    (shared - centre).normalize().dot(way).abs()
}

fn placed(sketch: &Sketch, corner: &Corner) -> [DVec2; 4] {
    corner.points.map(|point| sketch.point(point))
}

/// The pass leaves every point and every size as it found them.
fn assert_left(sketch: &mut Sketch, what: &str) {
    let before = sketch.places();
    sketch.square_tangent_ends(1.0);
    assert_eq!(sketch.places(), before, "{what}");
}

/// The rows a solve would find broken.
fn assert_settled(sketch: &Sketch) {
    let worst = sketch.worst_error(1.0, sketch.drawing_size());
    assert!(worst < SOLVED, "the drawing was settled: {worst:.1e} off");
}

#[test]
fn an_end_slid_off_square_is_set_square() {
    for slid in [SLID, -SLID, 2e-3] {
        let mut sketch = blank();
        let corner = corner(&mut sketch, DVec2::new(3.0, 7.0), slid);
        assert!(off(&sketch, &corner) > 9e-6);
        sketch.square_tangent_ends(1.0);
        let left = off(&sketch, &corner);
        assert!(left <= SQUARE, "slid by {slid}: {left:.1e} off tangent");
        assert_settled(&sketch);
    }
}

#[test]
fn a_figure_is_put_back_when_a_value_that_held_no_longer_does() {
    let mut sketch = blank();
    torn_corner(&mut sketch, DVec2::new(3.0, 7.0));
    assert_settled(&sketch);
    assert_left(&mut sketch, "the length held, and the corner is left");
}

/// A value broken before the pass, and that it has no part in, stops nothing.
#[test]
fn a_figure_is_squared_beside_a_value_already_broken() {
    let mut sketch = blank();
    let curable = corner(&mut sketch, DVec2::new(3.0, 7.0), SLID);
    let ends = [[80.0, 0.0], [90.0, 0.0]].map(|end| sketch.add_point(DVec2::from(end)));
    let broken = sketch.add_segment(ends[0], ends[1]);
    fix(&mut sketch, Element::Segment(broken));
    sketch.set_dimension(DimensionTarget::Length(broken), 11.0, false);
    assert!(sketch.worst_error(1.0, sketch.drawing_size()) > SOLVED);

    sketch.square_tangent_ends(1.0);
    assert!(off(&sketch, &curable) <= SQUARE);
}

/// A circle touches the line at its very end: drawn back to be square, the line
/// no longer reaches where they touch.
#[test]
fn a_figure_is_put_back_when_a_contact_slides_off_its_trait() {
    let mut sketch = blank();
    let corner = corner(&mut sketch, DVec2::new(3.0, 7.0), SLID);
    fix_points(&mut sketch, &corner, &[START, CENTRE]);
    let end = sketch.point(corner.points[SHARED]);
    let centre = sketch.add_point(end - DVec2::new(0.0, 5.0));
    let circle: CircleId = sketch.add_circle(centre, 5.0);
    let contact = sketch.add_point(end);
    sketch.add_constraint(Constraint::Tangent {
        circle,
        segment: corner.line,
        at: Some(contact),
        from: LaidFrom::Nowhere,
    });
    assert_settled(&sketch);
    assert!(!sketch.has_a_flipped_tangent());
    assert_left(&mut sketch, "the contact stays on the line");
}

/// The shared end is the middle of a trait held at one end: the other end
/// travels twice as far as it does.
#[test]
fn a_figure_is_put_back_when_a_point_would_move_past_the_bound() {
    let slid = 2.5e-3;
    let mut sketch = blank();
    let corner = corner_of(&mut sketch, DVec2::new(3.0, 7.0), slid, [40.0, 40.0]);
    level(&mut sketch, &corner);
    fix_points(&mut sketch, &corner, &[START, CENTRE]);
    let middle = sketch.point(corner.points[SHARED]);
    let ends = [-30.0, 30.0].map(|up| sketch.add_point(middle + DVec2::new(0.0, up)));
    let across = sketch.add_segment(ends[0], ends[1]);
    fix(&mut sketch, Element::Point(ends[0]));
    sketch.add_constraint(Constraint::Midpoint {
        point: corner.points[SHARED],
        segment: across,
    });
    assert_settled(&sketch);
    let bound = sketch.drawing_size() * FURTHEST;
    assert!(
        slid < bound && bound < 2.0 * slid,
        "the bound is {bound:.1e}"
    );
    assert_left(&mut sketch, "the far end would travel past the bound");
}

/// Shared between the end and the centre, neither would travel past the bound.
#[test]
fn an_end_further_off_than_the_stop_line_leaves_is_not_touched() {
    let mut sketch = blank();
    let slid = 3.5e-3;
    corner(&mut sketch, DVec2::new(3.0, 7.0), slid);
    let bound = sketch.drawing_size() * FURTHEST;
    assert!(
        bound < slid && slid < 2.0 * bound,
        "the bound is {bound:.1e}"
    );
    assert_left(&mut sketch, "further off than a solve leaves");
}

/// A second arc, a hundred times smaller, ends at the same point and stands
/// square there: what brings the first nearer sends that one further off, and
/// on a line this long every rule still holds as the solver reads it.
#[test]
fn a_figure_is_put_back_when_nothing_is_gained() {
    let mut sketch = blank();
    let corner = corner_of(&mut sketch, DVec2::new(3.0, 0.0), SLID, [2000.0, 10.0]);
    fix_points(&mut sketch, &corner, &[START, CENTRE]);
    let shared = corner.points[SHARED];
    sketch.add_constraint(Constraint::OnAxis {
        point: shared,
        axis: SketchAxis::U,
    });
    let places = [DVec2::new(0.0, 0.1), DVec2::new(0.1, 0.1)];
    let [centre, end] = places.map(|place| {
        let from = sketch.point(shared);
        sketch.add_point(from + place)
    });
    let small = sketch.add_arc(centre, shared, end);
    sketch.add_constraint(Constraint::ArcTangent {
        arc: small,
        segment: corner.line,
        at: None,
        from: LaidFrom::Nowhere,
    });
    fix(&mut sketch, Element::Point(centre));
    assert_settled(&sketch);
    assert_left(&mut sketch, "one end is squared at the cost of the other");
}

#[test]
fn a_fixed_point_inside_a_figure_does_not_move() {
    let whole = |corner: &Corner| {
        [
            (Element::Segment(corner.line), vec![START, SHARED]),
            (Element::Arc(corner.arc), vec![SHARED, CENTRE, FREE]),
        ]
    };
    let mut fixed: Vec<(Vec<usize>, Option<usize>)> = [START, SHARED, CENTRE, FREE]
        .map(|which| (vec![which], None))
        .to_vec();
    fixed.push((vec![START, CENTRE], None));
    fixed.extend([(vec![], Some(0)), (vec![], Some(1))]);

    for (mut still, element) in fixed {
        let mut sketch = blank();
        let corner = corner(&mut sketch, DVec2::new(3.0, 7.0), SLID);
        fix_points(&mut sketch, &corner, &still);
        if let Some(element) = element {
            let (element, points) = whole(&corner)[element].clone();
            fix(&mut sketch, element);
            still = points;
        }
        let before = placed(&sketch, &corner);
        sketch.square_tangent_ends(1.0);
        let after = placed(&sketch, &corner);
        for which in &still {
            assert_eq!(after[*which], before[*which], "{which} of {still:?} fixed");
        }
        let left = off(&sketch, &corner);
        assert!(left <= SQUARE, "{still:?} fixed: {left:.1e} off tangent");
    }
}

#[test]
fn the_origin_inside_a_figure_does_not_move() {
    for (which, at) in [
        (START, DVec2::new(40.0, 0.0)),
        (SHARED, DVec2::new(-SLID, 0.0)),
        (CENTRE, DVec2::new(0.0, -10.0)),
    ] {
        let mut sketch = blank();
        let corner = corner(&mut sketch, at, SLID);
        assert_eq!(corner.points[which], Sketch::ORIGIN);
        sketch.square_tangent_ends(1.0);
        assert_eq!(sketch.point(Sketch::ORIGIN), DVec2::ZERO, "{which}");
        assert!(off(&sketch, &corner) <= SQUARE, "{which} on the origin");
    }
}

/// Points of their own, a fixed one and a free one, and a figure whose rules
/// are met to within the stop line but not to the last bit.
#[test]
fn what_nothing_ties_to_a_squared_figure_does_not_move() {
    let mut sketch = blank();
    let alone = [[60.0, 5.0], [70.0, 5.0]].map(|at| sketch.add_point(DVec2::from(at)));
    fix(&mut sketch, Element::Point(alone[0]));
    let clean = corner(&mut sketch, DVec2::new(3.0, 60.0), 0.0);
    let curable = corner(&mut sketch, DVec2::new(3.0, 7.0), SLID);
    let still: Vec<PointId> = ([Sketch::ORIGIN].into_iter())
        .chain(alone)
        .chain(clean.points)
        .collect();
    let before: Vec<DVec2> = still.iter().map(|point| sketch.point(*point)).collect();

    sketch.square_tangent_ends(1.0);

    assert!(off(&sketch, &curable) <= SQUARE);
    for (point, was) in still.iter().zip(before) {
        assert_eq!(sketch.point(*point), was, "{point:?}");
    }
}

#[test]
fn a_clean_drawing_does_not_move_at_all() {
    let mut sketch = blank();
    corner(&mut sketch, DVec2::new(3.0, 7.0), 0.0);
    corner(&mut sketch, DVec2::new(3.0, 60.0), 1e-10);
    let arc_end = sketch.point(PointId(4));
    let ends = [[60.0, 5.0], [70.0, 5.0]].map(|at| sketch.add_point(DVec2::from(at)));
    let side = sketch.add_segment(ends[0], ends[1]);
    sketch.set_dimension(DimensionTarget::Length(side), 10.0 + LEFT, false);
    assert_settled(&sketch);
    assert_ne!(arc_end.distance(sketch.point(PointId(3))), 10.0);
    assert_left(&mut sketch, "square already");
}

#[test]
fn a_figure_put_back_leaves_the_others_squared() {
    let [first, second, third] = [7.0, 60.0, 120.0].map(|up| DVec2::new(3.0, up));
    for torn_at in 0..3 {
        let mut sketch = blank();
        let mut curable = Vec::new();
        let mut torn = None;
        for (rank, at) in [first, second, third].into_iter().enumerate() {
            match rank == torn_at {
                true => torn = Some(torn_corner(&mut sketch, at)),
                false => curable.push(corner(&mut sketch, at, SLID)),
            }
        }
        let torn = torn.expect("one is torn");
        let before = placed(&sketch, &torn);

        sketch.square_tangent_ends(1.0);

        assert_eq!(placed(&sketch, &torn), before, "torn, {torn_at}");
        for corner in &curable {
            let left = off(&sketch, corner);
            assert!(left <= SQUARE, "beside {torn_at} torn: {left:.1e} off");
        }
    }
}

#[test]
fn a_second_pass_moves_nothing() {
    let mut sketch = blank();
    let slides = [(7.0, SLID), (60.0, -2e-3), (180.0, 1e-6)];
    let curable = slides.map(|(up, slid)| corner(&mut sketch, DVec2::new(3.0, up), slid));
    torn_corner(&mut sketch, DVec2::new(3.0, 120.0));
    sketch.square_tangent_ends(1.0);
    for corner in &curable {
        assert!(off(&sketch, corner) <= SQUARE);
    }
    assert_left(&mut sketch, "squared once");
}
